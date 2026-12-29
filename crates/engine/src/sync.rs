//! What a paired phone and its Mac say to each other to keep one author space: the requests, the rules for which files and paths
//! travel, and the scan that lists them. The two sides of the exchange are `Engine::serve_sync` on the Mac and
//! `Engine::sync_with_mac` on the phone; the channel is the hub's.
//!
//! A sync in short: the phone sends its base (the Mac's commit and the hash of each file both last held), its snapshots in order and
//! the files it changed. The Mac takes in what it lacks, joins what both changed (`vivarium_core::join_texts`) and answers with its
//! state; a text with a passage both changed is a conflict, which the Mac records nothing of and sends back for the author to decide.
//!
//! A sync may be cut anywhere. The phone gives each one an id; the Mac notes under it what it takes, file by file, and the phone asks
//! (`Call::Took`) before it says anything else, so that both start again from what they really hold.

use std::collections::BTreeMap;
use std::path::{Component, Path, PathBuf};

use serde::{Deserialize, Serialize};

mod listing;
mod places;
pub(crate) use listing::{
    Found, Listing, Spelling, covers, gone, left_its_place, list, read_one, spelling,
};
pub(crate) use places::{Place, Places, settled};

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

/// The files under `.vivarium/` that travel with the space; nothing else hidden does.
const SHARED_HIDDEN: [&str; 4] = [
    crate::kit::WORK_TYPES,
    crate::engine::MAP_PINS,
    crate::metrics_aside::AT,
    // What the voice keeps beside its files (the versions of each trait, what she said is not her): Tu voz writes it on both sides.
    crate::voice::memory::FILE,
];
/// The hidden files of one work that travel too, by their name inside the work: the author's own types, where they pinned the
/// nodes of the map and what they set aside in Métricas.
const SHARED_IN_WORK: [&str; 4] = [
    crate::kit::WORK_TYPES,
    crate::engine::MAP_PINS,
    crate::metrics_aside::AT,
    // What the work said when she last marked it as published: any device says what changed since.
    crate::engine::PUBLICATION_RECORD,
];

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
    /// The files both sides never had that come in another round, when this one carries removals: one of them may be a file that is
    /// not at its place any more.
    #[serde(default)]
    pub later: Vec<FileState>,
    /// What waits to be moved on one side, as the last sync left it. The phone tells each by the name both had.
    #[serde(default)]
    pub places: Vec<Place>,
    /// The device's own name, for the Mac's version history.
    pub device: String,
    /// What the phone calls this sync: the Mac notes under it what it takes, for a phone that never heard the answer.
    #[serde(default)]
    pub id: String,
}

/// A file one side leaves out of a sync, and why.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LeftOut {
    /// The file, or the folder with all it holds; empty for the whole space.
    pub path: String,
    /// Why, a word: one of [`LeftOut`]'s.
    pub reason: String,
}

impl LeftOut {
    /// It is bigger than what travels.
    pub(crate) const BIG: &'static str = "big";
    /// It is a link, or a file with a second name.
    pub(crate) const LINKED: &'static str = "linked";
    /// It could not be read, or the folder could not be listed.
    pub(crate) const UNREADABLE: &'static str = "unreadable";
    /// Its name has characters that do not travel, or its path is too long.
    pub(crate) const NAME: &'static str = "name";
    /// Another file has the same name but for case or accents.
    pub(crate) const SAME_NAME: &'static str = "sameName";
    /// The space holds more files than one sync takes.
    pub(crate) const MANY: &'static str = "many";
    /// She is typing in it: it waits for her to stop.
    pub(crate) const TYPING: &'static str = "typing";
    /// It moved or was removed on the phone, and it is open on the Mac: it waits until it is not.
    pub(crate) const OPEN: &'static str = "open";
    /// It moved on one side and there is more than one it could be: all of them stay.
    pub(crate) const TWICE: &'static str = "twice";
    /// It changed while it was being written: the next sync takes it.
    pub(crate) const AGAIN: &'static str = "again";
    /// The disk did not take it.
    pub(crate) const FAILED: &'static str = "failed";

    pub(crate) fn new(path: &str, reason: &str) -> Self {
        Self {
            path: path.to_owned(),
            reason: reason.to_owned(),
        }
    }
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

/// A text with a passage both sides changed: the Mac recorded nothing of it. The phone works the passages out from the three texts.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Conflict {
    /// The file.
    pub path: String,
    /// The hash of the Mac's version; none when the Mac has no such file.
    pub mac_hash: Option<String>,
    /// The hash of the text both started from, which the phone asks for (`Call::Read`); none when the Mac does not know it.
    #[serde(default)]
    pub base_hash: Option<String>,
    /// Whether it is no text: only one side can be kept whole.
    pub binary: bool,
}

/// What both sides hold of a file from now on.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum Agreed {
    /// The file both had at `from`, or the folder with all it holds, is at `to` on both.
    Moved {
        /// Where both had it.
        from: String,
        /// Where both have it.
        to: String,
    },
    /// Both hold a text with this one in it; none when neither has the file.
    Text {
        /// The file.
        path: String,
        /// The hash of the text.
        hash: Option<String>,
    },
    /// Both hold these notes of a part, each with the hash of its record.
    Notes {
        /// The part's file.
        path: String,
        /// The hash of each note's record by its id.
        notes: BTreeMap<String, String>,
    },
}

