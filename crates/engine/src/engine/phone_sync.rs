//! Keeping the author space of a phone and its Mac the same: the Mac's half (`serve_sync`, which takes a phone's changes in and
//! merges them) and the phone's half (`sync_with_mac`, which sends its own and writes what the Mac sends back), and the
//! author's choice in a text both changed.
//!
//! Everything either side is told is checked before it is used: a path must be made of plain names (`sync::travels`) and is only
//! ever joined to the space through a `store::Directory`, which opens each component without following links; a hash must be a
//! SHA-256; sizes and counts are bounded. Every write goes through the store, a file at a time, over the bytes it was based on.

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
use crate::store::{self, Directory, Merge, WriteError, hash};
use crate::sync::{
    Begin, CHUNK, Call, Conflict, FileState, Found, Hunk, MAX_FILE, MAX_FILES, MAX_HUNK_TEXT,
    MAX_HUNKS, MAX_INBOX, MAX_MATERIALIZED, MAX_PARTS, MAX_REFERENCED, MAX_SNAPSHOT_FILES,
    MAX_SNAPSHOTS, Merged, Reply, Snapshot, SyncContext, SyncHost, decode, encode, is_hash,
    relative, scan, travels,
};

mod rounds;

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

fn cut(text: &str) -> String {
    text.chars().take(MAX_HUNK_TEXT).collect()
}

/// Where a line of a diff3 merge falls: outside a conflict, or in one of its three parts.
#[derive(Default, PartialEq)]
enum Side {
    #[default]
    Outside,
    Mac,
    Base,
    Phone,
}

/// Reads the lines of a diff3 merge one at a time and keeps the conflicts it finds.
#[derive(Default)]
struct HunkReader {
    side: Side,
    hunks: Vec<Hunk>,
    mac: String,
    base: String,
    phone: String,
}

impl HunkReader {
    fn feed(&mut self, line: &str) {
        match self.side {
            Side::Outside => self.open(line),
            Side::Mac => self.in_mac(line),
            Side::Base => self.in_base(line),
            Side::Phone => self.in_phone(line),
        }
    }

    fn open(&mut self, line: &str) {
        if line.starts_with("<<<<<<< mac") {
            (self.mac, self.base, self.phone) = (String::new(), String::new(), String::new());
            self.side = Side::Mac;
        }
    }

    fn in_mac(&mut self, line: &str) {
        if line.starts_with("||||||| base") {
            self.side = Side::Base;
        } else if line.starts_with("=======") {
            self.side = Side::Phone;
        } else {
            self.mac.push_str(line);
        }
    }

    fn in_base(&mut self, line: &str) {
        if line.starts_with("=======") {
            self.side = Side::Phone;
        } else {
            self.base.push_str(line);
        }
    }

    fn in_phone(&mut self, line: &str) {
        if !line.starts_with(">>>>>>> phone") {
            self.phone.push_str(line);
            return;
        }
        if self.hunks.len() < MAX_HUNKS {
            self.hunks.push(Hunk {
                base: cut(&self.base),
                mac: cut(&self.mac),
                phone: cut(&self.phone),
            });
        }
        self.side = Side::Outside;
    }
}

/// The passages of a diff3 merge that were left for the author.
fn hunks_of(merged: &[u8]) -> Vec<Hunk> {
    let text = String::from_utf8_lossy(merged);
    let mut reader = HunkReader::default();
    for line in text.split_inclusive('\n') {
        reader.feed(line);
    }
    reader.hunks
}

