//! What a side is receiving of a file, piece by piece, until it holds the whole of it.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::Write as _;
use std::os::unix::fs::FileExt;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use crate::base::base64::{decode, encode};
use crate::base::names::is_hash;
use crate::phone::rounds::{
    Begin, CHUNK, FileState, MAX_FILES, MAX_MATERIALIZED, MAX_REFERENCED, MAX_SNAPSHOT_FILES,
    MAX_SNAPSHOTS, Reply, Snapshot, travels,
};
use crate::store::layout::MAX_FILE;
use crate::store::{self, hash};

/// How long what a phone sent waits in the Mac's inbox for the rest of its sync.
pub(crate) const KEPT: Duration = Duration::from_secs(24 * 60 * 60);

pub(crate) fn inbox_file(inbox: &Path, hash: &str) -> PathBuf {
    inbox.join(hash)
}

pub(crate) fn is_text(bytes: &[u8]) -> bool {
    !bytes.contains(&0) && std::str::from_utf8(bytes).is_ok()
}

/// Whether every file a request lists has a plain path, a bounded size and, when it has one, a SHA-256.
pub(crate) fn states_ok(states: &[FileState]) -> bool {
    states.iter().all(|state| {
        travels(&state.path) && state.size <= MAX_FILE && state.hash.as_deref().is_none_or(is_hash)
    })
}

/// Whether the counts and lengths a request declares are within bounds.
pub(crate) fn fits(begin: &Begin) -> bool {
    begin.snapshots.len() <= MAX_SNAPSHOTS
        && begin.changed.len() + begin.later.len() <= MAX_FILES * 2
        && begin.base.len() <= MAX_FILES
        && begin.places.len() <= MAX_FILES
        && begin.device.chars().count() <= 80
        && !begin.device.contains('\0')
        && begin.id.len() <= 64
        && begin.base_commit.len() <= 64
        && begin.snapshots.iter().all(|snapshot| {
            snapshot.files.len() <= MAX_SNAPSHOT_FILES && !snapshot.name.contains('\0')
        })
}

/// Whether every path and hash a request names is well made.
pub(crate) fn named_ok(begin: &Begin) -> bool {
    begin
        .base
        .iter()
        .all(|(path, hash)| travels(path) && is_hash(hash))
        && states_ok(&begin.changed)
        && states_ok(&begin.later)
        && begin.places.iter().all(|place| {
            [&place.was, &place.phone, &place.mac]
                .iter()
                .all(|path| travels(path))
        })
        && begin
            .snapshots
            .iter()
            .all(|snapshot| states_ok(&snapshot.files))
}

/// What a request is allowed to say before the Mac looks at any file.
pub(crate) fn check(begin: &Begin) -> Result<(), &'static str> {
    if !fits(begin) {
        return Err("tooBig");
    }
    if named_ok(begin) { Ok(()) } else { Err("path") }
}

/// A piece of a file the Mac opened.
pub(crate) fn piece_from(file: &fs::File, path: &str, offset: u64) -> Reply {
    let total = file.metadata().map_or(0, |meta| meta.len());
    if total > MAX_FILE || offset > total {
        return Reply::refused("tooBig");
    }
    let wanted = usize::try_from((total - offset).min(CHUNK as u64)).unwrap_or(CHUNK);
    let mut piece = vec![0_u8; wanted];
    let mut read = 0;
    while read < wanted {
        match file.read_at(&mut piece[read..], offset + read as u64) {
            Ok(0) => break,
            Ok(count) => read += count,
            Err(_) => return Reply::refused("bad"),
        }
    }
    piece.truncate(read);
    Reply::Chunk {
        path: path.to_owned(),
        total,
        offset,
        data: encode(&piece),
    }
}

/// A piece of the text both sides started from, which the Mac kept in its inbox when it found the conflict.
pub(crate) fn read_kept(inbox: &Path, path: &str, hash: &str, offset: u64) -> Reply {
    if !is_hash(hash) || !travels(path) {
        return Reply::refused("path");
    }
    fs::File::open(inbox_file(inbox, hash)).map_or_else(
        |_| Reply::refused("path"),
        |file| piece_from(&file, path, offset),
    )
}

