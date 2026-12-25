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
use super::wire::{self, MAX_FRAME, PROTOCOL, Request, Response, SYNC_FRAME, WireError};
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
    /// The Mac has another version of Vivarium, which speaks another way.
    #[error("the Mac has another version of Vivarium")]
    Version,
    /// The connection broke in the middle of a conversation.
    #[error("the connection was lost")]
    Dropped,
    /// The Mac answers, but took too long over this.
    #[error("the Mac took too long to answer")]
    Slow,
    /// What was asked, or its answer, does not fit in one message.
    #[error("too big for one message")]
    TooBig,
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
    /// Whether the Mac knew how Claude and Codex stand: when not, the two above say nothing.
    pub known: bool,
    /// The id of the author space the Mac has open; none when it has none open.
    pub space: Option<String>,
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

/// Sends one request and reads the answer. In TLS 1.3 the Mac's refusal of the phone's certificate arrives here, not at the handshake.
/// Only the Mac says that it does not know the phone: a connection that breaks and a Mac that takes too long say nothing of it.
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
    match wire::write(stream, request).await {
        Err(WireError::TooBig) => return Err(ClientError::TooBig),
        Err(WireError::Stalled) => return Err(ClientError::Slow),
        // What the Mac said before it hung up is still there to be read.
        _ => {}
    }
    let read = timeout(patience, wire::read::<_, Response>(stream, limit));
    match read.await {
        Ok(Ok(Response::Unpaired) | Err(WireError::Refused)) => Err(ClientError::NotPaired),
        Ok(Ok(Response::Unknown)) => Err(ClientError::Version),
        Ok(Ok(Response::TooBig)) => Err(ClientError::TooBig),
        Ok(Ok(response)) => Ok(response),
        Ok(Err(WireError::Malformed | WireError::TooBig)) => Err(ClientError::Protocol),
        Ok(Err(_)) => Err(ClientError::Dropped),
        Err(_) => Err(ClientError::Slow),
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
        Response::Hello { protocol, .. } if protocol != PROTOCOL => Err(ClientError::Version),
        Response::Hello {
            name,
            claude,
            codex,
            known,
            space,
            ..
        } => Ok(HelloReply {
            name,
            claude,
            codex,
            known,
            space,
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
    space: Option<String>,
    /// A step failed: an answer that comes late would be taken for the next step's, so there is no next step.
    over: bool,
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
            space: None,
            over: false,
        })
    }

    /// The conversation is about the author space with this id: the Mac answers nothing about another.
    #[must_use]
    pub fn about(mut self, space: Option<String>) -> Self {
        self.space = space;
        self
    }

    async fn step(
        &mut self,
        request: Request,
        patience: Duration,
    ) -> Result<Response, ClientError> {
        if self.over {
            return Err(ClientError::Dropped);
        }
        let answer = ask(&mut self.stream, &request, patience).await;
        // What did not fit was never sent, or was answered in its place: the next step is still in time.
        self.over = answer
            .as_ref()
            .is_err_and(|error| *error != ClientError::TooBig);
        answer
    }

    /// Asks the Mac one step of the sync.
    ///
    /// # Errors
    /// When the connection breaks, or the Mac does not know the request.
    pub async fn call(&mut self, call: Call) -> Result<Reply, ClientError> {
        // Sending a tree to the Trash keeps a version of it first, which takes as long as a sync may.
        let patience = if matches!(call, Call::Sync { .. } | Call::Trash { .. }) {
            SYNC_ANSWER
        } else {
            ANSWER
        };
        let space = self.space.clone();
        match self.step(Request::Sync { space, call }, patience).await? {
            Response::Sync { reply } => Ok(reply),
            _ => Err(ClientError::Protocol),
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
        let space = self.space.clone();
        match self.step(Request::Ai { space, call }, patience).await? {
            Response::Ai { reply } => Ok(reply),
            _ => Err(ClientError::Protocol),
        }
    }

    /// Asks the Mac one step of bringing a folder in.
    ///
    /// # Errors
    /// When the connection breaks, or the Mac does not know the request.
    pub async fn bring_in(&mut self, call: BringInCall) -> Result<BringInReply, ClientError> {
        let space = self.space.clone();
        let request = Request::BringIn { space, call };
        match self.step(request, BRING_IN_ANSWER).await? {
            Response::BringIn { reply } => Ok(reply),
            _ => Err(ClientError::Protocol),
        }
    }
}
