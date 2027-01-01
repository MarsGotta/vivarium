//! The phone's side of the version history: snapshots kept as files, and no process ever started.
//!
//! Where the Mac records a git commit (the automatic one after a pause without typing, a named one, the
//! close of a part), the phone writes a snapshot under `.vivarium/phone/versions/<id>/`: the files that
//! changed and a `manifest.json` (name, time, files, hashes). The manifest is written last, so a snapshot
//! without one was interrupted and does not exist. Nothing there is a cache: it waits for the Mac, which
//! records each snapshot as a version when the two meet.
//!
//! The phone's base is `.vivarium/phone/base.json`: the Mac commit the phone last received and the hash
//! of each file it came with. A file whose hash differs from its base is a change of the phone's. With no
//! Mac yet the base is empty.
//!
//! Every write goes through the store's own primitives (`create_new`, `put_over`) below a [`Directory`] opened on the space, so no
//! link is followed. Nothing but Vivarium writes here, so its lists are put over the ones before in one step.

use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsStr;
use std::fs;
use std::io;
use std::os::fd::AsFd;
use std::path::{Component, Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

use super::ledger::{Ledger, Past, Planned};
use super::{Outcome, SavedFile, Version, inside};
use crate::base::names;
use crate::base::trouble_log::{Heeded, Level, Line, note};
use crate::store::git::{Git, Writing};
use crate::store::places::{Agreed, Place, settled};
use crate::store::relocate::rename;
use crate::store::review::read_record;
use crate::store::spelling::{Spelling, spelling};
use crate::store::version_names::AUTOMATIC;
use crate::store::{Directory, create_new, hash, put_over};

const FOLDER: &str = ".vivarium/phone";
const VERSIONS: &str = ".vivarium/phone/versions";
const BASE: &str = ".vivarium/phone/base.json";
const MANIFEST: &str = "manifest.json";
const SENT: &str = ".vivarium/phone/sent.json";
const CONFLICTS: &str = ".vivarium/phone/conflicts.json";
pub(crate) const AI_QUEUE: &str = ".vivarium/phone/ai-queue.json";
pub(crate) const TREE_DRAFTS: &str = ".vivarium/phone/new-trees.json";
pub(crate) const TREE_RECORDS: &str = ".vivarium/phone/tree-records.json";
/// The id of the Mac's author space the phone holds.
pub(crate) const SPACE_ID: &str = ".vivarium/phone/space";
/// What the phone last agreed with the Mac of each part's notes, the notes both changed, and the records that wait for the Mac.
pub(crate) const NOTES_BASE: &str = ".vivarium/phone/notes-base.json";
pub(crate) const NOTE_CONFLICTS: &str = ".vivarium/phone/note-conflicts.json";
pub(crate) const RECORDS: &str = ".vivarium/phone/records.json";
/// The id of the sync whose end the phone has not heard, and what the last one left out.
pub(crate) const OFFER: &str = ".vivarium/phone/offer.json";
pub(crate) const LEFT_OUT: &str = ".vivarium/phone/left-out.json";
/// What the sync that runs has written since the base was remembered.
const LANDED: &str = ".vivarium/phone/landed.jsonl";
const HELD: &str = ".vivarium/phone/conflicts";

/// What the phone last received from the Mac.
#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Base {
    /// The Mac's commit the phone last received; empty while there is no Mac yet.
    pub(crate) commit: String,
    /// The hash of every file it came with, by path inside the space.
    pub(crate) files: BTreeMap<String, String>,
    /// What waits to be moved, on the phone or on the Mac.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(crate) places: Vec<Place>,
}

impl Base {
    /// Counts what both sides hold from now on.
    pub(crate) fn settle(&mut self, agreed: Agreed) {
        if let Agreed::Moved { from, .. } = &agreed {
            settled(&mut self.places, from);
        }
        agreed.settle(&mut self.files);
    }
}

/// One file of a snapshot: its hash, or none when the snapshot removed it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Entry {
    path: String,
    hash: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Manifest {
    id: String,
    /// The name as the history lists it: «Automática», «Versión con nombre: …» or the close's own.
    name: String,
    automatic: bool,
    /// When it was made, in seconds since 1970.
    at: u32,
    /// The clock text the engine gave, when it gave one.
    date: Option<String>,
    /// What makes the snapshot the one of a close, so that the same close is recorded once.
    key: Option<String>,
    /// The Mac commit the phone was based on.
    base: String,
    /// Which snapshot of the phone this is, counting from one: two made in the same second keep the order they were made in.
    #[serde(default)]
    seq: u32,
    files: Vec<Entry>,
}

