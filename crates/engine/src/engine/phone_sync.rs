//! Keeping the author space of a phone and its Mac the same: the Mac's half (`serve_sync`, which takes a phone's changes in and
//! merges them) and the phone's half (`sync_with_mac`, which sends its own and writes what the Mac sends back), and the
//! author's choice in a text both changed.
//!
//! Everything either side is told is checked before it is used: a path must be made of plain names (`sync::travels`) and is only
//! ever joined to the space through a `store::Directory`, which opens each component without following links; a hash must be a
//! SHA-256; sizes and counts are bounded. Every write goes through the store, a file at a time, over the bytes it was based on.
//!
//! The pieces: `matching` finds which file of one side is which of the other's, `deciding` what the Mac does about each, `mac` does it,
//! `phone` does what the answer asks of the phone, `landing` is every write of either, and `passages` the texts that wait for her.

use crate::trouble_log::Heeded;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::Write as _;
use std::os::unix::fs::FileExt;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use serde::Serialize;

use super::{Engine, EngineEvent, Moment, lock};
use crate::error::EngineError;
use crate::hub::{ClientError, Identity, MacTarget, Session};
use crate::store::{self, Directory, hash};
use crate::sync::{
    Begin, CHUNK, Call, FileState, Hunk, LeftOut, Listing, MAX_FILE, MAX_FILES, MAX_INBOX,
    MAX_MATERIALIZED, MAX_PARTS, MAX_REFERENCED, MAX_SNAPSHOT_FILES, MAX_SNAPSHOTS, Merged, Places,
    Reply, Snapshot, SyncContext, SyncHost, decode, encode, is_hash, relative, travels,
};

mod deciding;
pub(super) mod landing;
mod mac;
mod matching;
mod passages;
mod phone;
mod rounds;
mod start_over;

pub(super) use mac::go_on;
#[cfg(test)]
pub(super) use mac::stop;
use passages::Waiting;
pub(super) use phone::forget_offer;
use phone::{Landing, Left, changed_files};
pub use start_over::{Leaving, StartedOver};

/// How long after the editor last said the author was typing the part in it may hold text that is not saved yet: the editor says
/// so a few times a minute at most.
const TYPING: Duration = Duration::from_secs(30);

/// How long what a phone sent waits in the Mac's inbox for the rest of its sync.
const KEPT: Duration = Duration::from_secs(24 * 60 * 60);

impl SyncHost for Engine {
    fn serve(&self, context: &SyncContext<'_>, call: Call) -> Reply {
        self.serve_sync(context, call)
    }

    fn space(&self) -> Option<String> {
        self.space_id()
    }

    fn serve_ai(
        &self,
        context: &crate::mac_ai::AiContext<'_>,
        call: crate::mac_ai::AiCall,
    ) -> crate::mac_ai::AiReply {
        self.serve_phone_ai(context, call)
    }

    fn serve_bring_in(
        &self,
        context: &crate::mac_ai::AiContext<'_>,
        call: crate::mac_bring_in::BringInCall,
    ) -> crate::mac_bring_in::BringInReply {
        self.serve_phone_bring_in(context, call)
    }
}

// ---------------------------------------------------------------------------------------------------------------------
// The Mac
// ---------------------------------------------------------------------------------------------------------------------

fn inbox_file(inbox: &Path, hash: &str) -> PathBuf {
    inbox.join(hash)
}

fn is_text(bytes: &[u8]) -> bool {
    !bytes.contains(&0) && std::str::from_utf8(bytes).is_ok()
}

/// Whether every file a request lists has a plain path, a bounded size and, when it has one, a SHA-256.
fn states_ok(states: &[FileState]) -> bool {
    states.iter().all(|state| {
        travels(&state.path) && state.size <= MAX_FILE && state.hash.as_deref().is_none_or(is_hash)
    })
}

