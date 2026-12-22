//! What a paired phone and its Mac say to each other to keep one author space: the requests, the rules for which files and paths
//! travel, and the scan that lists them. The two sides of the exchange are `Engine::serve_sync` on the Mac and
//! `Engine::sync_with_mac` on the phone; the channel is the hub's.
//!
//! A sync in short: the phone sends its base (the Mac's commit and the hash of each file it came with), its snapshots in order and
//! the files it changed. The Mac takes in what it lacks, merges as git merges and answers with its state; a text changed on both
//! sides in the same place is a conflict, which the Mac records nothing of and sends back for the author to decide.

use std::collections::BTreeMap;
use std::io;
use std::path::{Component, Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::store::{Directory, hash};

/// The largest file that travels; a bigger one stays where it is.
pub(crate) const MAX_FILE: u64 = 64 * 1024 * 1024;
/// The most files a space may send in one listing.
pub(crate) const MAX_FILES: usize = 20_000;
/// The most bytes the Mac's inbox takes, and the most a folder brought in from the phone may weigh.
pub(crate) const MAX_INBOX: u64 = 1024 * 1024 * 1024;
/// The most bytes one sync may hold in memory at once, each distinct file counted once. The engine's own tests have a small one, so
/// that they pass it without moving hundreds of megabytes.
pub(crate) const MAX_MATERIALIZED: u64 = if cfg!(test) { 4 } else { 256 } * 1024 * 1024;
/// The most bytes of file contents one sync may name, counting each time a file is named.
pub(crate) const MAX_REFERENCED: u64 = 512 * 1024 * 1024;
/// The most files that may be half received at once.
pub(crate) const MAX_PARTS: usize = 64;
/// The most snapshots one sync carries.
pub(crate) const MAX_SNAPSHOTS: usize = 2_000;
/// The most files a snapshot may name.
pub(crate) const MAX_SNAPSHOT_FILES: usize = 4_000;
/// How many bytes of a file one frame carries.
pub(crate) const CHUNK: usize = 192 * 1024;
/// The most conflicting passages the Mac describes for one file.
pub(crate) const MAX_HUNKS: usize = 40;
/// The most characters of one side of a conflicting passage.
pub(crate) const MAX_HUNK_TEXT: usize = 8_000;

/// The files under `.vivarium/` that travel with the space; nothing else hidden does.
const SHARED_HIDDEN: [&str; 2] = [".vivarium/types.json", ".vivarium/map-pins.json"];

/// One file as one side holds it: its hash, or none when the side has removed it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FileState {
    /// The path inside the author space.
    pub path: String,
    /// The SHA-256 of its bytes; none when removed.
    pub hash: Option<String>,
    /// Its size in bytes.
    pub size: u64,
}

/// A version the phone kept, which the Mac records with its own time and name.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Snapshot {
    /// The snapshot's id on the phone.
    pub id: String,
    /// The name the history lists it by.
    pub name: String,
    /// Whether the phone made it by itself after a pause.
    pub automatic: bool,
    /// When it was made, in seconds since 1970.
    pub at: u32,
    /// The files it holds.
    pub files: Vec<FileState>,
}

/// What the phone tells the Mac in a sync.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Begin {
    /// The Mac's commit the phone last received; empty before the first sync.
    pub base_commit: String,
    /// The hash of every file the phone came with.
    pub base: BTreeMap<String, String>,
    /// The phone's versions the Mac has not recorded, oldest first.
    pub snapshots: Vec<Snapshot>,
    /// The files whose hash differs from the base, and those removed.
    pub changed: Vec<FileState>,
    /// The device's own name, for the Mac's version history.
    pub device: String,
}

/// One passage where both sides changed the same lines.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Hunk {
    /// What the passage said where both started.
    pub base: String,
    /// What the Mac's version says.
    pub mac: String,
    /// What the phone's version says.
    pub phone: String,
}

/// A text the Mac did not merge: it holds both versions, and the Mac recorded nothing of it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Conflict {
    /// The file.
    pub path: String,
    /// The hash of the Mac's version; none when the Mac has no such file.
    pub mac_hash: Option<String>,
    /// Whether it is no text: only one side can be kept whole.
    pub binary: bool,
    /// The passages that differ, with what both started from.
    pub hunks: Vec<Hunk>,
}

/// What the Mac answers when it has taken the phone's changes in.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Merged {
    /// The Mac's commit after the merge; empty when the space keeps no versions.
    pub commit: String,
    /// Every file the Mac holds of the author space now.
    pub files: Vec<FileState>,
    /// The texts that need the author.
    pub conflicts: Vec<Conflict>,
    /// How many of the phone's changes the Mac took in.
    pub taken: u32,
    /// The id of the author space the Mac has open, for the phone to keep.
    #[serde(default)]
    pub space: Option<String>,
}

