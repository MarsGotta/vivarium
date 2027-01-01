//! One conversation with a phone, from its first word to what each of its requests is answered with.

use std::sync::Arc;
use std::time::Duration;

use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt, ReadHalf, WriteHalf};
use tokio::net::TcpStream;
use tokio::time::timeout;
use tokio_rustls::TlsAcceptor;
use tokio_rustls::server::TlsStream;

use crate::base::trouble_log::{Level, Line, note};
use crate::phone::link::pairings::noted_at;
use crate::phone::link::strangers::Stranger;
use crate::phone::link::wire::{self, PROTOCOL, SYNC_FRAME};
use crate::phone::link::{Caller, Inner, tls};

/// How long a phone has to say its first word, and how long a paired one may stay silent.
const FIRST_WORD: Duration = Duration::from_secs(10);
const IDLE: Duration = Duration::from_secs(120);
/// How long a `hello` waits to hear from Claude and Codex before it answers with what the Mac last knew of them.
const AGENTS: Duration = Duration::from_secs(4);
/// How long a goodbye waits for the phone to have read it.
const GOODBYE: Duration = Duration::from_secs(1);

/// What the Mac says to one request of a paired phone.
async fn answer(inner: &Arc<Inner>, fingerprint: &str, request: wire::Request) -> wire::Response {
    match request {
        wire::Request::Link(wire::Knock::Pair { token, name }) => {
            answer_pair(inner, fingerprint, true, &token, &name).await
        }
        wire::Request::Link(wire::Knock::Hello) => answer_hello(inner).await,
        wire::Request::Step(asked) => answer_step(inner, fingerprint, asked).await,
    }
}

/// The answer to a pairing: a phone already paired is told so; a new one waits for the author's «Conectar».
async fn answer_pair(
    inner: &Arc<Inner>,
    fingerprint: &str,
    paired: bool,
    token: &str,
    name: &str,
) -> wire::Response {
    let accepted = paired
        || match inner.begin_pairing(fingerprint, token, name) {
            Ok(id) => inner.answer_of(id).await,
            Err(_) => false,
        };
    if accepted {
        wire::Notice::Paired {
            name: inner.name.clone(),
        }
        .into()
    } else {
        wire::Notice::Refused.into()
    }
}

/// The answer to `hello`: who the Mac is, whether Claude and Codex are connected on it and which author space it has open. Asking Claude
/// and Codex may take longer than a phone waits, so past a few seconds the answer is what the Mac last knew of them.
async fn answer_hello(inner: &Arc<Inner>) -> wire::Response {
    let host = inner.host.clone();
    let space = tokio::task::spawn_blocking(move || host.and_then(|host| host.space()));
    let asked = Arc::clone(inner);
    let fresh = tokio::task::spawn_blocking(move || asked.ask_agents());
    let known = match timeout(AGENTS, fresh).await {
        Ok(Ok(Some(now))) => Some(now),
        _ => inner.known_agents(),
    };
    wire::Notice::Hello {
        protocol: PROTOCOL,
        name: inner.name.clone(),
        claude: known.is_some_and(|agents| agents.claude),
        codex: known.is_some_and(|agents| agents.codex),
        known: known.is_some(),
        space: space.await.ok().flatten(),
    }
    .into()
}

/// What the Mac's host says to one step of a paired phone.
async fn answer_step(inner: &Arc<Inner>, fingerprint: &str, asked: wire::Asked) -> wire::Response {
    let wire::Asked {
        channel,
        space,
        call,
    } = asked;
    let Some(host) = inner.host.clone() else {
        return unknown_request();
    };
    let Some(device) = inner.device_name(fingerprint) else {
        return wire::Response::refused(channel, "noSpace");
    };
    let folder = inner.folder.clone();
    let noted = noted_at(&inner.folder, fingerprint);
    let about = channel.clone();
    let answered = tokio::task::spawn_blocking(move || {
        let caller = Caller {
            folder: &folder,
            noted: &noted,
            device: &device,
            space: space.as_deref(),
        };
        host.answer(&caller, &about, call.get())
    });
    match answered.await {
        Ok(Some(reply)) => wire::Response::Step(wire::Told { channel, reply }),
        Ok(None) => unknown_request(),
        Err(_) => wire::Response::refused(channel, "bad"),
    }
}

/// A request this Mac does not know, which the phone is told as that.
fn unknown_request() -> wire::Response {
    note(Level::Warn, Line::new("device", "unknown-request"));
    wire::Notice::Unknown.into()
}

/// Closes a connection so that what was last said, or the handshake's refusal, is read before it is gone: a socket closed over bytes
/// nobody read is reset, and the reset takes the last words with it.
async fn goodbye<S: AsyncRead + AsyncWrite + Unpin>(mut stream: S) {
    let _ = timeout(GOODBYE, async {
        let _ = stream.shutdown().await;
        let mut rest = [0_u8; 1024];
        while matches!(stream.read(&mut rest).await, Ok(read) if read > 0) {}
    })
    .await;
}