/// Whether the counts and lengths a request declares are within bounds.
fn fits(begin: &Begin) -> bool {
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
fn named_ok(begin: &Begin) -> bool {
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
fn check(begin: &Begin) -> Result<(), &'static str> {
    if !fits(begin) {
        return Err("tooBig");
    }
    if named_ok(begin) { Ok(()) } else { Err("path") }
}

impl Engine {
    /// Answers one step of a phone's sync.
    #[must_use]
    pub fn serve_sync(&self, context: &SyncContext<'_>, call: Call) -> Reply {
        // The first sync of a phone that knows no id yet sends its files before the Mac can tell it: they wait in the Mac's inbox.
        let asks_itself = match call {
            Call::Put { .. } => context.space.is_none(),
            _ => matches!(call, Call::Sync { .. } | Call::Took { .. }),
        };
        let here = (!asks_itself).then(|| self.about_this_space(context.space));
        let _here = match here.transpose() {
            Ok(held) => held,
            Err(reason) => return Reply::refused(reason),
        };
        match call {
            Call::Sync { begin } => self.take_in(context, &begin),
            Call::Put {
                hash,
                offset,
                total,
                data,
            } => put(
                context.inbox,
                &hash,
                offset,
                total,
                &data,
                (MAX_INBOX, MAX_PARTS),
            ),
            Call::Read { path, offset, base } => match base {
                Some(hash) => read_kept(context.inbox, &path, &hash, offset),
                None => self.read_for_phone(&path, offset),
            },
            Call::Took { id, base } => self.tell_what_was_taken(context, &id, &base),
            Call::NoteDigests => self.serve_note_digests(),
            Call::Notes { part } => self.serve_notes(context, part),
            Call::Trash { folder } => self.trash_for_phone(&folder),
        }
    }

    fn read_for_phone(&self, path: &str, offset: u64) -> Reply {
        let (Some(relative), Ok(root)) = (relative(path), self.root()) else {
            return Reply::refused("path");
        };
        let Ok(space) = Directory::open(&root) else {
            return Reply::refused("noSpace");
        };
        let Ok(file) = space.open_regular(&relative) else {
            return Reply::refused("path");
        };
        piece_from(&file, path, offset)
    }

    /// Takes a phone's changes in: what the Mac lacks is asked for; when it has everything, it merges.
    fn take_in(&self, context: &SyncContext<'_>, begin: &Begin) -> Reply {
        if let Err(reason) = check(begin) {
            return Reply::refused(reason);
        }
        let (_here, id) = match self.met_in_this_space(context.space, begin) {
            Ok(met) => met,
            Err(reason) => return Reply::refused(reason),
        };
        let Ok(root) = self.root() else {
            return Reply::refused("noSpace");
        };
        let needed: BTreeSet<&str> = begin
            .changed
            .iter()
            .chain(begin.snapshots.iter().flat_map(|snapshot| &snapshot.files))
            .filter_map(|state| state.hash.as_deref())
            .collect();
        let missing: Vec<String> = needed
            .iter()
            .filter(|hash| !inbox_file(context.inbox, hash).is_file())
            .map(|hash| (*hash).to_owned())
            .collect();
        if !missing.is_empty() {
            return Reply::Missing { hashes: missing };
        }
        if let Err(reason) = within_room(context.inbox, begin, &needed) {
            return Reply::refused(reason);
        }
        match self.merge_in(context, &root, begin) {
            Ok(mut merged) => {
                merged.space = Some(id);
                let merged = Box::new(merged);
                for hash in needed {
                    fs::remove_file(inbox_file(context.inbox, hash))
                        .noted("sync", "inbox-not-emptied");
                }
                let _ = self.events.send(EngineEvent::VersionsChanged);
                Reply::Merged { merged }
            }
            Err(reason) => Reply::refused(reason),
        }
    }

    /// Joins what a phone brings, which the Mac has whole by now, with what the Mac holds.
    fn merge_in(
        &self,
        context: &SyncContext<'_>,
        root: &Path,
        begin: &Begin,
    ) -> Result<Merged, &'static str> {
        // What the author saved on the Mac and no version holds yet goes into one first, so that the Mac's own text is in its history
        // before anything merges with it.
        self.version(Moment::Now);
        let _one_at_a_time = lock(&self.recording);
        // A sync the phone gave up is not taken in after it asked what was taken of it.
        if mac::last_sync(context).is_some_and(|last| last.is_of(&begin.id)) {
            return Err("bad");
        }
        let space = Directory::open(root).map_err(|_| "noSpace")?;
        self.settle_files(&space);
        // Before anything is written: a text the history does not hold is one no later sync could join.
        store::recover_history(root);
        let came: Vec<_> = begin
            .changed
            .iter()
            .filter_map(|state| {
                let bytes = fs::read(inbox_file(context.inbox, state.hash.as_deref()?)).ok()?;
                Some((state.path.as_str(), bytes))
            })
            .collect();
        self.keep_before_arrival(root, came.iter().map(|(path, bytes)| (*path, &bytes[..])));
        let history = store::hold_history(root).ok_or("busy")?;
        mac::merge(self, (root, &space), context, begin, history)
    }

    /// Says what the Mac took of a sync that was cut. From here on that sync is over: one that arrives late is refused.
    fn tell_what_was_taken(&self, context: &SyncContext<'_>, id: &str, base: &str) -> Reply {
        let _stays_open = self.keep_space_open();
        let _one_at_a_time = lock(&self.recording);
        let last = mac::last_sync(context).filter(|last| last.is_of(id));
        // A phone whose first sync was cut never heard the id of the space: the Mac noted in which one it took it.
        let noted_in = last.as_ref().and_then(|last| last.space.as_deref());
        if let Err(reason) = self.is_this_space(context.space.or(noted_in), base) {
            return Reply::refused(reason);
        }
        let Some(space) = self
            .root()
            .ok()
            .and_then(|root| Directory::open(&root).ok())
        else {
            return Reply::refused("noSpace");
        };
        if id.is_empty() || id.len() > 64 || base.len() > 64 {
            return Reply::refused("bad");
        }
        self.settle_files(&space);
        match last {
            Some(last) => Reply::Took {
                recorded: last.recorded,
                agreed: last.agreed(|planned| {
                    self.notes_landed(planned)
                        .unwrap_or_else(|| store::landed(&space, planned))
                }),
            },
            None if mac::start_note(context, id, self.space_id()).is_some() => Reply::Took {
                recorded: false,
                agreed: Vec::new(),
            },
            None => Reply::refused("busy"),
        }
    }
}