pub(crate) type Room = BTreeMap<PathBuf, u64>;

/// Drops a half-received file and the room promised to it, and refuses the piece.
pub(crate) fn discard(part: &Path, room: &mut Room) -> Reply {
    let _ = fs::remove_file(part);
    room.remove(part);
    Reply::refused("bad")
}

/// Promises the room a new upload declares, when the inbox has it and the number of uploads allows one more.
pub(crate) fn promise(
    inbox: &Path,
    part: &Path,
    total: u64,
    (room_cap, parts_cap): (u64, usize),
    room: &mut Room,
) -> Result<(), &'static str> {
    let in_inbox: Vec<PathBuf> = fs::read_dir(inbox)
        .map(|entries| entries.filter_map(Result::ok).map(|e| e.path()).collect())
        .unwrap_or_default();
    let parts = in_inbox
        .iter()
        .filter(|path| path.extension().is_some_and(|e| e == "part"))
        .count();
    let whole_bytes: u64 = in_inbox
        .iter()
        .filter(|path| path.extension().is_none_or(|e| e != "part"))
        .filter_map(|path| fs::metadata(path).ok())
        .map(|meta| meta.len())
        .sum();
    let reserved: u64 = room
        .iter()
        .filter(|(part, _)| part.starts_with(inbox))
        .map(|(_, total)| total)
        .sum();
    if parts >= parts_cap || whole_bytes + reserved + total > room_cap {
        return Err("tooBig");
    }
    room.insert(part.to_path_buf(), total);
    Ok(())
}

/// Adds a piece to the end of a half-received file.
pub(crate) fn append(part: &Path, bytes: &[u8]) -> std::io::Result<()> {
    fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(part)
        .and_then(|mut file| file.write_all(bytes))
}

/// Puts a file whole in the inbox, when it is what its hash says.
pub(crate) fn complete(
    part: &Path,
    whole: &Path,
    hash: &str,
    room: &mut Room,
) -> Result<(), Reply> {
    let whole_bytes = fs::read(part).unwrap_or_default();
    room.remove(part);
    if hash_of(&whole_bytes) != hash {
        let _ = fs::remove_file(part);
        return Err(Reply::refused("bad"));
    }
    fs::rename(part, whole).map_err(|_| Reply::refused("bad"))
}

pub(crate) fn stored(hash: &str, have: u64) -> Reply {
    Reply::Stored {
        hash: hash.to_owned(),
        have,
    }
}

/// The bytes of a piece, when the piece and what it says of its file are well made.
pub(crate) fn piece_of(hash: &str, offset: u64, total: u64, data: &str) -> Option<Vec<u8>> {
    let bytes = decode(data).filter(|bytes| bytes.len() <= 2 * CHUNK)?;
    (is_hash(hash) && total <= MAX_FILE && offset <= total).then_some(bytes)
}

/// Checks what an upload declared against what the Mac promised it, and promises the room of a new one.
pub(crate) fn open_upload(
    inbox: &Path,
    part: &Path,
    total: u64,
    caps: (u64, usize),
    room: &mut Room,
) -> Result<(), Reply> {
    let declared = room.get(part).copied();
    if declared.is_some_and(|declared| declared != total) {
        return Err(discard(part, room));
    }
    if declared.is_none() {
        // A new upload: the room it declares is promised now, and the number of uploads is bounded.
        promise(inbox, part, total, caps, room).map_err(Reply::refused)?;
    }
    Ok(())
}

/// Adds a piece that starts where the Mac's half-received file ends, and puts the file whole in the inbox when it is complete.
pub(crate) fn take_piece(
    (part, whole): (&Path, &Path),
    hash: &str,
    bytes: &[u8],
    (have, total): (u64, u64),
    room: &mut Room,
) -> Reply {
    let now = have + bytes.len() as u64;
    if now > total || append(part, bytes).is_err() {
        return discard(part, room);
    }
    if now == total
        && let Err(reply) = complete(part, whole, hash, room)
    {
        return reply;
    }
    stored(hash, now)
}

