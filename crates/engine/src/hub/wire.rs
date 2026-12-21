//! What the two devices say to each other once the channel is up: frames of JSON, each led by its length in four bytes.
//! Before a phone is paired the Mac reads nothing larger than [`MAX_FRAME`]; a paired phone's frames may carry a piece of a file
//! and are read up to [`SYNC_FRAME`].

use crate::mac_ai::{AiCall, AiReply};
use crate::mac_bring_in::{BringInCall, BringInReply};
use crate::sync::{Call, Reply};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};

/// The largest frame either side accepts.
pub(super) const MAX_FRAME: usize = 16 * 1024;

/// The largest frame a paired device sends or accepts: a piece of a file in base64, or the list of a sync's files.
pub(super) const SYNC_FRAME: usize = 8 * 1024 * 1024;

/// The version of this conversation, announced in the Mac's `hello`: 2 added the sync, 3 the AI through the Mac.
pub(super) const PROTOCOL: u32 = 5;

/// What the phone asks.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub(super) enum Request {
    /// Pairing: the token from the QR code and the name the phone gives itself.
    Pair { token: String, name: String },
    /// Who is there, and what the Mac can do for the phone.
    Hello,
    /// A step of keeping the author space: only a paired phone is heard.
    Sync { call: Call },
    /// A request for the Mac's editorial team: only a paired phone is heard.
    Ai { call: AiCall },
    /// A step of bringing a folder in, done by the Mac's engine: only a paired phone is heard.
    BringIn { call: BringInCall },
}

/// What the Mac answers.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub(super) enum Response {
    /// The phone is paired.
    Paired { name: String },
    /// The Mac's name and whether Claude and Codex are connected on it.
    Hello {
        protocol: u32,
        name: String,
        claude: bool,
        codex: bool,
    },
    /// The token did not open the pairing, for any reason; the Mac never says which.
    Refused,
    /// The Mac's answer to a step of the sync.
    Sync { reply: Reply },
    /// The Mac's answer to a request for its editorial team.
    Ai { reply: AiReply },
    /// The Mac's answer to a step of bringing a folder in.
    BringIn { reply: BringInReply },
    /// The Mac does not know the request.
    Unknown,
}

/// Why a frame could not be read or written.
#[derive(Debug)]
pub(super) enum WireError {
    /// The other side closed, or the stream broke.
    Closed,
    /// The frame is larger than [`MAX_FRAME`].
    TooBig,
    /// The frame is not the JSON that was expected.
    Malformed,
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
        .map_err(|_| WireError::Closed)?;
    let length = usize::try_from(u32::from_be_bytes(head)).map_err(|_| WireError::TooBig)?;
    if length > limit {
        return Err(WireError::TooBig);
    }
    let mut body = vec![0_u8; length];
    reader
        .read_exact(&mut body)
        .await
        .map_err(|_| WireError::Closed)?;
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
    writer
        .write_all(&length.to_be_bytes())
        .await
        .map_err(|_| WireError::Closed)?;
    writer
        .write_all(&body)
        .await
        .map_err(|_| WireError::Closed)?;
    writer.flush().await.map_err(|_| WireError::Closed)
}