/// A piece of a file the Mac opened.
fn piece_from(file: &fs::File, path: &str, offset: u64) -> Reply {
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
fn read_kept(inbox: &Path, path: &str, hash: &str, offset: u64) -> Reply {
    if !is_hash(hash) || !travels(path) {
        return Reply::refused("path");
    }
    fs::File::open(inbox_file(inbox, hash)).map_or_else(
        |_| Reply::refused("path"),
        |file| piece_from(&file, path, offset),
    )
}

/// What each half-received file declared it would be, by its place in the inbox: the room the Mac has promised it. One lock
/// serves every upload, so that uploads started together cannot each find the room free.
fn promised() -> &'static std::sync::Mutex<BTreeMap<PathBuf, u64>> {
    static PROMISED: std::sync::OnceLock<std::sync::Mutex<BTreeMap<PathBuf, u64>>> =
        std::sync::OnceLock::new();
    PROMISED.get_or_init(std::sync::Mutex::default)
}

type Room = BTreeMap<PathBuf, u64>;

/// Drops a half-received file and the room promised to it, and refuses the piece.
fn discard(part: &Path, room: &mut Room) -> Reply {
    let _ = fs::remove_file(part);
    room.remove(part);
    Reply::refused("bad")
}

/// Promises the room a new upload declares, when the inbox has it and the number of uploads allows one more.
fn promise(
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
fn append(part: &Path, bytes: &[u8]) -> std::io::Result<()> {
    fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(part)
        .and_then(|mut file| file.write_all(bytes))
}

/// Puts a file whole in the inbox, when it is what its hash says.
fn complete(part: &Path, whole: &Path, hash: &str, room: &mut Room) -> Result<(), Reply> {
    let whole_bytes = fs::read(part).unwrap_or_default();
    room.remove(part);
    if hash_of(&whole_bytes) != hash {
        let _ = fs::remove_file(part);
        return Err(Reply::refused("bad"));
    }
    fs::rename(part, whole).map_err(|_| Reply::refused("bad"))
}

fn stored(hash: &str, have: u64) -> Reply {
    Reply::Stored {
        hash: hash.to_owned(),
        have,
    }
}

/// The bytes of a piece, when the piece and what it says of its file are well made.
fn piece_of(hash: &str, offset: u64, total: u64, data: &str) -> Option<Vec<u8>> {
    let bytes = decode(data).filter(|bytes| bytes.len() <= 2 * CHUNK)?;
    (is_hash(hash) && total <= MAX_FILE && offset <= total).then_some(bytes)
}

/// Checks what an upload declared against what the Mac promised it, and promises the room of a new one.
fn open_upload(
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
fn take_piece(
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

/// Keeps a piece of a file the phone sent, until the whole of it is there and is what its hash says.
fn put(inbox: &Path, hash: &str, offset: u64, total: u64, data: &str, caps: (u64, usize)) -> Reply {
    let Some(bytes) = piece_of(hash, offset, total, data) else {
        return Reply::refused("bad");
    };
    if fs::create_dir_all(inbox).is_err() {
        return Reply::refused("bad");
    }
    let mut room = promised()
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    sweep(inbox);
    room.retain(|part, _| part.is_file());
    let whole = inbox_file(inbox, hash);
    if whole.is_file() {
        return stored(hash, total);
    }
    let part = inbox.join(format!("{hash}.part"));
    let have = fs::metadata(&part).map_or(0, |meta| meta.len());
    if let Err(reply) = open_upload(inbox, &part, total, caps, &mut room) {
        return reply;
    }
    if offset != have {
        // The phone starts again from what the Mac holds.
        return stored(hash, have);
    }
    take_piece((&part, &whole), hash, &bytes, (have, total), &mut room)
}

fn hash_of(bytes: &[u8]) -> String {
    hash(bytes)
}

/// Forgets what a phone sent long ago and never finished.
fn sweep(inbox: &Path) {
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
fn within_room(inbox: &Path, begin: &Begin, needed: &BTreeSet<&str>) -> Result<(), &'static str> {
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
struct Inbox<'a> {
    dir: &'a Path,
    cache: std::cell::RefCell<BTreeMap<String, store::Bytes>>,
}

impl<'a> Inbox<'a> {
    fn new(dir: &'a Path) -> Self {
        Self {
            dir,
            cache: std::cell::RefCell::default(),
        }
    }

    fn get(&self, hash: &str) -> Result<store::Bytes, &'static str> {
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
    fn of_state(&self, state: &FileState) -> Result<(String, Option<store::Bytes>), &'static str> {
        let bytes = state
            .hash
            .as_deref()
            .map(|hash| self.get(hash))
            .transpose()?;
        Ok((state.path.clone(), bytes))
    }
}

fn taken_of(snapshot: &Snapshot, inbox: &Inbox<'_>) -> Result<store::Taken, &'static str> {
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

fn current(space: &Directory, path: &str) -> Option<Vec<u8>> {
    space.read(&relative(path)?).ok()
}

// ---------------------------------------------------------------------------------------------------------------------
// The phone
// ---------------------------------------------------------------------------------------------------------------------

/// How far a sync has got, for a quiet line on a screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum SyncStage {
    /// Reading what changed here.
    Looking,
    /// Sending what the Mac lacks.
    Sending,
    /// The Mac is merging.
    Merging,
    /// Receiving what the Mac sent back.
    Receiving,
}

/// A step of a sync: `done` of `total` files in the stage.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct SyncProgress {
    /// The stage.
    pub stage: SyncStage,
    /// How many are done.
    pub done: u32,
    /// How many there are.
    pub total: u32,
}

/// What a sync did on the phone.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SyncReport {
    /// How many of the phone's changes the Mac took in.
    pub taken: u32,
    /// How many files the phone wrote from the Mac's, or took to the place they have there.
    pub received: u32,
    /// How many files the phone removed because the Mac had.
    pub removed: u32,
    /// How many texts wait for the author's choice.
    pub conflicts: u32,
    /// How many files or folders did not travel, or wait for another sync.
    pub left: u32,
    /// Whether the phone came with no base: the first copy.
    pub first_copy: bool,
    /// The Mac's commit the phone is based on now.
    pub commit: String,
    /// How many of what she decided on the phone the Mac wrote in its record: the conversations of trees she created and the other
    /// records the phone keeps for it.
    pub recorded: u32,
    /// How many parts had their notes taken in, both ways.
    pub notes: u32,
}

/// Why a sync did not finish. What was done stays done, and the next sync goes on from there.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum SyncError {
    /// The channel failed.
    #[error("{0}")]
    Link(ClientError),
    /// The Mac does not do it: `otherSpace`, `otherCopy`, `noSpace`, `noVersions`, `tooBig`, `path`, `busy` or `bad`.
    #[error("the Mac refused: {0}")]
    Refused(String),
    /// A file changed on the phone while it was being sent, or on the Mac while it was being received.
    #[error("a file changed in the middle of the sync")]
    Changed,
    /// The phone could not read or write.
    #[error("{0}")]
    Failed(String),
}