pub(crate) fn hash_of(bytes: &[u8]) -> String {
    hash(bytes)
}

/// Forgets what a phone sent long ago and never finished.
pub(crate) fn sweep(inbox: &Path) {
    let Ok(entries) = fs::read_dir(inbox) else {
        return;
    };
    for entry in entries.filter_map(Result::ok) {
        let old = entry
            .metadata()
            .and_then(|meta| meta.modified())
            .ok()
            .and_then(|time| SystemTime::now().duration_since(time).ok())
            .is_some_and(|age| age > KEPT);
        if old {
            let _ = fs::remove_file(entry.path());
        }
    }
}

/// Whether what the sync names fits in memory: each distinct file counted once, each time it is named counted against a larger cap,
/// and every size a phone declared is the size of what it sent.
pub(crate) fn within_room(
    inbox: &Path,
    begin: &Begin,
    needed: &BTreeSet<&str>,
) -> Result<(), &'static str> {
    let mut lengths: BTreeMap<&str, u64> = BTreeMap::new();
    for hash in needed {
        let length = fs::metadata(inbox_file(inbox, hash))
            .map_err(|_| "bad")?
            .len();
        lengths.insert(hash, length);
    }
    if lengths.values().sum::<u64>() > MAX_MATERIALIZED {
        return Err("tooBig");
    }
    if begin.changed.iter().any(|state| {
        state
            .hash
            .as_deref()
            .is_some_and(|hash| lengths.get(hash) != Some(&state.size))
    }) {
        return Err("bad");
    }
    let named: u64 = begin
        .changed
        .iter()
        .chain(begin.snapshots.iter().flat_map(|snapshot| &snapshot.files))
        .filter_map(|state| state.hash.as_deref())
        .filter_map(|hash| lengths.get(hash))
        .sum();
    if named > MAX_REFERENCED {
        return Err("tooBig");
    }
    Ok(())
}

/// The files a phone sent, each read once however many times it is named.
pub(crate) struct Inbox<'a> {
    pub(crate) dir: &'a Path,
    cache: std::cell::RefCell<BTreeMap<String, store::Bytes>>,
}

impl<'a> Inbox<'a> {
    pub(crate) fn new(dir: &'a Path) -> Self {
        Self {
            dir,
            cache: std::cell::RefCell::default(),
        }
    }

    pub(crate) fn get(&self, hash: &str) -> Result<store::Bytes, &'static str> {
        if let Some(held) = self.cache.borrow().get(hash) {
            return Ok(held.clone());
        }
        let bytes = std::sync::Arc::new(fs::read(inbox_file(self.dir, hash)).map_err(|_| "bad")?);
        self.cache
            .borrow_mut()
            .insert(hash.to_owned(), bytes.clone());
        Ok(bytes)
    }

    /// The bytes of a file a state names, none for one the phone removed.
    pub(crate) fn of_state(
        &self,
        state: &FileState,
    ) -> Result<(String, Option<store::Bytes>), &'static str> {
        let bytes = state
            .hash
            .as_deref()
            .map(|hash| self.get(hash))
            .transpose()?;
        Ok((state.path.clone(), bytes))
    }
}

pub(crate) fn taken_of(
    snapshot: &Snapshot,
    inbox: &Inbox<'_>,
) -> Result<store::Taken, &'static str> {
    let files = snapshot
        .files
        .iter()
        .map(|state| inbox.of_state(state))
        .collect::<Result<_, _>>()?;
    Ok(store::Taken {
        id: snapshot.id.clone(),
        name: snapshot
            .name
            .chars()
            .filter(|c| !c.is_control() || *c == ' ')
            .collect(),
        at: snapshot.at,
        files,
    })
}
