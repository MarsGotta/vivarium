//! The files a sync sends and asks for, in pieces.

use std::collections::BTreeSet;
use std::path::Path;

use crate::base::base64::{decode, encode};
use crate::phone::link::{ClientError, Session};
use crate::phone::rounds::told::{SyncError, SyncProgress, SyncStage, failed};
use crate::phone::rounds::{
    Begin, CHUNK, Call, FileState, Listing, Merged, Reply, Snapshot, relative, travels,
};
use crate::store::layout::MAX_FILE;
use crate::store::places::Places;
use crate::store::{self, Directory, hash};

/// What a sync of the phone sends, and what it needs to remember of it.
pub(crate) struct Outgoing {
    pub(crate) begin: Begin,
    /// The phone's files as they were when the list was made.
    pub(crate) listing: Listing,
    /// The files that differ from the base and are in no part of this round.
    pub(crate) apart: BTreeSet<String>,
    pub(crate) unsent: Vec<store::Unsent>,
    pub(crate) first_copy: bool,
}

/// The phone's snapshots as the Mac is told them. A file that never travels (a work's own `.vivarium/`, such as the decision log a new
/// tree starts) stays on the phone and out of what the Mac records, as it stays out of the files a sync sends.
pub(crate) fn snapshots_of(unsent: &[store::Unsent]) -> Vec<Snapshot> {
    unsent
        .iter()
        .map(|snapshot| Snapshot {
            id: snapshot.id.clone(),
            name: snapshot.name.clone(),
            automatic: snapshot.automatic,
            at: snapshot.at,
            files: snapshot
                .files
                .iter()
                .filter(|(path, _)| travels(path))
                .map(|(path, hash)| FileState {
                    path: path.clone(),
                    hash: hash.clone(),
                    size: 0,
                })
                .collect(),
        })
        .collect()
}

/// Asks the Mac to merge, sending what it lacks, up to three times.
pub(crate) async fn negotiate(
    session: &mut Session,
    (root, space): (&Path, &Directory),
    outgoing: &Outgoing,
    progress: &(dyn Fn(SyncProgress) + Sync),
) -> Result<Merged, SyncError> {
    let Outgoing { begin, unsent, .. } = outgoing;
    for _ in 0..3 {
        match session
            .call(Call::Sync {
                begin: begin.clone(),
            })
            .await?
        {
            Reply::Merged { merged } => return Ok(*merged),
            Reply::Missing { hashes } => {
                send_missing(session, (root, space), begin, unsent, &hashes, progress).await?;
            }
            Reply::Refused { reason } => return Err(SyncError::Refused(reason)),
            _ => return Err(SyncError::Link(ClientError::Protocol)),
        }
    }
    Err(SyncError::Refused("busy".to_owned()))
}

/// Sends the files the Mac said it lacks.
pub(crate) async fn send_missing(
    session: &mut Session,
    (root, space): (&Path, &Directory),
    begin: &Begin,
    unsent: &[store::Unsent],
    hashes: &[String],
    progress: &(dyn Fn(SyncProgress) + Sync),
) -> Result<(), SyncError> {
    let total = u32::try_from(hashes.len()).unwrap_or(u32::MAX);
    for (index, hash) in hashes.iter().enumerate() {
        progress(SyncProgress {
            stage: SyncStage::Sending,
            done: u32::try_from(index).unwrap_or(u32::MAX),
            total,
        });
        let bytes = bytes_for(root, space, begin, unsent, hash)?;
        upload(session, hash, &bytes).await?;
    }
    Ok(())
}