/// What the phone asks of the sync.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum Call {
    /// The phone's changes; the Mac merges when it holds every file they name.
    Sync {
        /// The phone's base, snapshots and changed files.
        begin: Begin,
    },
    /// A piece of a file the Mac lacks, base64, from `offset`.
    Put {
        /// The SHA-256 of the whole file.
        hash: String,
        /// Where this piece starts.
        offset: u64,
        /// The size of the whole file.
        total: u64,
        /// The bytes, base64.
        data: String,
    },
    /// A piece of one of the Mac's files, from `offset`.
    Read {
        /// The file's path in the author space.
        path: String,
        /// Where the piece starts.
        offset: u64,
    },
    /// What each of the Mac's parts with notes comes to, in one hash per part.
    NoteDigests,
    /// One part's notes, which the Mac merges note by note into its own.
    Notes {
        /// The part's notes on the phone, with what it last agreed with the Mac.
        part: crate::engine::PartNotes,
    },
}

/// What the Mac answers.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum Reply {
    /// The Mac lacks these files: they are sent with `Put` and the sync is asked again.
    Missing {
        /// The hashes.
        hashes: Vec<String>,
    },
    /// The sync is done on the Mac.
    Merged {
        /// What the Mac holds and what needs the author.
        merged: Merged,
    },
    /// How much of a file the Mac holds now; all of it when `have` is the total.
    Stored {
        /// The file's hash.
        hash: String,
        /// How many bytes the Mac holds of it.
        have: u64,
    },
    /// A piece of a file.
    Chunk {
        /// The file.
        path: String,
        /// The size of the whole file.
        total: u64,
        /// Where this piece starts.
        offset: u64,
        /// The bytes, base64.
        data: String,
    },
    /// Each of the Mac's parts with notes, by its path, with what its notes come to.
    NoteDigests {
        /// The digests by part.
        parts: BTreeMap<String, String>,
    },
    /// A part's notes as the Mac holds them after taking the phone's in.
    Notes {
        /// The notes, and the ones both sides changed.
        merged: crate::engine::MergedNotes,
    },
    /// The Mac does not do it, and why: `noSpace`, `noVersions`, `tooBig`, `path`, `busy` or `bad`.
    Refused {
        /// The reason, a word.
        reason: String,
    },
}

impl Reply {
    /// A refusal with its reason.
    pub(crate) fn refused(reason: &str) -> Self {
        Reply::Refused {
            reason: reason.to_owned(),
        }
    }
}

/// Where a request comes from, which the Mac needs to answer it.
pub struct SyncContext<'a> {
    /// The folder the Mac keeps what phones sent and it has not merged yet, in its own data folder and never in the space.
    pub inbox: &'a Path,
    /// The name the phone gave itself.
    pub device: &'a str,
    /// The id of the author space the phone holds; none when it has not met the Mac's.
    pub space: Option<&'a str>,
}