fn failed(error: impl std::fmt::Display) -> io::Error {
    io::Error::other(error.to_string())
}

fn now() -> u32 {
    let seconds = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_secs());
    u32::try_from(seconds).unwrap_or(u32::MAX)
}

/// Whether the phone keeps versions in the space: any folder it can open.
pub(crate) fn keeps(root: &Path) -> bool {
    Directory::open(root).is_ok()
}

/// Whether a path of the space holds, written so, what was going to be put there.
pub(crate) fn landed(space: &Directory, planned: &Planned) -> bool {
    match (&planned.after, spelling(space, &planned.at)) {
        (None, spelled) => spelled == Spelling::Absent,
        (Some(after), Spelling::Exact) => holds(space, &planned.at).as_ref() == Some(after),
        _ => false,
    }
}

/// What stands for what a folder holds in the note of a move.
pub(crate) const A_FOLDER: &str = "folder";

/// The hash of what a path of the space holds, or `A_FOLDER` for a folder; none when nothing can be read there.
pub(crate) fn holds(space: &Directory, path: &str) -> Option<String> {
    let path = Path::new(path);
    match space.read(path) {
        Ok(bytes) => Some(hash(&bytes)),
        Err(_) => space
            .directory_metadata(path)
            .ok()
            .map(|_| A_FOLDER.to_owned()),
    }
}

/// The phone's base, empty when it has none: what was last remembered, and what a sync that was cut had already written since.
pub(crate) fn base(root: &Path) -> Base {
    let Ok(space) = Directory::open(root) else {
        return Base::default();
    };
    // Both sides say it again at the next sync, which holds the texts that differ: one that cannot be read is noted and taken as none.
    let read = read_record::<Base>(&space, BASE).noted("sync", "base-unreadable");
    let Some((mut base, Some(held))) = read else {
        return Base::default();
    };
    if let Some(past) = Past::read(&space, LANDED).filter(|past| past.is_of(&held)) {
        for agreed in past.agreed(|planned| landed(&space, planned)) {
            base.settle(agreed);
        }
    }
    base
}

/// Remembers what both sides hold: the Mac's commit and the hash of each file.
pub(crate) fn set_base(root: &Path, base: &Base) -> io::Result<()> {
    let bytes = serde_json::to_vec_pretty(base).map_err(failed)?;
    replace(&Directory::open(root)?, BASE, &bytes)
}

/// Remembers what both sides hold, and starts the note of what a sync is about to write over it.
pub(crate) fn set_base_and_note(root: &Path, base: &Base) -> io::Result<Ledger> {
    set_base(root, base)?;
    let bytes = serde_json::to_vec_pretty(base).map_err(failed)?;
    Ledger::start(&Directory::open(root)?, LANDED, &hash(&bytes), None)
}

/// What the phone asked of the Mac's team and the Mac has not taken yet, as the engine wrote it; empty when there is none.
pub(crate) fn ai_queue(root: &Path) -> Vec<u8> {
    Directory::open(root)
        .ok()
        .and_then(|space| space.read(Path::new(AI_QUEUE)).ok())
        .unwrap_or_default()
}

/// Replaces the list of what waits for the Mac's team.
pub(crate) fn set_ai_queue(root: &Path, bytes: &[u8]) -> io::Result<()> {
    replace(&Directory::open(root)?, AI_QUEUE, bytes)
}

/// The conversations of new trees the author left to take up again, as the engine wrote them; empty when there is none. They are
/// the phone's own, as the Mac keeps its own in its app settings, and never travel.
pub(crate) fn tree_drafts(root: &Path) -> Vec<u8> {
    Directory::open(root)
        .ok()
        .and_then(|space| space.read(Path::new(TREE_DRAFTS)).ok())
        .unwrap_or_default()
}

/// Replaces the conversations of new trees kept on the phone.
pub(crate) fn set_tree_drafts(root: &Path, bytes: &[u8]) -> io::Result<()> {
    replace(&Directory::open(root)?, TREE_DRAFTS, bytes)
}

