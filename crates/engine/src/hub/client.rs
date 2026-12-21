//! The phone's side of the channel: it finds the Mac at one of its addresses, checks that its certificate is the one the QR
//! code named, presents the phone's own, and speaks. The phone app reaches this through its bridge; the Mac's tests use it too.

use std::net::SocketAddr;
use std::sync::atomic::Ordering;
use std::time::Duration;

use tokio::net::TcpStream;
use tokio::time::timeout;
use tokio_rustls::TlsConnector;
use tokio_rustls::client::TlsStream;

use super::identity::Identity;
use super::offer::PairingPayload;
use super::tls;
use super::wire::{self, MAX_FRAME, PROTOCOL, Request, Response, SYNC_FRAME};
use crate::mac_ai::{AiCall, AiReply};
use crate::mac_bring_in::{BringInCall, BringInReply};
use crate::sync::{Call, Reply};

/// How long one address gets to answer before the next is tried.
const CONNECT: Duration = Duration::from_secs(3);
/// How long the Mac gets to answer a request.
const ANSWER: Duration = Duration::from_secs(10);
/// How long a pairing may wait for the author to say yes on the Mac: two minutes, and a little more for the answer to arrive.
const CONFIRMATION: Duration = Duration::from_secs(130);

/// Why the phone could not speak with the Mac.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ClientError {
    /// No address answered.
    #[error("the Mac did not answer")]
    Unreachable,
    /// Something answered, but its certificate is not the Mac's the phone was told about.
    #[error("another device answered where the Mac should be")]
    WrongMac,
    /// The Mac does not know this phone: it was removed, or never paired.
    #[error("the Mac does not know this phone")]
    NotPaired,
    /// The token did not open the pairing: wrong, used or expired.
    #[error("the pairing code did not work")]
    TokenRefused,
    /// The Mac said something this build does not understand.
    #[error("the Mac spoke another protocol")]
    Protocol,
    /// The connection broke in the middle of a conversation.
    #[error("the connection was lost")]
    Dropped,
}

/// Where a Mac is, as the phone remembers it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MacTarget {
    /// The Mac certificate's fingerprint.
    pub fingerprint: String,
    /// The port.
    pub port: u16,
    /// The addresses to try, in order.
    pub addresses: Vec<String>,
}

/// The Mac's answer to a pairing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PairedMac {
    /// The Mac's name.
    pub name: String,
    /// The address that answered.
    pub via: String,
}

/// The Mac's answer to `hello`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HelloReply {
    /// The Mac's name.
    pub name: String,
    /// Claude is connected on the Mac.
    pub claude: bool,
    /// Codex is connected on the Mac.
    pub codex: bool,
    /// The address that answered.
    pub via: String,
}

/// Opens the channel at the first address that answers with the pinned certificate.
async fn connect(
    identity: &Identity,
    target: &MacTarget,
) -> Result<(TlsStream<TcpStream>, String), ClientError> {
    let (config, mismatch) =
        tls::client_config(identity, &target.fingerprint).map_err(|_| ClientError::Protocol)?;
    let connector = TlsConnector::from(config);
    let name = rustls::pki_types::ServerName::try_from(tls::SERVER_NAME)
        .map_err(|_| ClientError::Protocol)?;
    let mut impostor = false;
    for address in &target.addresses {
        // Each address is judged alone: another device answering at one of them says nothing about the others.
        mismatch.store(false, Ordering::SeqCst);
        let Ok(ip) = address.parse::<std::net::IpAddr>() else {
            continue;
        };
        let socket = SocketAddr::new(ip, target.port);
        let Ok(Ok(stream)) = timeout(CONNECT, TcpStream::connect(socket)).await else {
            continue;
        };
        match timeout(CONNECT, connector.connect(name.clone(), stream)).await {
            Ok(Ok(secured)) => return Ok((secured, address.clone())),
            _ => impostor |= mismatch.load(Ordering::SeqCst),
        }
    }
    // Only when no address reached the Mac of the code is it worth saying that something else answered.
    Err(if impostor {
        ClientError::WrongMac
    } else {
        ClientError::Unreachable
    })
}

/// Sends one request and reads the answer. In TLS 1.3 the Mac's refusal of the phone's certificate arrives here, as a closed
/// connection, not at the handshake.
async fn ask(
    stream: &mut TlsStream<TcpStream>,
    request: &Request,
    patience: Duration,
) -> Result<Response, ClientError> {
    let limit = if matches!(
        request,
        Request::Sync { .. } | Request::Ai { .. } | Request::BringIn { .. }
    ) {
        SYNC_FRAME
    } else {
        MAX_FRAME
    };
    let sent = wire::write(stream, request).await;
    let read = timeout(patience, wire::read::<_, Response>(stream, limit)).await;
    match (sent, read) {
        (_, Ok(Ok(response))) => Ok(response),
        (_, Ok(Err(wire::WireError::Malformed))) => Err(ClientError::Protocol),
        _ => Err(ClientError::NotPaired),
    }
}