/// The bytes the Mac asked for, as the phone holds them now: a file that is not what it was when the list was made is not sent.
pub(crate) fn bytes_for(
    root: &Path,
    space: &Directory,
    begin: &Begin,
    unsent: &[store::Unsent],
    wanted: &str,
) -> Result<Vec<u8>, SyncError> {
    if let Some(state) = begin
        .changed
        .iter()
        .find(|state| state.hash.as_deref() == Some(wanted))
    {
        let at = Places(&begin.places).of_known(&state.path);
        let bytes = space
            .read(&relative(&at).ok_or(SyncError::Changed)?)
            .map_err(failed)?;
        return if hash(&bytes) == wanted {
            Ok(bytes)
        } else {
            Err(SyncError::Changed)
        };
    }
    for snapshot in unsent {
        for (path, hash_of) in &snapshot.files {
            if hash_of.as_deref() == Some(wanted)
                && let Some(bytes) = store::bytes_of(root, &snapshot.id, &root.join(path))
            {
                return Ok(bytes);
            }
        }
    }
    Err(SyncError::Changed)
}

pub(crate) async fn upload(
    session: &mut Session,
    hash: &str,
    bytes: &[u8],
) -> Result<(), SyncError> {
    let total = bytes.len() as u64;
    let mut offset = 0_u64;
    let mut stalled = 0;
    loop {
        let start = usize::try_from(offset).map_err(failed)?;
        let end = (start + CHUNK).min(bytes.len());
        let reply = session
            .call(Call::Put {
                hash: hash.to_owned(),
                offset,
                total,
                data: encode(&bytes[start..end]),
            })
            .await?;
        match reply {
            Reply::Stored { have, .. } if have >= total => return Ok(()),
            Reply::Stored { have, .. } => {
                stalled = if have == offset { stalled + 1 } else { 0 };
                if stalled > 2 {
                    return Err(SyncError::Refused("bad".to_owned()));
                }
                offset = have;
            }
            Reply::Refused { reason } => return Err(SyncError::Refused(reason)),
            _ => return Err(SyncError::Link(ClientError::Protocol)),
        }
    }
}

/// One of the Mac's files, whole and as its hash says. When the Mac holds another text there by now, or none, it is `Changed`.
pub(crate) async fn fetch(
    session: &mut Session,
    path: &str,
    wanted: &str,
) -> Result<Vec<u8>, SyncError> {
    fetch_piece_by_piece(session, path, None, wanted).await
}

/// The text both sides started from, which the Mac kept beside a conflict.
pub(crate) async fn fetch_base(
    session: &mut Session,
    path: &str,
    wanted: &str,
) -> Result<Vec<u8>, SyncError> {
    fetch_piece_by_piece(session, path, Some(wanted.to_owned()), wanted).await
}

/// The bytes of a file from `at` on, as many as fit in an answer, and how many the whole has.
pub(crate) async fn fetch_piece(
    session: &mut Session,
    (path, base): (&str, Option<String>),
    at: u64,
) -> Result<(u64, Vec<u8>), SyncError> {
    let call = Call::Read {
        path: path.to_owned(),
        offset: at,
        base,
    };
    let (total, offset, data) = match session.call(call).await? {
        Reply::Chunk {
            total,
            offset,
            data,
            ..
        } => (total, offset, data),
        // It is not there, or not as it was listed.
        Reply::Refused { reason } if ["path", "tooBig"].contains(&reason.as_str()) => {
            return Err(SyncError::Changed);
        }
        Reply::Refused { reason } => return Err(SyncError::Refused(reason)),
        _ => return Err(SyncError::Link(ClientError::Protocol)),
    };
    let piece = decode(&data).ok_or(SyncError::Link(ClientError::Protocol))?;
    if offset != at || total > MAX_FILE {
        return Err(SyncError::Changed);
    }
    Ok((total, piece))
}

pub(crate) async fn fetch_piece_by_piece(
    session: &mut Session,
    path: &str,
    base: Option<String>,
    wanted: &str,
) -> Result<Vec<u8>, SyncError> {
    let mut bytes = Vec::new();
    loop {
        let at = bytes.len() as u64;
        let (total, piece) = fetch_piece(session, (path, base.clone()), at).await?;
        bytes.extend_from_slice(&piece);
        if bytes.len() as u64 >= total {
            break;
        }
        if piece.is_empty() {
            return Err(SyncError::Changed);
        }
    }
    if hash(&bytes) == wanted {
        Ok(bytes)
    } else {
        Err(SyncError::Changed)
    }
}