/// What the author decided in the conversations of trees created on the phone that the Mac has not written in its record yet, as
/// the engine wrote it; empty when there is none. It is the phone's own and never travels.
pub(crate) fn tree_records(root: &Path) -> Vec<u8> {
    Directory::open(root)
        .ok()
        .and_then(|space| space.read(Path::new(TREE_RECORDS)).ok())
        .unwrap_or_default()
}

/// Replaces what waits to be written in the Mac's record.
pub(crate) fn set_tree_records(root: &Path, bytes: &[u8]) -> io::Result<()> {
    replace(&Directory::open(root)?, TREE_RECORDS, bytes)
}

/// One of the phone's own files that keep its notes and records for the Mac (`NOTES_BASE`, `NOTE_CONFLICTS`, `RECORDS`), as the
/// engine wrote it; empty when there is none. They never travel.
pub(crate) fn phone_file(root: &Path, name: &'static str) -> Vec<u8> {
    Directory::open(root)
        .ok()
        .and_then(|space| space.read(Path::new(name)).ok())
        .unwrap_or_default()
}

/// One of the phone's own records, read by the same rule as a work's: the empty one when there is no file, an error that names one
/// that cannot be read.
pub(crate) fn phone_record<T: DeserializeOwned + Default>(
    root: &Path,
    name: &str,
) -> io::Result<T> {
    Ok(read_record(&Directory::open(root)?, name)?.0)
}

/// One of the phone's own records that is about to be written over. Nothing but the app writes these and nobody can mend one from
/// a phone, so one that cannot be read is put aside beside itself, under a name no other has, and a new one begins.
pub(crate) fn phone_record_anew<T: DeserializeOwned + Default>(
    root: &Path,
    name: &str,
) -> io::Result<T> {
    let space = Directory::open(root)?;
    match read_record(&space, name) {
        Err(error) if error.kind() == io::ErrorKind::InvalidData => {
            put_aside(&space, name)?;
            let line = Line::new("device", "list-put-aside").id("file", name);
            note(Level::Warn, line);
            Ok(T::default())
        }
        read => Ok(read?.0),
    }
}

/// Renames a file to `….unreadable-1`, or the first number after it that is free.
fn put_aside(space: &Directory, path: &str) -> io::Result<()> {
    let path = Path::new(path);
    let parent = space.parent_of(path, false)?;
    let leaf = path.file_name().and_then(OsStr::to_str);
    let leaf = leaf.ok_or_else(|| failed("no file name"))?;
    for number in 1..u16::MAX {
        let aside = format!("{leaf}.unreadable-{number}");
        match rename((&parent, leaf), (&parent, &aside)) {
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
            done => return done,
        }
    }
    Err(failed("no name is left to put it aside"))
}

/// Replaces one of the phone's own files for its notes and records.
pub(crate) fn set_phone_file(root: &Path, name: &'static str, bytes: &[u8]) -> io::Result<()> {
    replace(&Directory::open(root)?, name, bytes)
}

/// Puts `bytes` in the phone's own file at `path`, over the ones it holds. One that cannot be read now stays: whoever asks for this
/// read it before, and took it for empty.
pub(super) fn replace(space: &Directory, path: &str, bytes: &[u8]) -> io::Result<()> {
    let path = Path::new(path);
    let parent = space.parent_of(path, true)?;
    let leaf = path.file_name().ok_or_else(|| failed("no file name"))?;
    match space.read(path) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
        _ => put_over(parent.as_fd(), Path::new(leaf), bytes),
    }
}

/// A snapshot the Mac has not recorded yet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Unsent {
    pub(crate) id: String,
    pub(crate) name: String,
    pub(crate) automatic: bool,
    pub(crate) at: u32,
    /// Each file with its hash, or none for one the snapshot removed.
    pub(crate) files: Vec<(String, Option<String>)>,
}

/// The snapshots the Mac has not recorded, oldest first.
pub(crate) fn unsent(root: &Path) -> Vec<Unsent> {
    let Ok(space) = Directory::open(root) else {
        return Vec::new();
    };
    let sent = sent_ids(&space);
    let mut found: Vec<Manifest> = manifests(&space)
        .into_iter()
        .filter(|manifest| !sent.contains(&manifest.id))
        .collect();
    found.sort_by(|a, b| (a.at, a.seq, &a.id).cmp(&(b.at, b.seq, &b.id)));
    found
        .into_iter()
        .map(|manifest| Unsent {
            id: manifest.id,
            name: manifest.name,
            automatic: manifest.automatic,
            at: manifest.at,
            files: manifest
                .files
                .into_iter()
                .map(|entry| (entry.path, entry.hash))
                .collect(),
        })
        .collect()
}