/// Where `path` is once `from` (a file, or a folder with all it holds) is at `to`; none when it is not one of its files.
pub(crate) fn moved_path(path: &str, from: &str, to: &str) -> Option<String> {
    let rest = path.strip_prefix(from)?;
    (rest.is_empty() || rest.starts_with('/')).then(|| format!("{to}{rest}"))
}

/// Gives the entries of a list kept by path the paths they have once `from` is at `to`.
pub(crate) fn rekey<T>(listed: &mut BTreeMap<String, T>, from: &str, to: &str) {
    for (path, value) in std::mem::take(listed) {
        let now = moved_path(&path, from, to).unwrap_or(path);
        listed.insert(now, value);
    }
}

impl Agreed {
    /// Counts it in what both sides hold of the files.
    pub(crate) fn settle(self, base: &mut BTreeMap<String, String>) {
        match self {
            Agreed::Notes { .. } => {}
            Agreed::Moved { from, to } => rekey(base, &from, &to),
            Agreed::Text {
                path,
                hash: Some(hash),
            } => {
                base.insert(path, hash);
            }
            Agreed::Text { path, hash: None } => {
                base.remove(&path);
            }
        }
    }
}

/// A file, or a work's folder, that has another place or another spelling on the Mac: the phone takes it there, with what hangs from
/// it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Moved {
    /// Where both had it.
    pub was: String,
    /// Where the phone has it.
    pub from: String,
    /// Where it goes.
    pub to: String,
}

/// What the Mac answers when it has taken the phone's changes in.
#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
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
    /// What both sides hold from now on, in the order it came to be.
    #[serde(default)]
    pub agreed: Vec<Agreed>,
    /// The files the phone has to take to another place.
    #[serde(default)]
    pub moved: Vec<Moved>,
    /// What the Mac left out, each with its reason.
    #[serde(default)]
    pub left: Vec<LeftOut>,
    /// The files, and the folders with all they hold, that this sync leaves as each side has them.
    #[serde(default)]
    pub waits: Vec<String>,
    /// What the phone moved and the Mac cannot move yet.
    #[serde(default)]
    pub places: Vec<Place>,
    /// The id of the author space the Mac has open, for the phone to keep.
    #[serde(default)]
    pub space: Option<String>,
}

/// What the phone asks of the sync.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum Call {
    /// The phone's changes; the Mac merges when it holds every file they name. Up to version 6 it was `sync`, and its answer did not
    /// say what each side left where it was: neither version may take the other's.
    #[serde(rename = "round")]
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
        /// The hash of the text both started from, when it is that one and not the file's own.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        base: Option<String>,
    },
    /// What the Mac took of the sync with this id, which the phone never heard the end of.
    Took {
        /// The sync's id.
        id: String,
        /// The Mac's commit the phone was based on, for a Mac whose space lost its id.
        #[serde(default)]
        base: String,
    },
    /// What each of the Mac's parts with notes comes to, in one hash per part.
    NoteDigests,
    /// One part's notes, which the Mac merges note by note into its own.
    Notes {
        /// The part's notes on the phone, with what it last agreed with the Mac.
        part: crate::engine::PartNotes,
    },
    /// Asks the Mac to send a tree of the space to its Trash, which the phone has none of: the tree then leaves the phone with the
    /// next sync. A phone never removes a tree by itself.
    Trash {
        /// The tree's folder, by its name in the space.
        folder: String,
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
        merged: Box<Merged>,
    },
    /// What the Mac took of a sync that was cut; nothing when it does not know it.
    Took {
        /// What both sides hold because of it.
        agreed: Vec<Agreed>,
        /// Whether the phone's versions it carried are in the Mac's history.
        recorded: bool,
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
    /// The tree is in the Mac's Trash.
    Trashed,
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
    /// The file where the Mac notes what it takes of this phone's last sync, in its own data folder.
    pub noted: &'a Path,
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
    if shared_hidden(path) {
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

/// Whether `path` is one of the few hidden files that travel.
fn shared_hidden(path: &str) -> bool {
    SHARED_HIDDEN.contains(&path) || in_work(path)
}

/// Whether `path` is one of the hidden files of a work that travel: a folder with a plain visible name, then that file.
fn in_work(path: &str) -> bool {
    path.split_once('/').is_some_and(|(work, inside)| {
        SHARED_IN_WORK.contains(&inside)
            && !work.is_empty()
            && !work.starts_with('.')
            && work.len() <= 255
            && !work.contains('\\')
            && !work.chars().any(char::is_control)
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
        for own in ["species.md", "templates/cancion.md", "material/marea.md"] {
            assert!(travels(&format!("tidewater/{own}")), "{own}");
        }
        assert!(travels("vivarium.yml"));
        assert!(travels(".vivarium/types.json"));
        // E163: the material travels as any file of a tree; what was taken out stays on its device.
        assert!(travels("tidewater/material/2026-12-09-1.md"));
        assert!(travels(
            "tidewater/material/2026-12-09-1.assets/2026-12-09-1.pdf"
        ));
        assert!(!travels("tidewater/.vivarium/removed/2026-12-09-1.md"));
        for own in ["metrics-set-aside", "types", "map-pins"] {
            assert!(travels(&format!("tidewater/.vivarium/{own}.json")), "{own}");
        }
        for refused in [
            "tidewater/.vivarium/index.sqlite",
            "../.vivarium/metrics-set-aside.json",
            ".git/.vivarium/metrics-set-aside.json",
            "a/b/.vivarium/metrics-set-aside.json",
        ] {
            assert!(!travels(refused), "{refused:?}");
        }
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