impl From<ClientError> for SyncError {
    fn from(error: ClientError) -> Self {
        SyncError::Link(error)
    }
}

/// Says a stage has begun.
fn stage(progress: &(dyn Fn(SyncProgress) + Sync), stage: SyncStage) {
    progress(SyncProgress {
        stage,
        done: 0,
        total: 0,
    });
}

fn failed(error: impl std::fmt::Display) -> SyncError {
    SyncError::Failed(error.to_string())
}

/// What the phone holds that the Mac does not, and what waits for the author.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SyncState {
    /// Files that differ from what the Mac last sent.
    pub files: u32,
    /// Versions the Mac has not recorded.
    pub snapshots: u32,
    /// Whether the phone has met the Mac, and no sync with it was left half done.
    pub based: bool,
    /// The texts both sides changed, for the author to choose.
    pub conflicts: Vec<ConflictView>,
    /// What does not travel, or waits for another sync, each with its reason.
    pub left: Vec<LeftView>,
}

/// A file, or a folder with all it holds, that did not travel, and why.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LeftView {
    /// Its path in the space; empty for the whole space.
    pub path: String,
    /// Why, a word: `big`, `linked`, `unreadable`, `name`, `sameName`, `many`, `typing`, `open`, `twice`, `again` or `failed`.
    pub reason: String,
    /// Whether it is so on the Mac, and not on the phone.
    pub on_the_mac: bool,
}

