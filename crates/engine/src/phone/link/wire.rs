//! What the two devices say to each other once the channel is up: frames of JSON, each led by its length in four bytes.
//! Before a phone is paired the Mac reads nothing larger than [`MAX_FRAME`]; a paired phone's frames may carry a piece of a file
//! and are read up to [`SYNC_FRAME`]. A frame is one of the channel's own words, or a step of a conversation it only carries: the
//! conversation's name and the JSON of what is said, which the two ends of it read.

use std::time::Duration;

use serde::de::{DeserializeOwned, Error as _};
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::value::{RawValue, to_raw_value};
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};
use tokio::time::timeout;

/// The largest frame either side accepts.
pub(super) const MAX_FRAME: usize = 16 * 1024;

/// The largest frame a paired device sends or accepts: a piece of a file in base64, or the list of a sync's files.
pub(super) const SYNC_FRAME: usize = 8 * 1024 * 1024;

/// How much of a frame is written at a time, and how long the other side has to take each piece: a side that stops reading is let go,
/// while a slow one that goes on reading is not.
const PIECE: usize = 64 * 1024;
const PIECE_TAKEN: Duration = Duration::from_secs(if cfg!(test) { 3 } else { 30 });

/// The version of this conversation, announced in the Mac's `hello`: 2 added the sync, 3 the AI through the Mac, 6 the author space each
/// request is about and an answer for a phone that is not paired, 7 a sync that can be cut anywhere and says what moved and what did not
/// travel, 8 the files the author's own types, map and metrics live in inside each work, 9 the phone's calls to rename, pin, delete and
/// take back a conversation of the Mac, 10 roots kept as properties and connections, with the templates, the species and the material each
/// work carries in its folder. A step of a sync whose meaning changes takes another name on the wire, so that an app of another
/// version answers that it does not know it before it writes anything.
pub(super) const PROTOCOL: u32 = 10;

/// What the phone asks.
#[derive(Debug, Clone, Serialize)]
#[serde(untagged)]
pub(super) enum Request {
    Link(Knock),
    Step(Asked),
}

/// What a phone asks of the channel itself.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub(super) enum Knock {
    /// Pairing: the token from the QR code and the name the phone gives itself.
    Pair { token: String, name: String },
    /// Who is there, and what the Mac can do for the phone.
    Hello,
}

/// A step of a conversation with the Mac's host: only a paired phone is heard.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub(super) struct Asked {
    #[serde(rename = "type")]
    pub(super) channel: String,
    /// The id of the space the phone holds; none while it has not met the Mac's.
    #[serde(default)]
    pub(super) space: Option<String>,
    pub(super) call: Box<RawValue>,
}

/// What the Mac answers.
#[derive(Debug, Clone, Serialize)]
#[serde(untagged)]
pub(super) enum Response {
    Link(Notice),
    Step(Told),
}

/// What the Mac says of the channel itself.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub(super) enum Notice {
    /// The phone is paired.
    Paired { name: String },
    /// The Mac's name, whether Claude and Codex are connected on it and the id of the author space it has open.
    Hello {
        protocol: u32,
        name: String,
        claude: bool,
        codex: bool,
        /// Whether the Mac knows yet how Claude and Codex stand: asking them may take longer than a `hello` waits.
        #[serde(default = "yes")]
        known: bool,
        #[serde(default)]
        space: Option<String>,
    },
    /// The token did not open the pairing, for any reason; the Mac never says which.
    Refused,
    /// The Mac does not know the request.
    Unknown,
    /// The Mac does not know this phone: it was removed, or never paired.
    Unpaired,
    /// The answer does not fit in a frame.
    TooBig,
}

/// The Mac's answer to a step.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub(super) struct Told {
    #[serde(rename = "type")]
    pub(super) channel: String,
    pub(super) reply: Box<RawValue>,
}

/// A refusal of the channel's own, in words every conversation reads as one of its refusals.
#[derive(Serialize)]
struct Refusal<'a> {
    #[serde(rename = "type")]
    kind: &'a str,
    reason: &'a str,
    detail: &'a str,
}

impl From<Notice> for Response {
    fn from(notice: Notice) -> Self {
        Self::Link(notice)
    }
}