/// The conflict of a text both sides changed: what each says where they differ.
fn conflict_of(
    root: &Path,
    path: &str,
    mac: Option<&[u8]>,
    phone: &[u8],
    base: Option<&[u8]>,
) -> Conflict {
    let text = is_text(phone) && mac.is_none_or(is_text) && base.is_none_or(is_text);
    let hunks = match mac {
        Some(mac) if text => match store::merge_texts(root, mac, base.unwrap_or_default(), phone) {
            Some(Merge::Conflicted(out)) => hunks_of(&out),
            _ => Vec::new(),
        },
        _ => Vec::new(),
    };
    Conflict {
        path: path.to_owned(),
        mac_hash: mac.map(hash),
        binary: !text,
        hunks,
    }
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
        && begin.changed.len() <= MAX_FILES
        && begin.base.len() <= MAX_FILES
        && begin.device.chars().count() <= 80
        && !begin.device.contains('\0')
        && (begin.base_commit.is_empty() || begin.base_commit.len() <= 64)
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
        let first = matches!(call, Call::Put { .. }) && context.space.is_none();
        let _here = if first || matches!(call, Call::Sync { .. }) {
            None
        } else {
            match self.about_this_space(context.space) {
                Ok(held) => Some(held),
                Err(reason) => return Reply::refused(reason),
            }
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
            Call::Read { path, offset } => self.read_for_phone(&path, offset),
            Call::NoteDigests => self.serve_note_digests(),
            Call::Notes { part } => self.serve_notes(part),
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
        // What the author saved on the Mac and no version holds yet goes into one first, so that the Mac's own text is in its history
        // before anything merges with it.
        self.version(Moment::Now);
        let _one_at_a_time = lock(&self.recording);
        let Ok(space) = Directory::open(&root) else {
            return Reply::refused("noSpace");
        };
        match merge(self, &root, &space, context, begin) {
            Ok(mut merged) => {
                merged.space = Some(id);
                for hash in needed {
                    let _ = fs::remove_file(inbox_file(context.inbox, hash));
                }
                let _ = self.events.send(EngineEvent::VersionsChanged);
                Reply::Merged { merged }
            }
            Err(reason) => Reply::refused(reason),
        }
    }

    /// Writes a file of the space for the sync, over the bytes it holds now (`base`), or creates it when nothing is there.
    /// Whether the part open in the editor is `path` and the author typed in it lately: the Mac may hold text of hers that is not
    /// in the file, and a sync must not write over it.
    fn in_use(&self, path: &Path) -> bool {
        let state = lock(&self.state);
        state.store.typed_within(TYPING)
            && state.open.as_ref().is_some_and(|open| open.path == path)
    }

    fn write_synced(
        &self,
        space: &Directory,
        path: &str,
        bytes: &[u8],
        base: Option<&str>,
    ) -> Result<(), WriteError> {
        let relative = relative(path).ok_or(WriteError::Changed)?;
        space.parent_of(&relative, true)?;
        lock(&self.state)
            .store
            .write_proposal(space, &relative, bytes, base)
    }

    fn remove_synced(&self, space: &Directory, path: &str, base: &str) -> Result<(), WriteError> {
        let relative = relative(path).ok_or(WriteError::Changed)?;
        lock(&self.state)
            .store
            .remove(&space.path().join(relative), base)
    }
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

/// The Mac's side of a sync while it goes: what the Mac holds, what it wrote and what was left for the author.
struct Merging<'a> {
    engine: &'a Engine,
    root: &'a Path,
    space: &'a Directory,
    begin: &'a Begin,
    inbox: Inbox<'a>,
    mac: BTreeMap<String, Found>,
    written: Vec<(String, Option<store::Bytes>)>,
    conflicts: Vec<Conflict>,
    taken: u32,
}