/// A text both sides changed, as the sheet shows it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ConflictView {
    /// The file's path in the space.
    pub path: String,
    /// Whether it is no text: only one side can be kept whole.
    pub binary: bool,
    /// The passages that differ.
    pub hunks: Vec<Hunk>,
    /// Whether the phone holds the Mac's text to put in place of its own.
    pub has_mac: bool,
    /// What tells these passages from any others: her choice carries it, and settles nothing else.
    pub stamp: String,
    /// For a note of the part both sides changed, her version and the Mac's.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<super::NoteConflict>,
}

/// What the author chose in a text both sides changed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SyncChoice {
    /// «Quedarme con la mía»: the phone's text stays and goes to the Mac.
    Mine,
    /// «Quedarme con la del Mac»: the Mac's text replaces the phone's.
    Mac,
}

/// The text waiting for a choice at `path`, and the others that wait.
fn take_held(root: &Path, path: &str) -> Result<(store::Held, Vec<store::Held>), EngineError> {
    let mut held = store::held(root);
    let at = held
        .iter()
        .position(|item| item.path == path)
        .ok_or_else(|| EngineError::NotFound(path.to_owned()))?;
    let item = held.remove(at);
    Ok((item, held))
}

impl Engine {
    pub(super) fn phone_root(&self) -> Result<PathBuf, EngineError> {
        if !self.phone {
            return Err(EngineError::Invalid("not a phone".to_owned()));
        }
        self.root()
    }