fn sent_ids(space: &Directory) -> BTreeSet<String> {
    space
        .read(Path::new(SENT))
        .ok()
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .unwrap_or_default()
}

/// Remembers that the Mac recorded these snapshots, so that they are not sent again.
pub(crate) fn mark_sent(root: &Path, ids: &[String]) -> io::Result<()> {
    let space = Directory::open(root)?;
    let mut sent = sent_ids(&space);
    sent.extend(ids.iter().cloned());
    let_go(&space, root, &mut sent);
    let bytes = serde_json::to_vec_pretty(&sent).map_err(failed)?;
    replace(&space, SENT, &bytes)
}

/// Takes away the snapshots that are one copy too many, since all of them are read again and again: the Mac recorded them
/// and the repository holds their texts. The newest snapshot of each file stays, which the next save is told apart from, and
/// so do the ones from before the repository, which are all there is of their time. With no repository nothing goes.
fn let_go(space: &Directory, root: &Path, sent: &mut BTreeSet<String>) {
    let git = Git::new(root);
    if !git.keeps() {
        return;
    }
    let before = last_before_repository(space);
    let mut all = manifests(space);
    all.sort_by(|a, b| (b.at, b.seq, &b.id).cmp(&(a.at, a.seq, &a.id)));
    let mut named = BTreeSet::new();
    for manifest in &all {
        // Every path is noted, so no `any`, which stops at the first.
        let new = manifest.files.iter().map(|entry| named.insert(&entry.path));
        let newest = new.fold(false, |newest, new| newest | new);
        let spent = !newest && manifest.seq > before && sent.contains(&manifest.id);
        if spent && holds_all(&git, space, manifest) && remove_snapshot(space, &manifest.id) {
            sent.remove(&manifest.id);
        }
    }
}

/// Whether the repository has every text the snapshot holds.
fn holds_all(git: &Git, space: &Directory, manifest: &Manifest) -> bool {
    let files = Path::new(VERSIONS).join(&manifest.id).join("files");
    let held = |entry: &Entry| {
        let bytes = space.read(&files.join(&entry.path)).ok()?;
        let writing = Writing {
            input: Some(&bytes),
            ..Writing::default()
        };
        let id = git.write(&["hash-object", "--no-filters", "--stdin"], &[], writing)?;
        let id = String::from_utf8(id).ok()?;
        git.read(&["cat-file", "-e", id.trim()], &[])
    };
    let texts = manifest.files.iter().filter(|entry| entry.hash.is_some());
    texts.into_iter().all(|entry| held(entry).is_some())
}

/// Removes the folder of a snapshot, reached through no link. Says whether it is gone.
fn remove_snapshot(space: &Directory, id: &str) -> bool {
    let folder = Path::new(VERSIONS).join(id);
    space.parent_of(&folder.join(MANIFEST), false).is_ok()
        && fs::remove_dir_all(space.path().join(folder))
            .noted("versions", "snapshot-not-removed")
            .is_some()
}

/// A text the Mac did not merge and the author has not chosen yet.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Held {
    pub(crate) path: String,
    /// The hash of the Mac's text, which the phone keeps beside this note.
    pub(crate) mac_hash: Option<String>,
    /// The hash of the text both started from, kept beside this note too; none when nobody knows it.
    #[serde(default)]
    pub(crate) base_hash: Option<String>,
    pub(crate) binary: bool,
}

/// The texts waiting for the author's choice.
pub(crate) fn held(root: &Path) -> io::Result<Vec<Held>> {
    phone_record(root, CONFLICTS)
}

/// Replaces the list of texts waiting for the author's choice.
pub(crate) fn set_held(root: &Path, held: &[Held]) -> io::Result<()> {
    let bytes = serde_json::to_vec_pretty(held).map_err(failed)?;
    replace(&Directory::open(root)?, CONFLICTS, &bytes)
}