/// What a connection said: a request, something this Mac does not know, or nothing more.
pub(super) enum Heard {
    Request(Box<wire::Request>),
    Unknown,
    Nothing,
}

/// A conversation with the device behind a certificate, once the handshake is done.
pub(super) struct Talk {
    inner: Arc<Inner>,
    pub(super) fingerprint: String,
    reader: ReadHalf<TlsStream<TcpStream>>,
    writer: WriteHalf<TlsStream<TcpStream>>,
}

/// The handshake and the first request, for as long as the connection keeps its place at the door.
pub(super) async fn first_word(
    inner: &Arc<Inner>,
    acceptor: &TlsAcceptor,
    stream: TcpStream,
    stranger: Stranger,
) -> Option<(Talk, Heard)> {
    let word = async {
        let tls = match timeout(FIRST_WORD, acceptor.accept(stream).into_fallible()).await {
            Ok(Ok(tls)) => tls,
            Ok(Err((_, stream))) => {
                goodbye(stream).await;
                return None;
            }
            Err(_) => return None,
        };
        let fingerprint = tls::peer_fingerprint(tls.get_ref().1.peer_certificates())?;
        let (reader, writer) = tokio::io::split(tls);
        let mut talk = Talk {
            inner: Arc::clone(inner),
            fingerprint,
            reader,
            writer,
        };
        let first = talk.hear(FIRST_WORD).await;
        Some((talk, first))
    };
    tokio::select! {
        () = stranger.put_out() => None,
        word = word => word,
    }
}

impl Talk {
    /// Reads the next request. Only a device the Mac knows may send more than a short word.
    async fn hear(&mut self, wait: Duration) -> Heard {
        let limit = if self.inner.is_paired(&self.fingerprint) {
            SYNC_FRAME
        } else {
            wire::MAX_FRAME
        };
        match timeout(wait, wire::read(&mut self.reader, limit)).await {
            Ok(Ok(request)) => Heard::Request(Box::new(request)),
            Ok(Err(wire::WireError::Malformed)) => {
                note(Level::Warn, Line::new("device", "unknown-request"));
                Heard::Unknown
            }
            _ => Heard::Nothing,
        }
    }

    /// Answers what was heard and what follows, until the phone stops or is not paired.
    pub(super) async fn go_on(mut self, first: Heard) {
        let mut heard = first;
        loop {
            let more = match heard {
                Heard::Nothing => return,
                heard if self.inner.is_paired(&self.fingerprint) => self.reply(heard).await,
                heard => self.meet(heard).await,
            };
            if !more {
                break;
            }
            let (inner, fingerprint) = (Arc::clone(&self.inner), self.fingerprint.clone());
            heard = tokio::select! {
                biased;
                () = inner.removed(&fingerprint) => {
                    self.say(&wire::Notice::Unpaired.into()).await;
                    break;
                }
                next = self.hear(IDLE) => next,
            };
        }
        goodbye(self.reader.unsplit(self.writer)).await;
    }

    /// Answers a paired phone. Removing it ends the conversation at once: it is told so and hears no answer, whatever was being
    /// prepared for it.
    async fn reply(&mut self, heard: Heard) -> bool {
        let (inner, fingerprint) = (Arc::clone(&self.inner), self.fingerprint.clone());
        let prepared = async {
            match heard {
                Heard::Request(request) => answer(&inner, &fingerprint, *request).await,
                _ => wire::Notice::Unknown.into(),
            }
        };
        let response = tokio::select! {
            biased;
            () = inner.removed(&fingerprint) => {
                self.say(&wire::Notice::Unpaired.into()).await;
                return false;
            }
            response = prepared => response,
        };
        tokio::select! {
            biased;
            () = inner.removed(&fingerprint) => false,
            said = self.say(&response) => said,
        }
    }

    /// Answers a device that is not paired: it may present a pairing token, and nothing else it says is understood.
    async fn meet(&mut self, heard: Heard) -> bool {
        let response = if let Heard::Request(request) = heard
            && let wire::Request::Link(wire::Knock::Pair { token, name }) = *request
        {
            answer_pair(&self.inner, &self.fingerprint, false, &token, &name).await
        } else {
            wire::Notice::Unpaired.into()
        };
        let paired = matches!(response, wire::Response::Link(wire::Notice::Paired { .. }));
        self.say(&response).await && paired
    }

    /// Says a response, or that it does not fit in a frame.
    async fn say(&mut self, response: &wire::Response) -> bool {
        match wire::write(&mut self.writer, response).await {
            Err(wire::WireError::TooBig) => {
                let too_big = wire::Response::from(wire::Notice::TooBig);
                wire::write(&mut self.writer, &too_big).await.is_ok()
            }
            said => said.is_ok(),
        }
    }
}