/// Whatever answers a phone's sync requests on the Mac: the engine.
pub trait SyncHost: Send + Sync {
    /// Answers one request.
    fn serve(&self, context: &SyncContext<'_>, call: Call) -> Reply;

    /// The id of the author space the Mac has open; none when it has none open or the id cannot be kept.
    fn space(&self) -> Option<String> {
        None
    }

    /// Answers one request for the Mac's editorial team; a host that has none refuses it.
    fn serve_ai(
        &self,
        _context: &crate::mac_ai::AiContext<'_>,
        _call: crate::mac_ai::AiCall,
    ) -> crate::mac_ai::AiReply {
        crate::mac_ai::AiReply::refused("noSpace")
    }

    /// Answers one step of bringing a folder in; a host that has none refuses it.
    fn serve_bring_in(
        &self,
        _context: &crate::mac_ai::AiContext<'_>,
        _call: crate::mac_bring_in::BringInCall,
    ) -> crate::mac_bring_in::BringInReply {
        crate::mac_bring_in::BringInReply::refused("noSpace")
    }
}

/// Whether `hash` is the spelling of a SHA-256.
pub(crate) fn is_hash(hash: &str) -> bool {
    hash.len() == 64 && hash.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

/// Whether `path` is a file that travels: made of plain names only, below the space, hidden nowhere except in the few places
/// that are shared. It is the one question every path the other side sends is asked, before it is ever joined to anything.
pub(crate) fn travels(path: &str) -> bool {
    if SHARED_HIDDEN.contains(&path) {
        return true;
    }
    if path.is_empty() || path.len() > 1024 || path.contains(['\0', '\\']) || path.starts_with('/')
    {
        return false;
    }
    let parts: Vec<&str> = path.split('/').collect();
    parts.len() <= 16
        && parts.iter().all(|part| {
            !part.is_empty()
                && part.len() <= 255
                && !part.starts_with('.')
                && !part.chars().any(char::is_control)
        })
}

/// The path as a relative [`Path`] made only of plain names, or none.
pub(crate) fn relative(path: &str) -> Option<PathBuf> {
    if !travels(path) {
        return None;
    }
    let found = PathBuf::from(path);
    found
        .components()
        .all(|part| matches!(part, Component::Normal(_)))
        .then_some(found)
}

/// What a scan found of one file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Found {
    pub(crate) hash: String,
    pub(crate) size: u64,
}

/// The files of a space that travel, with their hashes. Links, hidden folders, files too big and a file with two names are left out.
pub(crate) fn scan(space: &Directory) -> io::Result<BTreeMap<String, Found>> {
    let mut found = BTreeMap::new();
    walk(space, Path::new(""), &mut found)?;
    for shared in SHARED_HIDDEN {
        if let Some((path, file)) = read_one(space, shared) {
            found.insert(path, file);
        }
    }
    Ok(found)
}

fn walk(space: &Directory, folder: &Path, found: &mut BTreeMap<String, Found>) -> io::Result<()> {
    let mut entries = space.entries(folder)?;
    entries.sort();
    for (name, is_dir) in entries {
        let Some(name) = name.to_str() else { continue };
        if !name.starts_with('.') {
            visit(space, &folder.join(name), is_dir, found)?;
        }
    }
    Ok(())
}

/// A folder is walked into; a file that travels and fits is read.
fn visit(
    space: &Directory,
    path: &Path,
    is_dir: bool,
    found: &mut BTreeMap<String, Found>,
) -> io::Result<()> {
    if is_dir {
        return walk(space, path, found);
    }
    if let Some(text) = path.to_str()
        && travels(text)
        && found.len() < MAX_FILES
        && let Some((path, file)) = read_one(space, text)
    {
        found.insert(path, file);
    }
    Ok(())
}

fn read_one(space: &Directory, path: &str) -> Option<(String, Found)> {
    let file = space.open_regular(Path::new(path)).ok()?;
    if file.metadata().ok()?.len() > MAX_FILE {
        return None;
    }
    let bytes = space.read(Path::new(path)).ok()?;
    Some((
        path.to_owned(),
        Found {
            hash: hash(&bytes),
            size: bytes.len() as u64,
        },
    ))
}

const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

/// Standard base64, padded.
pub(crate) fn encode(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for group in bytes.chunks(3) {
        let n = group.iter().enumerate().fold(0_u32, |sum, (i, byte)| {
            sum | (u32::from(*byte) << (16 - 8 * i))
        });
        for i in 0..4 {
            if i <= group.len() {
                out.push(char::from(ALPHABET[((n >> (18 - 6 * i)) & 63) as usize]));
            } else {
                out.push('=');
            }
        }
    }
    out
}

/// Standard base64, padded; none when the text is not.
pub(crate) fn decode(text: &str) -> Option<Vec<u8>> {
    let text = text.as_bytes();
    if !text.len().is_multiple_of(4) {
        return None;
    }
    let mut out = Vec::with_capacity(text.len() / 4 * 3);
    for quad in text.chunks(4) {
        let mut n = 0_u32;
        let mut real = 0;
        for (i, byte) in quad.iter().enumerate() {
            let value = if *byte == b'=' {
                if i < 2 {
                    return None;
                }
                0
            } else {
                if real != i {
                    return None;
                }
                real += 1;
                u32::try_from(ALPHABET.iter().position(|a| a == byte)?).ok()?
            };
            n |= value << (18 - 6 * i);
        }
        let bytes = n.to_be_bytes();
        out.extend_from_slice(&bytes[1..=real.saturating_sub(1)]);
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base64_round_trips_every_length() {
        for length in 0..40_usize {
            let bytes: Vec<u8> = (0..length)
                .map(|i| u8::try_from(i * 7 % 256).unwrap_or(0))
                .collect();
            assert_eq!(decode(&encode(&bytes)), Some(bytes));
        }
        assert_eq!(encode(b"Man"), "TWFu");
        assert_eq!(encode(b"Ma"), "TWE=");
        assert_eq!(decode("TWE="), Some(b"Ma".to_vec()));
        assert_eq!(decode("TW=u"), None);
    }

    #[test]
    fn only_plain_visible_paths_travel() {
        assert!(travels("tidewater/branches/part-1.md"));
        assert!(travels("vivarium.yml"));
        assert!(travels(".vivarium/types.json"));
        for refused in [
            "",
            "/etc/passwd",
            "../outside.md",
            "a/../b.md",
            "a//b.md",
            "./a.md",
            ".git/config",
            ".vivarium/phone/base.json",
            ".vivarium/index.sqlite",
            "work/.hidden.md",
            "a\\b.md",
            "a\0b.md",
        ] {
            assert!(!travels(refused), "{refused:?}");
        }
        assert!(relative("a/../b.md").is_none());
        assert!(relative("a/b.md").is_some());
    }
}