    /// What differs from the Mac's last state, and what waits for a choice.
    ///
    /// # Errors
    /// When the app was not launched on a space.
    pub fn sync_state(&self) -> Result<SyncState, EngineError> {
        let root = self.phone_root()?;
        let space = Directory::open(&root).map_err(|e| EngineError::Io(e.to_string()))?;
        let (base, listing) =
            phone::holds(&space, &root).map_err(|e| EngineError::Io(e.to_string()))?;
        let texts = store::held(&root)
            .into_iter()
            .filter_map(|held| Waiting::read(&root, &space, held))
            .filter(|waiting| !waiting.is_settled())
            .map(|waiting| waiting.view());
        let notes = self.note_conflicts(&root).into_iter();
        Ok(SyncState {
            files: count(changed_files(&space, &base, &listing).len()),
            snapshots: count(store::unsent(&root).len()),
            based: (!base.commit.is_empty() || !base.files.is_empty())
                && phone::offer(&root).is_none(),
            conflicts: texts
                .chain(notes.map(|(path, note)| ConflictView {
                    path,
                    binary: false,
                    hunks: Vec::new(),
                    has_mac: true,
                    stamp: note.stamp(),
                    note: Some(note),
                }))
                .collect(),
            left: left_views(&space, listing, phone::left(&root)),
        })
    }

    /// Settles a text both sides changed, in the passages both changed: hers stay, or the Mac's take their place. Everything else both
    /// wrote stays, whichever she chooses. Either way the phone now counts the Mac's text as the one it is based on, so that the choice
    /// travels at the next sync. `stamp` is the one of what she was shown (`ConflictView`): when either text changed since, nothing is
    /// settled and she is shown what there is now.
    ///
    /// # Errors
    /// When the app was not launched on a space, the text is not waiting or is not what she was shown, or it cannot be written.
    pub fn resolve_sync_conflict(
        &self,
        path: &str,
        choice: SyncChoice,
        stamp: &str,
    ) -> Result<(), EngineError> {
        let root = self.phone_root()?;
        let space = Directory::open(&root).map_err(|e| EngineError::Io(e.to_string()))?;
        let (item, held) = take_held(&root, path)?;
        let mac_hash = item.mac_hash.clone();
        let (chosen, over) = Waiting::read(&root, &space, item)
            .and_then(|waiting| waiting.chosen(choice, stamp))
            .ok_or(EngineError::ExternalEditConflict)?;
        if hash(&chosen) != over {
            self.put_her_choice(&space, path, &over, &chosen)
                .map_err(|_| EngineError::ExternalEditConflict)?;
        }
        let mut base = store::phone_base(&root);
        let known = Places(&base.places).of_phone(path);
        match mac_hash {
            Some(mac) => base.files.insert(known, mac),
            None => base.files.remove(&known),
        };
        store::set_phone_base(&root, &base).map_err(|e| EngineError::SaveFailed(e.to_string()))?;
        store::set_held(&root, &held).map_err(|e| EngineError::Io(e.to_string()))
    }

    /// One round of `sync_with_mac`: sends what `rounds` lets go of what changed here, writes what the Mac sends back, and leaves what
    /// both changed for the author. The channel may drop at any point; what was written stays and the next sync goes on.
    async fn sync_round(
        &self,
        identity: &Identity,
        target: &MacTarget,
        device: &str,
        progress: &(dyn Fn(SyncProgress) + Sync),
        rounds: &mut rounds::Rounds,
    ) -> Result<SyncReport, SyncError> {
        let root = self.phone_root().map_err(failed)?;
        let space = Directory::open(&root).map_err(failed)?;
        self.settle_files(&space);
        stage(progress, SyncStage::Looking);
        // What the Mac took of a sync that was cut counts before the phone says what it brings.
        let heard = self.after_a_cut(&root, (identity, target)).await?;
        let outgoing = rounds.next(&root, self.outgoing(&root, &space, device)?);
        let mut session = self.session_after(heard, (identity, target)).await?;
        let offer = phone::make_offer(&root, &outgoing)?;
        let merged = negotiate(&mut session, (&root, &space), &outgoing, progress).await?;
        let mut landing = Landing::start(self, (&root, &space), (&outgoing, offer), &merged)?;
        let mut session = session.about(self.linked_space());
        let left = phone::apply(&mut landing, &mut session, &merged, progress).await?;
        let (notes, recorded) = self
            .after_merge(&root, &mut session, &outgoing.begin.id)
            .await;
        Ok(SyncReport {
            taken: merged.taken,
            received: landing.received,
            removed: landing.removed,
            conflicts: count(merged.conflicts.len()),
            left: count(left_views(&space, outgoing.listing, left).len()),
            first_copy: outgoing.first_copy,
            commit: merged.commit,
            recorded,
            notes,
        })
    }