/// Keeps a text of a conflict (the Mac's, or the one both started from) beside the note, by its hash.
pub(crate) fn keep_text(root: &Path, text_hash: &str, bytes: &[u8]) -> io::Result<()> {
    let space = Directory::open(root)?;
    let relative = Path::new(HELD).join(text_hash);
    let parent = space.parent_of(&relative, true)?;
    match create_new(parent.as_fd(), Path::new(text_hash), bytes) {
        Err(error) if error.kind() != io::ErrorKind::AlreadyExists => Err(error),
        _ => Ok(()),
    }
}

/// A text of a conflict, when it is kept and still holds what its hash says.
pub(crate) fn kept_text(root: &Path, text_hash: &str) -> Option<Vec<u8>> {
    if !names::is_hash(text_hash) {
        return None;
    }
    let space = Directory::open(root).ok()?;
    let bytes = space.read(&Path::new(HELD).join(text_hash)).ok()?;
    (hash(&bytes) == text_hash).then_some(bytes)
}

/// Records the files saved since the last pause, when some differ from what the phone last held of them.
pub(crate) fn record_batch(root: &Path, files: &[SavedFile]) -> (Outcome, bool) {
    let mut wanted: Vec<(String, Option<&[u8]>)> = Vec::new();
    for file in files {
        match within(root, &file.path) {
            Some(path) if file.mode == "0" => wanted.push((path, None)),
            Some(path) => wanted.push((path, Some(&file.bytes))),
            None => {}
        }
    }
    let Ok(space) = Directory::open(root) else {
        return (Outcome::Failed, false);
    };
    let known = latest(&space, root, wanted.iter().map(|(path, _)| path.as_str()));
    let changed: Vec<(String, Option<Vec<u8>>)> = wanted
        .into_iter()
        .filter(|(path, bytes)| known.get(path) != Some(&bytes.map(hash)))
        .map(|(path, bytes)| (path, bytes.map(<[u8]>::to_vec)))
        .collect();
    if changed.is_empty() {
        return (Outcome::Nothing, false);
    }
    match snapshot(&space, root, AUTOMATIC, true, None, None, &changed) {
        Ok(id) => (Outcome::Recorded(id), false),
        Err(_) => (Outcome::Failed, false),
    }
}

/// Records `branch` of `work` as it is saved (or `bytes`, when given) in a snapshot called `subject`, even when an earlier one holds
/// the same bytes: the name is what lists it.
pub(crate) fn record_with(
    root: &Path,
    work: &Directory,
    branch: &Path,
    subject: &str,
    date: &str,
    bytes: Option<Vec<u8>>,
) -> Option<String> {
    let space = Directory::open(root).ok()?;
    let path = scoped(root, work, branch)?;
    let bytes = match bytes {
        Some(bytes) => bytes,
        None => work.read(branch).ok()?,
    };
    snapshot(
        &space,
        root,
        subject,
        false,
        Some(date),
        None,
        &[(path, Some(bytes))],
    )
    .ok()
}

/// The key of the snapshot kept once for `key`.
fn once_key(key: &str) -> String {
    format!("once:{}", hash(key.as_bytes()))
}

/// Whether there is a snapshot kept once for `key`.
pub(crate) fn holds_once(root: &Path, key: &str) -> bool {
    let key = once_key(key);
    Directory::open(root).is_ok_and(|space| {
        manifests(&space)
            .iter()
            .any(|m| m.key.as_deref() == Some(&key))
    })
}

/// One snapshot called `subject` with every file of `files`, relative to the work.
pub(crate) fn record_files(
    root: &Path,
    work: &Directory,
    files: &[(PathBuf, Vec<u8>)],
    (subject, date): (&str, &str),
    key: Option<&str>,
) -> Option<String> {
    let space = Directory::open(root).ok()?;
    let files = files
        .iter()
        .map(|(path, bytes)| Some((scoped(root, work, path)?, Some(bytes.clone()))))
        .collect::<Option<Vec<_>>>()?;
    let key = key.map(once_key);
    snapshot(&space, root, subject, false, Some(date), key, &files).ok()
}