impl Merging<'_> {
    /// The text a path had at the commit the phone is based on, when it is the one the phone says it started from.
    fn base_text(&self, path: &str, base: Option<&String>) -> Option<Vec<u8>> {
        store::text_at(self.root, &self.begin.base_commit, path)
            .filter(|text| base.is_some_and(|base| &hash(text) == base))
    }

    fn took(&mut self, path: &str, bytes: store::Bytes) {
        self.taken += 1;
        self.written.push((path.to_owned(), Some(bytes)));
    }

    /// Takes in what the phone says of one file.
    fn take(&mut self, state: &FileState) -> Result<(), &'static str> {
        let begin = self.begin;
        let path = state.path.as_str();
        let base = begin.base.get(path);
        let ours = self.mac.get(path).map(|found| found.hash.clone());
        match state.hash.as_ref() {
            None => {
                self.take_removal(path, ours.as_deref(), base);
                Ok(())
            }
            Some(theirs) if Some(theirs) == ours.as_ref() => Ok(()),
            Some(theirs) => self.take_theirs(path, theirs, ours.as_deref(), base),
        }
    }

    /// The phone has a file the Mac does not have, or holds another text of it.
    fn take_theirs(
        &mut self,
        path: &str,
        theirs: &str,
        ours: Option<&str>,
        base: Option<&String>,
    ) -> Result<(), &'static str> {
        let bytes = self.inbox.get(theirs)?;
        if ours.is_some() && self.engine.in_use(&self.space.path().join(path)) {
            self.hold_typed(path, base, &bytes);
            return Ok(());
        }
        match ours {
            None => self.take_new(path, &bytes),
            Some(ours) if Some(ours) == base.map(String::as_str) => {
                self.take_unchanged(path, ours, &bytes);
            }
            Some(ours) => self.take_both(path, ours, base, &bytes)?,
        }
        Ok(())
    }

    /// The phone removed it: the Mac does too, only when nobody changed it since.
    fn take_removal(&mut self, path: &str, ours: Option<&str>, base: Option<&String>) {
        if let Some(ours) = ours
            && Some(ours) == base.map(String::as_str)
            && !self.engine.in_use(&self.space.path().join(path))
            && self.engine.remove_synced(self.space, path, ours).is_ok()
        {
            self.mac.remove(path);
            self.written.push((path.to_owned(), None));
            self.taken += 1;
        }
    }

    /// Text she typed and is not saved is the Mac's own: the phone's version waits for her choice.
    fn hold_typed(&mut self, path: &str, base: Option<&String>, bytes: &[u8]) {
        let mac_bytes = current(self.space, path);
        let first = self.base_text(path, base);
        self.conflicts.push(conflict_of(
            self.root,
            path,
            mac_bytes.as_deref(),
            bytes,
            first.as_deref(),
        ));
    }

    /// A file the Mac does not have.
    fn take_new(&mut self, path: &str, bytes: &store::Bytes) {
        if self
            .engine
            .write_synced(self.space, path, bytes, None)
            .is_ok()
        {
            self.took(path, bytes.clone());
        } else {
            self.conflicts
                .push(conflict_of(self.root, path, None, bytes, None));
        }
    }

    /// A file only the phone changed.
    fn take_unchanged(&mut self, path: &str, ours: &str, bytes: &store::Bytes) {
        if self
            .engine
            .write_synced(self.space, path, bytes, Some(ours))
            .is_ok()
        {
            self.took(path, bytes.clone());
        } else {
            self.conflicts.push(conflict_of(
                self.root,
                path,
                current(self.space, path).as_deref(),
                bytes,
                None,
            ));
        }
    }

    /// A file both sides changed: merged when the texts fit together, left for the author when they do not.
    fn take_both(
        &mut self,
        path: &str,
        ours: &str,
        base: Option<&String>,
        bytes: &[u8],
    ) -> Result<(), &'static str> {
        let mac_bytes = current(self.space, path).ok_or("path")?;
        let first = self.base_text(path, base);
        let merged = match &first {
            Some(text) if is_text(&mac_bytes) && is_text(bytes) && is_text(text) => {
                store::merge_texts(self.root, &mac_bytes, text, bytes)
            }
            _ => None,
        };
        match merged {
            Some(Merge::Clean(text))
                if self
                    .engine
                    .write_synced(self.space, path, &text, Some(ours))
                    .is_ok() =>
            {
                self.took(path, std::sync::Arc::new(text));
            }
            _ => self.conflicts.push(conflict_of(
                self.root,
                path,
                Some(&mac_bytes),
                bytes,
                first.as_deref(),
            )),
        }
        Ok(())
    }

    /// The Mac's own texts the phone is about to receive go into the Mac's history too, whether Vivarium or another program wrote
    /// them: the commit the phone is based on must hold what it holds, or a later merge could not find what both started from.
    fn keep_mac_texts(&mut self) {
        let begin = self.begin;
        let phone_has = |path: &str| {
            begin
                .changed
                .iter()
                .find(|state| state.path == path)
                .map_or_else(|| begin.base.get(path).cloned(), |state| state.hash.clone())
        };
        let mut kept = 0_u64;
        for (path, found) in &self.mac {
            if phone_has(path).as_ref() == Some(&found.hash)
                || self.written.iter().any(|(done, _)| done == path)
                || self.conflicts.iter().any(|c| &c.path == path)
                || found.size > 1024 * 1024
                || kept + found.size > MAX_MATERIALIZED
            {
                continue;
            }
            if let Some(bytes) = current(self.space, path) {
                kept += found.size;
                self.written
                    .push((path.clone(), Some(std::sync::Arc::new(bytes))));
            }
        }
    }

    /// The phone's files as they are now, the texts left for the author excepted.
    fn phone_files(&self) -> Result<Vec<(String, Option<store::Bytes>)>, &'static str> {
        let conflicted: BTreeSet<&str> = self.conflicts.iter().map(|c| c.path.as_str()).collect();
        self.begin
            .changed
            .iter()
            .filter(|state| !conflicted.contains(state.path.as_str()))
            .map(|state| self.inbox.of_state(state))
            .collect()
    }

    /// Records what the sync took in, in the Mac's history, and tells the phone what the Mac holds now.
    fn record(self) -> Result<Merged, &'static str> {
        let begin = self.begin;
        let intake = store::Intake {
            base_commit: &begin.base_commit,
            snapshots: begin
                .snapshots
                .iter()
                .map(|snapshot| taken_of(snapshot, &self.inbox))
                .collect::<Result<_, _>>()?,
            phone_files: self.phone_files()?,
            merged: self.written,
            device: &begin.device,
        };
        let commit = match store::record_intake(self.root, &intake) {
            Some(commit) => commit,
            None => store::head_commit(self.root).unwrap_or_default(),
        };
        Ok(Merged {
            commit,
            files: self
                .mac
                .into_iter()
                .map(|(path, Found { hash, size })| FileState {
                    path,
                    hash: Some(hash),
                    size,
                })
                .collect(),
            conflicts: self.conflicts,
            taken: self.taken,
            space: None,
        })
    }
}