    /// Goes on in the conversation that is open, or opens one.
    async fn session_after(
        &self,
        open: Option<Session>,
        (identity, target): (&Identity, &MacTarget),
    ) -> Result<Session, ClientError> {
        match open {
            Some(session) => Ok(session),
            None => self.session(identity, target).await,
        }
    }

    /// Opens a conversation with the Mac about the space this phone holds.
    pub(super) async fn session(
        &self,
        identity: &Identity,
        target: &MacTarget,
    ) -> Result<Session, ClientError> {
        Ok(Session::open(identity, target)
            .await?
            .about(self.linked_space()))
    }

    /// What this phone says to the Mac: what changed here since the Mac's last state, and the versions the Mac lacks.
    fn outgoing(
        &self,
        root: &Path,
        space: &Directory,
        device: &str,
    ) -> Result<Outgoing, SyncError> {
        let (base, listing) = phone::holds(space, root).map_err(failed)?;
        let first_copy = base.commit.is_empty() && base.files.is_empty();
        let unsent = store::unsent(root);
        let begin = Begin {
            changed: changed_files(space, &base, &listing),
            later: Vec::new(),
            base_commit: base.commit,
            base: base.files,
            places: base.places,
            snapshots: snapshots_of(&unsent),
            device: device.to_owned(),
            id: crate::random::token().map_err(failed)?,
        };
        Ok(Outgoing {
            begin,
            listing,
            apart: BTreeSet::new(),
            unsent,
            first_copy,
        })
    }
}

fn count(many: usize) -> u32 {
    u32::try_from(many).unwrap_or(u32::MAX)
}

/// What does not travel: what the phone leaves out as it is now, and what the last sync left on either side.
fn left_views(space: &Directory, listing: Listing, last: Left) -> Vec<LeftView> {
    let mut views: Vec<LeftView> = Vec::new();
    let twice = last
        .twice
        .iter()
        .filter(|(path, was)| store::holds(space, path) == **was)
        .map(|(path, _)| LeftOut::new(path, LeftOut::TWICE));
    let here = listing.left.into_iter().chain(last.here).chain(twice);
    let told = here
        .map(|out| (out, false))
        .chain(last.on_the_mac.into_iter().map(|out| (out, true)));
    for (LeftOut { path, reason }, on_the_mac) in told {
        if !views.iter().any(|view| view.path == path) {
            views.push(LeftView {
                path,
                reason,
                on_the_mac,
            });
        }
    }
    views
}

/// What a sync of the phone sends, and what it needs to remember of it.
struct Outgoing {
    begin: Begin,
    /// The phone's files as they were when the list was made.
    listing: Listing,
    /// The files that differ from the base and are in no part of this round.
    apart: BTreeSet<String>,
    unsent: Vec<store::Unsent>,
    first_copy: bool,
}