/// Records the close of a part: the files of `paths`, relative to the work, as they are now. The same close is recorded once, and
/// then says it was already there.
pub(crate) fn record_close(
    root: &Path,
    work: &Directory,
    subject: &str,
    id: &str,
    date: &str,
    paths: &[&Path],
) -> Option<bool> {
    let space = Directory::open(root).ok()?;
    let key = close_key(id);
    if manifests(&space)
        .iter()
        .any(|m| m.key.as_deref() == Some(&key))
    {
        return Some(false);
    }
    let mut files = Vec::new();
    for path in paths {
        let scoped = scoped(root, work, path)?;
        match work.read(path) {
            Ok(bytes) => files.push((scoped, Some(bytes))),
            Err(error) if error.kind() == io::ErrorKind::NotFound => files.push((scoped, None)),
            Err(_) => return None,
        }
    }
    snapshot(&space, root, subject, false, Some(date), Some(key), &files).ok()?;
    Some(true)
}

/// Whether the close with this id was recorded.
pub(crate) fn close_saved(root: &Path, id: &str) -> bool {
    let key = close_key(id);
    Directory::open(root).is_ok_and(|space| {
        manifests(&space)
            .iter()
            .any(|m| m.key.as_deref() == Some(&key))
    })
}

/// The snapshots that hold `file`, newest first.
pub(crate) fn list(root: &Path, file: &Path) -> Option<Vec<Version>> {
    let space = Directory::open(root).ok()?;
    let path = within(root, file)?;
    Some(listed(manifests(&space).into_iter(), &path))
}

fn listed(manifests: impl Iterator<Item = Manifest>, path: &str) -> Vec<Version> {
    let mut found: Vec<Manifest> = manifests
        .filter(|manifest| manifest.files.iter().any(|entry| entry.path == path))
        .collect();
    found.sort_by(|a, b| (b.at, b.seq, &b.id).cmp(&(a.at, a.seq, &a.id)));
    found
        .into_iter()
        .map(|manifest| Version {
            id: manifest.id,
            at: manifest.at,
            automatic: manifest.automatic,
            subject: manifest.name,
        })
        .collect()
}

/// Where the last snapshot taken before the space had a repository is noted.
const BEFORE_REPOSITORY: &str = ".vivarium/phone/before-repository";

/// Notes that the snapshots there are now are the history from before the repository.
pub(crate) fn mark_before_repository(root: &Path) -> io::Result<()> {
    let space = Directory::open(root)?;
    let last = manifests(&space).iter().map(|one| one.seq).max();
    replace(
        &space,
        BEFORE_REPOSITORY,
        last.unwrap_or(0).to_string().as_bytes(),
    )
}

/// The number of the last snapshot taken before the space had a repository; 0 when none was.
fn last_before_repository(space: &Directory) -> u32 {
    space
        .read(Path::new(BEFORE_REPOSITORY))
        .ok()
        .and_then(|bytes| String::from_utf8(bytes).ok()?.parse::<u32>().ok())
        .unwrap_or(0)
}

fn before_repository(space: &Directory) -> impl Iterator<Item = Manifest> {
    let last = last_before_repository(space);
    manifests(space)
        .into_iter()
        .filter(move |manifest| manifest.seq <= last)
}

/// The snapshots from before the repository that hold `file`, newest first.
pub(crate) fn list_before_repository(root: &Path, file: &Path) -> Option<Vec<Version>> {
    let space = Directory::open(root).ok()?;
    let path = within(root, file)?;
    Some(listed(before_repository(&space), &path))
}

/// Whether the close with this id was recorded before the space had a repository.
pub(crate) fn close_before_repository(root: &Path, id: &str) -> bool {
    let key = close_key(id);
    Directory::open(root).is_ok_and(|space| {
        before_repository(&space).any(|manifest| manifest.key.as_deref() == Some(&key))
    })
}

/// The bytes a snapshot holds of `file`. An id that is not a snapshot's plain name gets nothing.
pub(crate) fn bytes_of(root: &Path, id: &str, file: &Path) -> Option<Vec<u8>> {
    if !plain_id(id) {
        return None;
    }
    let space = Directory::open(root).ok()?;
    let path = within(root, file)?;
    let manifest = manifest_of(&space, id)?;
    let wanted = manifest
        .files
        .iter()
        .find(|entry| entry.path == path)?
        .hash
        .clone()?;
    let bytes = space
        .read(&Path::new(VERSIONS).join(id).join("files").join(&path))
        .ok()?;
    (hash(&bytes) == wanted).then_some(bytes)
}