/// The Mac's side of a sync, once it holds every file the phone named.
fn merge(
    engine: &Engine,
    root: &Path,
    space: &Directory,
    context: &SyncContext<'_>,
    begin: &Begin,
) -> Result<Merged, &'static str> {
    sweep(context.inbox);
    let mut run = Merging {
        engine,
        root,
        space,
        begin,
        inbox: Inbox::new(context.inbox),
        mac: scan(space).map_err(|_| "noSpace")?,
        written: Vec::new(),
        conflicts: Vec::new(),
        taken: 0,
    };
    for state in &begin.changed {
        run.take(state)?;
    }
    for state in &begin.changed {
        refresh(space, &mut run.mac, &state.path);
    }
    run.keep_mac_texts();
    run.record()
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

/// Reads again what the Mac holds of one file.
fn refresh(space: &Directory, mac: &mut BTreeMap<String, Found>, path: &str) {
    match current(space, path) {
        Some(bytes) => {
            mac.insert(
                path.to_owned(),
                Found {
                    hash: hash(&bytes),
                    size: bytes.len() as u64,
                },
            );
        }
        None => {
            mac.remove(path);
        }
    }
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
    /// How many files the phone wrote from the Mac's.
    pub received: u32,
    /// How many files the phone removed because the Mac had.
    pub removed: u32,
    /// How many texts wait for the author's choice.
    pub conflicts: u32,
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
    /// Whether the phone has ever met the Mac.
    pub based: bool,
    /// The texts both sides changed, for the author to choose.
    pub conflicts: Vec<ConflictView>,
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

/// What the phone holds, by hash.
fn hashes_of(space: &Directory) -> Result<BTreeMap<String, Found>, SyncError> {
    scan(space).map_err(failed)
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
        let (commit, base) = self.phone_base()?;
        let now = scan(&space).map_err(|e| EngineError::Io(e.to_string()))?;
        let changed = now
            .iter()
            .filter(|(path, found)| base.get(*path) != Some(&found.hash))
            .count()
            + base.keys().filter(|path| !now.contains_key(*path)).count();
        let held = store::held(&root);
        Ok(SyncState {
            files: u32::try_from(changed).unwrap_or(u32::MAX),
            snapshots: u32::try_from(store::unsent(&root).len()).unwrap_or(u32::MAX),
            based: !commit.is_empty() || !base.is_empty(),
            conflicts: held
                .into_iter()
                .map(|held| ConflictView {
                    has_mac: held
                        .mac_hash
                        .as_deref()
                        .is_some_and(|hash| store::mac_text(&root, hash).is_some()),
                    path: held.path,
                    binary: held.binary,
                    hunks: held.hunks,
                    note: None,
                })
                .chain(
                    self.note_conflicts(&root)
                        .into_iter()
                        .map(|(path, note)| ConflictView {
                            path,
                            binary: false,
                            hunks: Vec::new(),
                            has_mac: true,
                            note: Some(note),
                        }),
                )
                .collect(),
        })
    }

    /// Puts the Mac's text in place of the phone's own, by a save like any other.
    fn take_mac_text(
        &self,
        space: &Directory,
        relative: &Path,
        mac: &[u8],
    ) -> Result<(), EngineError> {
        let mine = space.read(relative).ok();
        let mut state = lock(&self.state);
        match mine {
            Some(mine) => state
                .store
                .write_in(space, relative, mac, &hash(&mine))
                .map_err(|_| EngineError::ExternalEditConflict),
            None => {
                space
                    .parent_of(relative, true)
                    .map_err(|e| EngineError::Io(e.to_string()))?;
                state
                    .store
                    .create_inside(space, relative, mac, true)
                    .map_err(|e| EngineError::Io(e.to_string()))
            }
        }
    }

    /// The phone now counts the Mac's text as the one it is based on, or no text at all when the Mac had none.
    fn settle_base(&self, path: &str, mac_hash: Option<String>) -> Result<(), EngineError> {
        let (commit, mut base) = self.phone_base()?;
        match mac_hash {
            Some(mac) => {
                base.insert(path.to_owned(), mac);
            }
            None => {
                base.remove(path);
            }
        }
        self.set_phone_base(&commit, base)
    }

    /// Settles a text both sides changed: the phone's own stays, or the Mac's replaces it by a save like any other. Either way the
    /// phone now counts the Mac's text as the one it is based on, so that the choice travels at the next sync.
    ///
    /// # Errors
    /// When the app was not launched on a space, the text is not waiting, or it cannot be written.
    pub fn resolve_sync_conflict(&self, path: &str, choice: SyncChoice) -> Result<(), EngineError> {
        let root = self.phone_root()?;
        let space = Directory::open(&root).map_err(|e| EngineError::Io(e.to_string()))?;
        let (item, held) = take_held(&root, path)?;
        let relative = relative(path).ok_or_else(|| EngineError::Invalid(path.to_owned()))?;
        if choice == SyncChoice::Mac
            && let Some(mac) = item
                .mac_hash
                .as_deref()
                .and_then(|hash| store::mac_text(&root, hash))
        {
            self.take_mac_text(&space, &relative, &mac)?;
        }
        self.settle_base(path, item.mac_hash)?;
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
        stage(progress, SyncStage::Looking);
        let outgoing = rounds.next(&root, &space, self.outgoing(&root, &space, device)?);
        let Outgoing {
            begin,
            sent,
            unsent,
            first_copy,
        } = &outgoing;
        let mut session = self.session(identity, target).await?;
        let merged = negotiate(&mut session, (&root, &space), begin, unsent, progress).await?;
        stage(progress, SyncStage::Merging);
        let merged = merged.ok_or_else(|| SyncError::Refused("busy".to_owned()))?;
        // Kept before anything the Mac sends is written, so that a sync cut in the middle goes on with this space and no other.
        self.link_space(&root, merged.space.as_deref())
            .map_err(failed)?;
        let mut session = session.about(self.linked_space());
        let (received, removed, conflicts) = self
            .apply(
                &root,
                &space,
                &mut session,
                &begin.base,
                sent,
                &merged,
                progress,
            )
            .await?;
        store::mark_sent(
            &root,
            &unsent.iter().map(|s| s.id.clone()).collect::<Vec<_>>(),
        )
        .map_err(failed)?;
        let (notes, recorded) = self.after_merge(&root, &mut session).await;
        Ok(SyncReport {
            taken: merged.taken,
            received,
            removed,
            conflicts,
            first_copy: *first_copy,
            commit: merged.commit,
            recorded,
            notes,
        })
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
        let (commit, base) = self.phone_base().map_err(failed)?;
        let first_copy = commit.is_empty() && base.is_empty();
        let changed = changed_files(&base, &hashes_of(space)?);
        let sent: BTreeMap<String, Option<String>> = changed
            .iter()
            .map(|state| (state.path.clone(), state.hash.clone()))
            .collect();
        let unsent = store::unsent(root);
        let begin = Begin {
            base_commit: commit,
            base,
            snapshots: snapshots_of(&unsent),
            changed,
            device: device.to_owned(),
        };
        Ok(Outgoing {
            begin,
            sent,
            unsent,
            first_copy,
        })
    }

    /// Writes what the Mac sent back and remembers it as the new base.
    #[allow(clippy::too_many_arguments)]
    async fn apply(
        &self,
        root: &Path,
        space: &Directory,
        session: &mut Session,
        base: &BTreeMap<String, String>,
        sent: &BTreeMap<String, Option<String>>,
        merged: &Merged,
        progress: &(dyn Fn(SyncProgress) + Sync),
    ) -> Result<(u32, u32, u32), SyncError> {
        let mut run = Applying {
            engine: self,
            space,
            base,
            sent,
            merged,
            new_base: BTreeMap::new(),
            received: 0,
            removed: 0,
        };
        run.receive_all(session, progress).await?;
        let held = hold_conflicts(root, session, merged).await?;
        store::set_held(root, &held).map_err(failed)?;
        self.set_phone_base(&merged.commit, run.new_base)
            .map_err(failed)?;
        Ok((
            run.received,
            run.removed,
            u32::try_from(held.len()).unwrap_or(u32::MAX),
        ))
    }
}

