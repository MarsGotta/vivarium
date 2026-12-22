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
//! Every write goes through the store's own primitives (`create_new`, `write_stamped`) below a
//! [`Directory`] opened on the space, so no link is followed and nothing replaces what is there.

use std::collections::{BTreeMap, BTreeSet};
use std::io;
use std::os::fd::AsFd;
use std::path::{Component, Path};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use super::{AUTOMATIC, Outcome, SavedFile, Version, inside};
use crate::store::{Directory, create_new, hash, write_stamped};

const FOLDER: &str = ".vivarium/phone";
const VERSIONS: &str = ".vivarium/phone/versions";
const BASE: &str = ".vivarium/phone/base.json";
const MANIFEST: &str = "manifest.json";
const SENT: &str = ".vivarium/phone/sent.json";
const CONFLICTS: &str = ".vivarium/phone/conflicts.json";
const AI_QUEUE: &str = ".vivarium/phone/ai-queue.json";
const TREE_DRAFTS: &str = ".vivarium/phone/new-trees.json";
const TREE_RECORDS: &str = ".vivarium/phone/tree-records.json";
/// The id of the Mac's author space the phone holds.
pub(crate) const SPACE_ID: &str = ".vivarium/phone/space";
/// What the phone last agreed with the Mac of each part's notes, the notes both changed, and the records that wait for the Mac.
pub(crate) const NOTES_BASE: &str = ".vivarium/phone/notes-base.json";
pub(crate) const NOTE_CONFLICTS: &str = ".vivarium/phone/note-conflicts.json";
pub(crate) const RECORDS: &str = ".vivarium/phone/records.json";
const HELD: &str = ".vivarium/phone/conflicts";

/// What the phone last received from the Mac.
#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Base {
    /// The Mac's commit the phone last received; empty while there is no Mac yet.
    pub(crate) commit: String,
    /// The hash of every file it came with, by path inside the space.
    pub(crate) files: BTreeMap<String, String>,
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

/// The phone's base, empty when it has none.
pub(crate) fn base(root: &Path) -> Base {
    Directory::open(root)
        .ok()
        .and_then(|space| space.read(Path::new(BASE)).ok())
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .unwrap_or_default()
}

/// Remembers what the Mac sent: its commit and the hash of each file.
pub(crate) fn set_base(root: &Path, base: &Base) -> io::Result<()> {
    let bytes = serde_json::to_vec_pretty(base).map_err(failed)?;
    replace(&Directory::open(root)?, BASE, &bytes)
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

/// Replaces one of the phone's own files for its notes and records.
pub(crate) fn set_phone_file(root: &Path, name: &'static str, bytes: &[u8]) -> io::Result<()> {
    replace(&Directory::open(root)?, name, bytes)
}

/// Puts `bytes` in the phone's own file at `path`: it is created, or replaces the bytes it holds now.
fn replace(space: &Directory, path: &str, bytes: &[u8]) -> io::Result<()> {
    let path = Path::new(path);
    let parent = space.parent_of(path, true)?;
    let leaf = path.file_name().ok_or_else(|| failed("no file name"))?;
    match space.read(path) {
        Ok(current) => write_stamped(parent.as_fd(), Path::new(leaf), bytes, &hash(&current))
            .map(|_| ())
            .map_err(|error| failed(format!("{error:?}"))),
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            create_new(parent.as_fd(), Path::new(leaf), bytes)
        }
        Err(error) => Err(error),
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
    let bytes = serde_json::to_vec_pretty(&sent).map_err(failed)?;
    replace(&space, SENT, &bytes)
}

/// A text the Mac did not merge and the author has not chosen yet.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Held {
    pub(crate) path: String,
    /// The hash of the Mac's text, which the phone keeps beside this note.
    pub(crate) mac_hash: Option<String>,
    pub(crate) binary: bool,
    pub(crate) hunks: Vec<crate::sync::Hunk>,
}

/// The texts waiting for the author's choice.
pub(crate) fn held(root: &Path) -> Vec<Held> {
    Directory::open(root)
        .ok()
        .and_then(|space| space.read(Path::new(CONFLICTS)).ok())
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .unwrap_or_default()
}

/// Replaces the list of texts waiting for the author's choice.
pub(crate) fn set_held(root: &Path, held: &[Held]) -> io::Result<()> {
    let bytes = serde_json::to_vec_pretty(held).map_err(failed)?;
    replace(&Directory::open(root)?, CONFLICTS, &bytes)
}

/// Keeps the Mac's text of a conflict beside the note, by its hash.
pub(crate) fn keep_mac_text(root: &Path, mac_hash: &str, bytes: &[u8]) -> io::Result<()> {
    let space = Directory::open(root)?;
    let relative = Path::new(HELD).join(mac_hash);
    let parent = space.parent_of(&relative, true)?;
    match create_new(parent.as_fd(), Path::new(mac_hash), bytes) {
        Err(error) if error.kind() != io::ErrorKind::AlreadyExists => Err(error),
        _ => Ok(()),
    }
}

/// The Mac's text of a conflict, when it is kept and still holds what its hash says.
pub(crate) fn mac_text(root: &Path, mac_hash: &str) -> Option<Vec<u8>> {
    if !crate::sync::is_hash(mac_hash) {
        return None;
    }
    let space = Directory::open(root).ok()?;
    let bytes = space.read(&Path::new(HELD).join(mac_hash)).ok()?;
    (hash(&bytes) == mac_hash).then_some(bytes)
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
    let mut found: Vec<Manifest> = manifests(&space)
        .into_iter()
        .filter(|manifest| manifest.files.iter().any(|entry| entry.path == path))
        .collect();
    found.sort_by(|a, b| (b.at, b.seq, &b.id).cmp(&(a.at, a.seq, &a.id)));
    Some(
        found
            .into_iter()
            .map(|manifest| Version {
                id: manifest.id,
                at: manifest.at,
                automatic: manifest.automatic,
                subject: manifest.name,
            })
            .collect(),
    )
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

/// The size of a file as a snapshot holds it; none when the snapshot has no such file.
pub(crate) fn size_of(root: &Path, id: &str, file: &Path) -> Option<u64> {
    if !plain_id(id) {
        return None;
    }
    let held = Path::new(VERSIONS).join(id).join("files");
    let space = Directory::open(root).ok()?;
    let file = space.open_regular(&held.join(within(root, file)?)).ok()?;
    Some(file.metadata().ok()?.len())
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

/// Writes the files of a snapshot under its folder, leaving alone one that is there already.
fn write_snapshot_files(
    space: &Directory,
    folder: &Path,
    files: &[(String, Option<Vec<u8>>)],
) -> io::Result<()> {
    for (path, bytes) in files {
        let Some(bytes) = bytes else { continue };
        let relative = folder.join("files").join(path);
        refuse_escape(&relative)?;
        let parent = space.parent_of(&relative, true)?;
        let leaf = relative.file_name().ok_or_else(|| failed("no file name"))?;
        match create_new(parent.as_fd(), Path::new(leaf), bytes) {
            Err(error) if error.kind() != io::ErrorKind::AlreadyExists => return Err(error),
            _ => {}
        }
    }
    Ok(())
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
    let entries: Vec<Entry> = files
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
    write_snapshot_files(space, &folder, files)?;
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