/// The size of a file as a snapshot holds it; none when the snapshot has no such file, or holds another text there.
pub(crate) fn size_of(root: &Path, id: &str, file: &Path) -> Option<u64> {
    if !plain_id(id) {
        return None;
    }
    Some(bytes_of(root, id, file)?.len() as u64)
}

/// The snapshots in the space, any order. A folder without a readable manifest is not one.
fn manifests(space: &Directory) -> Vec<Manifest> {
    let Ok(entries) = space.entries(Path::new(VERSIONS)) else {
        return Vec::new();
    };
    entries
        .into_iter()
        .filter(|(_, is_dir)| *is_dir)
        .filter_map(|(name, _)| manifest_of(space, name.to_str()?))
        .collect()
}

fn manifest_of(space: &Directory, id: &str) -> Option<Manifest> {
    if !plain_id(id) {
        return None;
    }
    let bytes = space
        .read(&Path::new(VERSIONS).join(id).join(MANIFEST))
        .ok()?;
    let manifest: Manifest = serde_json::from_slice(&bytes).ok()?;
    (manifest.id == id).then_some(manifest)
}

/// The hash the phone last held of each of `paths` (none when it removed the file), from the newest snapshot that names it or else
/// from its base. A path nothing names is absent from the answer.
fn latest<'a>(
    space: &Directory,
    root: &Path,
    paths: impl Iterator<Item = &'a str>,
) -> BTreeMap<String, Option<String>> {
    let mut wanted: BTreeSet<&str> = paths.collect();
    let mut known = BTreeMap::new();
    let mut all = manifests(space);
    all.sort_by(|a, b| (b.at, b.seq, &b.id).cmp(&(a.at, a.seq, &a.id)));
    for manifest in &all {
        for entry in &manifest.files {
            if wanted.remove(entry.path.as_str()) {
                known.insert(entry.path.clone(), entry.hash.clone());
            }
        }
        if wanted.is_empty() {
            break;
        }
    }
    let base = base(root);
    for path in wanted {
        if let Some(hash) = base.files.get(path) {
            known.insert(path.to_owned(), Some(hash.clone()));
        }
    }
    known
}

/// Writes the files of a snapshot under its folder and says which paths it does not hold: a disk that tells no case apart has room for
/// one of two names of the same file. The one it has now goes first.
fn write_snapshot_files<'a>(
    space: &Directory,
    folder: &Path,
    files: &'a [(String, Option<Vec<u8>>)],
) -> io::Result<BTreeSet<&'a str>> {
    let mut left_out = BTreeSet::new();
    let mut texts: Vec<(&str, &Vec<u8>)> = files
        .iter()
        .filter_map(|(path, bytes)| Some((path.as_str(), bytes.as_ref()?)))
        .collect();
    texts.sort_by_key(|(path, _)| spelling(space, path) != Spelling::Exact);
    for (path, bytes) in texts {
        if !write_snapshot_file(space, &folder.join("files").join(path), bytes)? {
            left_out.insert(path);
        }
    }
    Ok(left_out)
}

/// Writes one file of a snapshot, leaving alone one that is there already. Says whether it holds these bytes.
fn write_snapshot_file(space: &Directory, relative: &Path, bytes: &[u8]) -> io::Result<bool> {
    refuse_escape(relative)?;
    let parent = space.parent_of(relative, true)?;
    let leaf = relative.file_name().ok_or_else(|| failed("no file name"))?;
    match create_new(parent.as_fd(), Path::new(leaf), bytes) {
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {
            Ok(space.read(relative)? == bytes)
        }
        written => written.map(|()| true),
    }
}

/// Writes one snapshot: its files first, its manifest last.
fn snapshot(
    space: &Directory,
    root: &Path,
    name: &str,
    automatic: bool,
    date: Option<&str>,
    key: Option<String>,
    files: &[(String, Option<Vec<u8>>)],
) -> io::Result<String> {
    let at = now();
    let mut entries: Vec<Entry> = files
        .iter()
        .map(|(path, bytes)| Entry {
            path: path.clone(),
            hash: bytes.as_deref().map(hash),
        })
        .collect();
    let listing = serde_json::to_vec(&(name, at, &entries, &key)).map_err(failed)?;
    let id = format!("{at:010}-{}", &hash(&listing)[..16]);
    let folder = Path::new(VERSIONS).join(&id);
    if space.read(&folder.join(MANIFEST)).is_ok() {
        return Ok(id);
    }
    let left_out = write_snapshot_files(space, &folder, files)?;
    entries.retain(|entry| !left_out.contains(entry.path.as_str()));
    let manifest = Manifest {
        id: id.clone(),
        name: name.to_owned(),
        automatic,
        at,
        date: date.map(str::to_owned),
        key,
        base: base(root).commit,
        seq: manifests(space).iter().map(|m| m.seq).max().unwrap_or(0) + 1,
        files: entries,
    };
    let bytes = serde_json::to_vec_pretty(&manifest).map_err(failed)?;
    let relative = folder.join(MANIFEST);
    let parent = space.parent_of(&relative, true)?;
    match create_new(parent.as_fd(), Path::new(MANIFEST), &bytes) {
        Err(error) if error.kind() != io::ErrorKind::AlreadyExists => Err(error),
        _ => Ok(id),
    }
}