/// What a sync of the phone sends, and what it needs to remember of it.
struct Outgoing {
    begin: Begin,
    /// What each file sent held when the list was made, none for one that was removed.
    sent: BTreeMap<String, Option<String>>,
    unsent: Vec<store::Unsent>,
    first_copy: bool,
}

/// What differs on the phone from what the Mac last sent: the files that are new or changed, and the ones that are gone.
fn changed_files(base: &BTreeMap<String, String>, now: &BTreeMap<String, Found>) -> Vec<FileState> {
    let mut changed: Vec<FileState> = now
        .iter()
        .filter(|(path, found)| base.get(*path) != Some(&found.hash))
        .map(|(path, found)| FileState {
            path: path.clone(),
            hash: Some(found.hash.clone()),
            size: found.size,
        })
        .collect();
    changed.extend(
        base.keys()
            .filter(|path| !now.contains_key(*path))
            .map(|path| FileState {
                path: path.clone(),
                hash: None,
                size: 0,
            }),
    );
    changed
}

/// The versions the Mac has not recorded, as the sync lists them.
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

/// Asks the Mac to merge, sending what it lacks, up to three times; none when it never got to.
async fn negotiate(
    session: &mut Session,
    (root, space): (&Path, &Directory),
    begin: &Begin,
    unsent: &[store::Unsent],
    progress: &(dyn Fn(SyncProgress) + Sync),
) -> Result<Option<Merged>, SyncError> {
    for _ in 0..3 {
        match session
            .call(Call::Sync {
                begin: begin.clone(),
            })
            .await?
        {
            Reply::Merged { merged } => return Ok(Some(merged)),
            Reply::Missing { hashes } => {
                send_missing(session, (root, space), begin, unsent, &hashes, progress).await?;
            }
            Reply::Refused { reason } => return Err(SyncError::Refused(reason)),
            _ => return Err(SyncError::Link(ClientError::Protocol)),
        }
    }
    Ok(None)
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

/// The texts both sides changed: the Mac's version is kept beside the note until the author chooses.
async fn hold_conflicts(
    root: &Path,
    session: &mut Session,
    merged: &Merged,
) -> Result<Vec<store::Held>, SyncError> {
    let mut held = Vec::new();
    for conflict in &merged.conflicts {
        if let Some(mac) = conflict.mac_hash.as_deref().filter(|h| is_hash(h)) {
            let bytes = fetch(session, &conflict.path, mac).await?;
            store::keep_mac_text(root, mac, &bytes).map_err(failed)?;
        }
        held.push(store::Held {
            path: conflict.path.clone(),
            mac_hash: conflict.mac_hash.clone(),
            binary: conflict.binary,
            hunks: conflict.hunks.clone(),
        });
    }
    Ok(held)
}

/// The phone's side of a sync while it writes what the Mac sent back, and what the phone will count as its base afterwards.
struct Applying<'a> {
    engine: &'a Engine,
    space: &'a Directory,
    base: &'a BTreeMap<String, String>,
    sent: &'a BTreeMap<String, Option<String>>,
    merged: &'a Merged,
    new_base: BTreeMap<String, String>,
    received: u32,
    removed: u32,
}