impl Response {
    /// The answer to a step nobody could take to the host.
    pub(super) fn refused(channel: String, reason: &str) -> Self {
        let said = to_raw_value(&Refusal {
            kind: "refused",
            reason,
            detail: "",
        });
        said.map_or_else(
            |_| Notice::Unknown.into(),
            |reply| Self::Step(Told { channel, reply }),
        )
    }
}

impl<'de> Deserialize<'de> for Request {
    fn deserialize<D: Deserializer<'de>>(from: D) -> Result<Self, D::Error> {
        step_or_word(from, Self::Step, Self::Link)
    }
}

impl<'de> Deserialize<'de> for Response {
    fn deserialize<D: Deserializer<'de>>(from: D) -> Result<Self, D::Error> {
        step_or_word(from, Self::Step, Self::Link)
    }
}

/// Reads a frame that carries something as the step it is, and any other as one of the channel's own words. The JSON it carries
/// is kept as it was written, which serde's own untagged enums cannot do.
fn step_or_word<'de, D, Step, Word, Frame>(
    from: D,
    step: fn(Step) -> Frame,
    word: fn(Word) -> Frame,
) -> Result<Frame, D::Error>
where
    D: Deserializer<'de>,
    Step: DeserializeOwned,
    Word: DeserializeOwned,
{
    let frame = Box::<RawValue>::deserialize(from)?;
    serde_json::from_str(frame.get())
        .map(step)
        .or_else(|_| serde_json::from_str(frame.get()).map(word))
        .map_err(D::Error::custom)
}

fn yes() -> bool {
    true
}

/// Why a frame could not be read or written.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum WireError {
    /// The other side closed, or the stream broke.
    Closed,
    /// The other side does not accept this one's certificate.
    Refused,
    /// The other side stopped reading.
    Stalled,
    /// The frame is larger than either side accepts.
    TooBig,
    /// The frame is not the JSON that was expected.
    Malformed,
}

/// Why a read ended: in TLS 1.3 the refusal of a certificate arrives with the first answer, not at the handshake.
fn ended(error: &std::io::Error) -> WireError {
    use rustls::AlertDescription::{AccessDenied, BadCertificate, CertificateUnknown};
    let refused = error
        .get_ref()
        .and_then(|inner| inner.downcast_ref::<rustls::Error>())
        .is_some_and(|inner| {
            matches!(
                inner,
                rustls::Error::AlertReceived(AccessDenied | BadCertificate | CertificateUnknown)
            )
        });
    if refused {
        WireError::Refused
    } else {
        WireError::Closed
    }
}

/// Reads one frame.
pub(super) async fn read<R, T>(reader: &mut R, limit: usize) -> Result<T, WireError>
where
    R: AsyncRead + Unpin,
    T: DeserializeOwned,
{
    let mut head = [0_u8; 4];
    reader
        .read_exact(&mut head)
        .await
        .map_err(|error| ended(&error))?;
    let length = usize::try_from(u32::from_be_bytes(head)).map_err(|_| WireError::TooBig)?;
    if length > limit {
        return Err(WireError::TooBig);
    }
    let mut body = vec![0_u8; length];
    reader
        .read_exact(&mut body)
        .await
        .map_err(|error| ended(&error))?;
    serde_json::from_slice(&body).map_err(|_| WireError::Malformed)
}

/// Writes one frame.
pub(super) async fn write<W, T>(writer: &mut W, value: &T) -> Result<(), WireError>
where
    W: AsyncWrite + Unpin,
    T: Serialize,
{
    let body = serde_json::to_vec(value).map_err(|_| WireError::Malformed)?;
    if body.len() > SYNC_FRAME {
        return Err(WireError::TooBig);
    }
    let length = u32::try_from(body.len()).map_err(|_| WireError::TooBig)?;
    let head = length.to_be_bytes();
    let pieces = std::iter::once(head.as_slice()).chain(body.chunks(PIECE));
    for piece in pieces {
        within(writer.write_all(piece)).await?;
    }
    within(writer.flush()).await
}

/// One step of a write, for as long as the other side has to take it.
async fn within(step: impl Future<Output = std::io::Result<()>>) -> Result<(), WireError> {
    match timeout(PIECE_TAKEN, step).await {
        Ok(Ok(())) => Ok(()),
        Ok(Err(_)) => Err(WireError::Closed),
        Err(_) => Err(WireError::Stalled),
    }
}