/// A path inside the space, spelled from the space's root, for `branch` of `work`. None when either leaves the space.
fn scoped(root: &Path, work: &Directory, branch: &Path) -> Option<String> {
    refuse_escape(branch).ok()?;
    within(root, &work.path().join(branch))
}

/// A path inside the space made only of plain names, and none of the phone's own.
fn within(root: &Path, file: &Path) -> Option<String> {
    let path = inside(root, file)?;
    (refuse_escape(Path::new(&path)).is_ok() && !is_phones_own(&path)).then_some(path)
}

/// Components that are not plain names (`..`, a root, a prefix) never go below a snapshot's folder.
fn refuse_escape(path: &Path) -> io::Result<()> {
    if path
        .components()
        .all(|part| matches!(part, Component::Normal(_)))
    {
        Ok(())
    } else {
        Err(failed("the path leaves the space"))
    }
}

/// The phone's own folder is never one of the files it snapshots.
fn is_phones_own(path: &str) -> bool {
    path == FOLDER || path.starts_with(".vivarium/phone/")
}

fn plain_id(id: &str) -> bool {
    !id.is_empty() && id.len() <= 40 && id.chars().all(|c| c.is_ascii_hexdigit() || c == '-')
}

fn close_key(id: &str) -> String {
    format!("close:{}", hash(id.as_bytes()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::side::side;
    use crate::store::{creation, use_phone_side};

    type Test = Result<(), Box<dyn std::error::Error>>;

    fn saved(part: &Path, text: &str) -> [SavedFile; 1] {
        [SavedFile::new(part, text.as_bytes().to_vec())]
    }

    /// Five snapshots of one part on a phone, none of them sent: one from before the repository, two it holds, one it
    /// never got and the newest, which it holds.
    fn five_snapshots(root: &Path, part: &Path) -> Test {
        fs::create_dir_all(root.join("work/branches"))?;
        fs::write(part, "Antes.\n")?;
        use_phone_side(root);
        record_batch(root, &saved(part, "Antes del repositorio.\n"));
        mark_before_repository(root)?;
        creation::initialize_versions(root)?;
        for text in ["Una.\n", "Dos.\n"] {
            side(root).record_batch(root, &saved(part, text), true);
        }
        record_batch(root, &saved(part, "Solo en la foto.\n"));
        side(root).record_batch(root, &saved(part, "Tres.\n"), true);
        Ok(())
    }

    #[test]
    fn a_snapshot_the_mac_has_and_the_repository_holds_is_let_go() -> Test {
        let space = tempfile::tempdir()?;
        let root = fs::canonicalize(space.path())?;
        let part = root.join("work/branches/part.md");
        five_snapshots(&root, &part)?;
        let ids: Vec<String> = unsent(&root).into_iter().map(|one| one.id).collect();
        assert_eq!(ids.len(), 5);

        mark_sent(&root, &ids)?;

        let kept = Directory::open(&root)?;
        let mut left: Vec<u32> = manifests(&kept).iter().map(|one| one.seq).collect();
        left.sort_unstable();
        assert_eq!(
            left,
            [1, 4, 5],
            "before the repository, not in it, the newest"
        );
        assert!(unsent(&root).is_empty());
        let again = record_batch(&root, &saved(&part, "Tres.\n")).0;
        assert_eq!(again, Outcome::Nothing);
        let listed = side(&root).list(&root, &part).ok_or("no list")?;
        assert!(listed.iter().any(|version| version.id == ids[0]));
        Ok(())
    }
}