impl Applying<'_> {
    /// Keeps the base a file had, to be settled at the next sync.
    fn keep_base(&mut self, path: &str) {
        if let Some(old) = self.base.get(path) {
            self.new_base.insert(path.to_owned(), old.clone());
        }
    }

    /// Writes the files the Mac sent, then removes the ones it no longer holds.
    async fn receive_all(
        &mut self,
        session: &mut Session,
        progress: &(dyn Fn(SyncProgress) + Sync),
    ) -> Result<(), SyncError> {
        let merged = self.merged;
        let listing: BTreeMap<&str, &FileState> = merged
            .files
            .iter()
            .filter(|state| travels(&state.path))
            .map(|state| (state.path.as_str(), state))
            .collect();
        let conflicted: BTreeSet<&str> = merged.conflicts.iter().map(|c| c.path.as_str()).collect();
        let to_do: Vec<(&str, &FileState)> = listing
            .iter()
            .filter(|(path, _)| !conflicted.contains(*path))
            .map(|(path, state)| (*path, *state))
            .collect();
        let total = u32::try_from(to_do.len()).unwrap_or(u32::MAX);
        for (index, item) in to_do.into_iter().enumerate() {
            self.receive_one(session, progress, (index, total), item)
                .await?;
        }
        self.remove_gone(&listing, &conflicted)
    }

    /// Whether a file needs no fetching: the phone already holds it, or somebody changed it here since it was sent.
    fn settled(&mut self, path: &str, wanted: &str, here: &Option<String>) -> bool {
        if here.as_deref() == Some(wanted) {
            self.new_base.insert(path.to_owned(), wanted.to_owned());
            return true;
        }
        // Only a file nobody touched since it was sent is replaced; one the author typed into meanwhile waits for the next sync.
        let expected = self
            .sent
            .get(path)
            .cloned()
            .unwrap_or_else(|| self.base.get(path).cloned());
        if *here != expected {
            self.keep_base(path);
            return true;
        }
        false
    }

    async fn receive_one(
        &mut self,
        session: &mut Session,
        progress: &(dyn Fn(SyncProgress) + Sync),
        (index, total): (usize, u32),
        (path, state): (&str, &FileState),
    ) -> Result<(), SyncError> {
        let Some(wanted) = state.hash.as_deref().filter(|hash| is_hash(hash)) else {
            return Ok(());
        };
        let relative = relative(path).ok_or(SyncError::Changed)?;
        let here = self.space.read(&relative).ok().map(|bytes| hash(&bytes));
        if self.settled(path, wanted, &here) {
            return Ok(());
        }
        progress(SyncProgress {
            stage: SyncStage::Receiving,
            done: u32::try_from(index).unwrap_or(u32::MAX),
            total,
        });
        let bytes = fetch(session, path, wanted).await?;
        self.space.parent_of(&relative, true).map_err(failed)?;
        let written = lock(&self.engine.state).store.write_proposal(
            self.space,
            &relative,
            &bytes,
            here.as_deref(),
        );
        match written {
            Ok(()) => {
                self.new_base.insert(path.to_owned(), wanted.to_owned());
                self.received += 1;
            }
            Err(WriteError::Changed) => self.keep_base(path),
            Err(WriteError::Io(error)) => return Err(failed(error)),
        }
        Ok(())
    }

    /// What the Mac no longer holds goes, when nobody here changed it.
    fn remove_gone(
        &mut self,
        listing: &BTreeMap<&str, &FileState>,
        conflicted: &BTreeSet<&str>,
    ) -> Result<(), SyncError> {
        let base = self.base;
        for (path, old) in base {
            if conflicted.contains(path.as_str()) {
                self.new_base.insert(path.clone(), old.clone());
            } else if !listing.contains_key(path.as_str()) {
                self.remove_one(path, old)?;
            }
        }
        Ok(())
    }

    fn remove_one(&mut self, path: &String, old: &String) -> Result<(), SyncError> {
        let relative = relative(path).ok_or(SyncError::Changed)?;
        match self.space.read(&relative) {
            Ok(bytes)
                if &hash(&bytes) == old && self.sent.get(path).is_none_or(Option::is_some) =>
            {
                let removed = lock(&self.engine.state)
                    .store
                    .remove(&self.space.path().join(&relative), old);
                match removed {
                    Ok(()) => self.removed += 1,
                    Err(_) => {
                        self.new_base.insert(path.clone(), old.clone());
                    }
                }
            }
            Ok(_) => {
                self.new_base.insert(path.clone(), old.clone());
            }
            Err(_) => {}
        }
        Ok(())
    }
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
        let bytes = space
            .read(&relative(&state.path).ok_or(SyncError::Changed)?)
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

/// One of the Mac's files, whole and as its hash says; a file that is not that is not used.
async fn fetch(session: &mut Session, path: &str, wanted: &str) -> Result<Vec<u8>, SyncError> {
    let mut bytes = Vec::new();
    loop {
        let reply = session
            .call(Call::Read {
                path: path.to_owned(),
                offset: bytes.len() as u64,
            })
            .await?;
        let Reply::Chunk {
            total,
            offset,
            data,
            ..
        } = reply
        else {
            return Err(match reply {
                Reply::Refused { reason } => SyncError::Refused(reason),
                _ => SyncError::Link(ClientError::Protocol),
            });
        };
        let piece = decode(&data).ok_or(SyncError::Link(ClientError::Protocol))?;
        if offset != bytes.len() as u64 || total > MAX_FILE {
            return Err(SyncError::Changed);
        }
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
            device: "iPhone".to_owned(),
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