/// Pairs this phone with the Mac the QR code describes.
///
/// # Errors
/// When the Mac cannot be reached or is not the one named, or its token does not open the pairing.
pub async fn pair(
    identity: &Identity,
    payload: &PairingPayload,
    device_name: &str,
) -> Result<PairedMac, ClientError> {
    let target = MacTarget {
        fingerprint: payload.fingerprint.clone(),
        port: payload.port,
        addresses: payload.all_addresses(),
    };
    let (mut stream, via) = connect(identity, &target).await?;
    let request = Request::Pair {
        token: payload.token.clone(),
        name: device_name.to_owned(),
    };
    match ask(&mut stream, &request, CONFIRMATION).await? {
        Response::Paired { name } => Ok(PairedMac { name, via }),
        Response::Refused => Err(ClientError::TokenRefused),
        _ => Err(ClientError::Protocol),
    }
}

/// Asks a paired Mac who it is and what it can do.
///
/// # Errors
/// When the Mac cannot be reached, is not the one remembered, or has forgotten this phone.
pub async fn hello(identity: &Identity, target: &MacTarget) -> Result<HelloReply, ClientError> {
    let (mut stream, via) = connect(identity, target).await?;
    match ask(&mut stream, &Request::Hello, ANSWER).await? {
        Response::Hello {
            protocol,
            name,
            claude,
            codex,
        } if protocol == PROTOCOL => Ok(HelloReply {
            name,
            claude,
            codex,
            via,
        }),
        _ => Err(ClientError::Protocol),
    }
}

/// How long the Mac gets to take a sync's changes in: it hashes, merges and records.
const SYNC_ANSWER: Duration = Duration::from_secs(300);

/// How long the Mac gets to answer a step of its editorial team: it may open a part first.
const AI_ANSWER: Duration = Duration::from_secs(30);
/// How long a `Watch` is given: the Mac holds it for a few seconds before it says nothing changed.
const WATCH_ANSWER: Duration = Duration::from_secs(20);
/// How long the Mac gets to answer a step of bringing a folder in: applying saves the version from before first.
const BRING_IN_ANSWER: Duration = Duration::from_secs(120);
/// How long a turn of a new tree's conversation is given: the Mac answers once Claude has, which may take two minutes.
const TREE_ANSWER: Duration = Duration::from_secs(150);

/// An open conversation with a paired Mac, for the steps of a sync, which go one after the other on the same connection.
pub struct Session {
    stream: TlsStream<TcpStream>,
    /// The address that answered.
    pub via: String,
    spoke: bool,
}

impl Session {
    /// Opens the channel at the first address that answers with the pinned certificate.
    ///
    /// # Errors
    /// When the Mac cannot be reached or is not the one remembered.
    pub async fn open(identity: &Identity, target: &MacTarget) -> Result<Self, ClientError> {
        let (stream, via) = connect(identity, target).await?;
        Ok(Self {
            stream,
            via,
            spoke: false,
        })
    }

    /// Asks the Mac one step of the sync.
    ///
    /// # Errors
    /// When the connection breaks, or the Mac does not know the request.
    pub async fn call(&mut self, call: Call) -> Result<Reply, ClientError> {
        let patience = if matches!(call, Call::Sync { .. }) {
            SYNC_ANSWER
        } else {
            ANSWER
        };
        let answer = ask(&mut self.stream, &Request::Sync { call }, patience).await;
        let first = !self.spoke;
        self.spoke = true;
        match answer {
            Ok(Response::Sync { reply }) => Ok(reply),
            Ok(_) | Err(ClientError::Protocol) => Err(ClientError::Protocol),
            Err(_) if first => Err(ClientError::NotPaired),
            Err(_) => Err(ClientError::Dropped),
        }
    }

    /// Asks the Mac's editorial team one step. `Watch` waits on the Mac for news, so it gets more patience than the rest.
    ///
    /// # Errors
    /// When the connection breaks, or the Mac does not know the request.
    pub async fn ai(&mut self, call: AiCall) -> Result<AiReply, ClientError> {
        let patience = match call {
            AiCall::Watch { .. } => WATCH_ANSWER,
            AiCall::DiscussTree { .. } => TREE_ANSWER,
            _ => AI_ANSWER,
        };
        let answer = ask(&mut self.stream, &Request::Ai { call }, patience).await;
        let first = !self.spoke;
        self.spoke = true;
        match answer {
            Ok(Response::Ai { reply }) => Ok(reply),
            Ok(_) | Err(ClientError::Protocol) => Err(ClientError::Protocol),
            Err(_) if first => Err(ClientError::NotPaired),
            Err(_) => Err(ClientError::Dropped),
        }
    }

    /// Asks the Mac one step of bringing a folder in.
    ///
    /// # Errors
    /// When the connection breaks, or the Mac does not know the request.
    pub async fn bring_in(&mut self, call: BringInCall) -> Result<BringInReply, ClientError> {
        let answer = ask(
            &mut self.stream,
            &Request::BringIn { call },
            BRING_IN_ANSWER,
        )
        .await;
        let first = !self.spoke;
        self.spoke = true;
        match answer {
            Ok(Response::BringIn { reply }) => Ok(reply),
            Ok(_) | Err(ClientError::Protocol) => Err(ClientError::Protocol),
            Err(_) if first => Err(ClientError::NotPaired),
            Err(_) => Err(ClientError::Dropped),
        }
    }
}