/// The phone's snapshots as the Mac is told them. A file that never travels (a work's own `.vivarium/`, such as the decision log a new
/// tree starts) stays on the phone and out of what the Mac records, as it stays out of the files a sync sends.
fn snapshots_of(unsent: &[store::Unsent]) -> Vec<Snapshot> {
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
async fn negotiate(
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
async fn send_missing(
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
fn bytes_for(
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

async fn upload(session: &mut Session, hash: &str, bytes: &[u8]) -> Result<(), SyncError> {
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
async fn fetch(session: &mut Session, path: &str, wanted: &str) -> Result<Vec<u8>, SyncError> {
    fetch_piece_by_piece(session, path, None, wanted).await
}

/// The text both sides started from, which the Mac kept beside a conflict.
async fn fetch_base(session: &mut Session, path: &str, wanted: &str) -> Result<Vec<u8>, SyncError> {
    fetch_piece_by_piece(session, path, Some(wanted.to_owned()), wanted).await
}

/// The bytes of a file from `at` on, as many as fit in an answer, and how many the whole has.
async fn fetch_piece(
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

async fn fetch_piece_by_piece(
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

#[cfg(test)]
mod caps {
    use super::*;

    fn piece(hash: &str, total: u64, inbox: &Path, caps: (u64, usize)) -> Reply {
        put(inbox, hash, 0, total, &encode(b"x"), caps)
    }

    fn named(n: u32) -> String {
        hash(&n.to_be_bytes())
    }

    #[test]
    fn uploads_started_together_cannot_promise_more_than_the_inbox_holds()
    -> Result<(), Box<dyn std::error::Error>> {
        let folder = tempfile::tempdir()?;
        let inbox = folder.path().to_path_buf();
        let accepted: usize = std::thread::scope(|scope| {
            let started: Vec<_> = (0..16)
                .map(|n| {
                    let inbox = inbox.clone();
                    scope.spawn(move || piece(&named(n), 40, &inbox, (100, 64)))
                })
                .collect();
            started
                .into_iter()
                .filter_map(|handle| handle.join().ok())
                .filter(|reply| matches!(reply, Reply::Stored { .. }))
                .count()
        });
        assert_eq!(accepted, 2, "100 bytes of room, 40 promised to each");
        Ok(())
    }

    #[test]
    fn an_append_past_the_declared_total_is_refused() -> Result<(), Box<dyn std::error::Error>> {
        let folder = tempfile::tempdir()?;
        let id = named(1);
        let reply = put(folder.path(), &id, 0, 3, &encode(b"abcd"), (100, 4));
        assert_eq!(reply, Reply::refused("bad"));
        let second = put(folder.path(), &id, 0, 3, &encode(b"ab"), (100, 4));
        assert!(
            matches!(second, Reply::Stored { have: 2, .. }),
            "{second:?}"
        );
        // Declaring another size for the same file is refused too.
        assert_eq!(
            put(folder.path(), &id, 2, 9, &encode(b"c"), (100, 4)),
            Reply::refused("bad")
        );
        let again = put(folder.path(), &id, 0, 3, &encode(b"ab"), (100, 4));
        assert!(matches!(again, Reply::Stored { have: 2, .. }), "{again:?}");
        assert_eq!(
            put(folder.path(), &id, 2, 3, &encode(b"cd"), (100, 4)),
            Reply::refused("bad")
        );
        Ok(())
    }

    #[test]
    fn the_number_of_half_received_files_is_capped() -> Result<(), Box<dyn std::error::Error>> {
        let folder = tempfile::tempdir()?;
        let replies: Vec<Reply> = (0..6)
            .map(|n| piece(&named(n), 10, folder.path(), (1_000, 3)))
            .collect();
        let accepted = replies
            .iter()
            .filter(|reply| matches!(reply, Reply::Stored { .. }))
            .count();
        assert_eq!(accepted, 3);
        assert_eq!(replies[5], Reply::refused("tooBig"));
        Ok(())
    }

    fn begin_naming(hash: &str, size: u64, times: usize) -> Begin {
        Begin {
            base_commit: String::new(),
            base: BTreeMap::new(),
            snapshots: Vec::new(),
            changed: (0..times)
                .map(|n| FileState {
                    path: format!("work/copy-{n}.md"),
                    hash: Some(hash.to_owned()),
                    size,
                })
                .collect(),
            later: Vec::new(),
            places: Vec::new(),
            device: "iPhone".to_owned(),
            id: "one".to_owned(),
        }
    }

    #[test]
    fn one_file_named_many_times_counts_once_for_memory_and_all_for_the_cap()
    -> Result<(), Box<dyn std::error::Error>> {
        let folder = tempfile::tempdir()?;
        let bytes = vec![7_u8; 1024 * 1024];
        let id = hash(&bytes);
        fs::write(inbox_file(folder.path(), &id), &bytes)?;
        let needed: BTreeSet<&str> = [id.as_str()].into_iter().collect();
        let size = bytes.len() as u64;
        assert_eq!(
            within_room(folder.path(), &begin_naming(&id, size, 100), &needed),
            Ok(())
        );
        assert_eq!(
            within_room(folder.path(), &begin_naming(&id, size, 600), &needed),
            Err("tooBig")
        );
        // A declared size that is not the size of what arrived is refused.
        assert_eq!(
            within_room(folder.path(), &begin_naming(&id, size + 1, 1), &needed),
            Err("bad")
        );
        Ok(())
    }
}
