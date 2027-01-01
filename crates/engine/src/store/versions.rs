//! The versions of an author space: what the engine records, what it lists and what it reads back.
//!
//! Versions use a private index built from one parent and the store's saved bytes. Git never runs
//! the author's filters. The real index is refreshed only for entries that still match the parent.

#[cfg(test)]
mod branch_tests;
mod chosen;
pub(super) mod cloud;
pub(super) mod files;
mod index_lock;
pub(super) mod ledger;
mod listing;
mod named;
pub(super) mod phone;
mod snapshot;

pub(crate) use chosen::{holds_once, record_files, record_together, record_with};
#[cfg(test)]
pub(crate) use index_lock::cut_a_version;
pub(crate) use index_lock::recover as recover_history;
pub(crate) use listing::{Version, bytes_of, list};
pub(crate) use named::{close_saved, record_close};
pub(crate) use snapshot::{is_snapshot, record_snapshot};

use std::borrow::Cow;
use std::collections::BTreeMap;
use std::fs;
use std::io::{self, Write};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::time::Duration;

use index_lock::{IndexLock, Scratch, in_turn};

use super::git::{Git, Identity, Writing, identity};
use super::version_names::AUTOMATIC;
use super::{ScratchCopy, Stamp, WriteError, hash};
use crate::base::trouble_log::Heeded;
use crate::store::device;

#[cfg(debug_assertions)]
use std::sync::OnceLock;

/// The pause without typing after which what the author saved is grouped into a version.
pub(crate) const PAUSE: Duration = Duration::from_secs(5 * 60);

/// What became of the files that were waiting for a version.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Outcome {
    /// A version was recorded, and this is its identifier.
    Recorded(String),
    /// There was nothing to record.
    Nothing,
    /// Git refused. The files are still waiting.
    Failed,
}

/// The pause the engine waits before it records a version: always the constant in the installed app.
#[cfg(not(debug_assertions))]
pub(crate) fn pause() -> Duration {
    PAUSE
}

/// The pause a debug build was told to wait with `VIVARIUM_DEBUG_VERSION_PAUSE_MS`, in milliseconds, so
/// that the checks do not take five minutes. The installed app has no such setting.
#[cfg(debug_assertions)]
pub(crate) fn pause() -> Duration {
    static FIXED: OnceLock<Duration> = OnceLock::new();
    *FIXED.get_or_init(|| {
        std::env::var("VIVARIUM_DEBUG_VERSION_PAUSE_MS")
            .ok()
            .and_then(|text| text.parse().ok())
            .map(Duration::from_millis)
            .unwrap_or(PAUSE)
    })
}

#[cfg(test)]
fn keeps(root: &Path) -> bool {
    Git::new(root).keeps()
}

/// An exact snapshot of a successful store write, independent of later working-tree changes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct SavedFile {
    pub(crate) path: PathBuf,
    bytes: Vec<u8>,
    mode: &'static str,
    /// What was checked out when the bytes were saved.
    on: CheckedOut,
}

/// What the repository had checked out when some bytes were saved.
#[derive(Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum CheckedOut {
    /// Nobody looked: the bytes go where HEAD is when they are recorded.
    #[default]
    Unknown,
    /// A detached HEAD.
    Detached,
    /// The branch, as its full ref name.
    Branch(String),
}

impl CheckedOut {
    /// What the repository of the space has checked out now, read from its HEAD file without running git.
    /// Unknown when there is no repository at the space or its HEAD says nothing readable.
    pub(crate) fn of(file: &Path) -> Self {
        let Some(head) = file
            .ancestors()
            .skip(1)
            .map(|dir| dir.join(".git"))
            .find(|git| git.is_dir())
            .and_then(|git| fs::read(git.join("HEAD")).ok())
        else {
            return Self::Unknown;
        };
        let head = String::from_utf8_lossy(&head);
        let head = head.trim();
        match head.strip_prefix("ref:").map(str::trim) {
            // A repository of another ref format says nothing readable here.
            Some(reference) if reference.ends_with("/.invalid") => Self::Unknown,
            Some(reference) if reference.starts_with("refs/heads/") => {
                Self::Branch(reference.to_owned())
            }
            Some(_) => Self::Unknown,
            None if head.len() >= 40 && head.chars().all(|c| c.is_ascii_hexdigit()) => {
                Self::Detached
            }
            None => Self::Unknown,
        }
    }

    fn is_here(&self, head: &Head) -> bool {
        match self {
            Self::Unknown => true,
            Self::Detached => head.branch.is_none(),
            Self::Branch(branch) => head.branch.as_deref() == Some(branch),
        }
    }
}

impl SavedFile {
    /// What it holds, or none when it is gone.
    pub(super) fn held(&self) -> Option<&[u8]> {
        (self.mode != "0").then_some(self.bytes.as_slice())
    }

    pub(super) fn digest(&self) -> [u8; 32] {
        super::integrity::digest(&self.bytes)
    }

    pub(crate) fn removed(path: &Path) -> Self {
        Self {
            path: path.to_owned(),
            bytes: Vec::new(),
            mode: "0",
            on: CheckedOut::Unknown,
        }
    }

    fn is_removal(&self) -> bool {
        self.mode == "0"
    }

    pub(crate) fn new(path: &Path, bytes: Vec<u8>) -> Self {
        Self {
            path: path.to_path_buf(),
            bytes,
            mode: if executable(path) { "100755" } else { "100644" },
            on: CheckedOut::Unknown,
        }
    }

    /// The same bytes, saved while `on` was checked out.
    pub(crate) fn saved_on(mut self, on: CheckedOut) -> Self {
        self.on = on;
        self
    }

    pub(crate) fn checked_out(&self) -> &CheckedOut {
        &self.on
    }
}

/// Records one automatic version from the store's saved bytes.
pub(crate) fn record(root: &Path, files: &[SavedFile], expected: bool) -> Outcome {
    record_batch(root, files, expected).0
}

/// Records the saved bytes, each on the branch that was checked out when it was saved, and says whether
/// some could not be recorded on theirs without risk (the branch is gone, or another work tree has it
/// checked out) and were left out of the versions.
pub(crate) fn record_batch(root: &Path, files: &[SavedFile], expected: bool) -> (Outcome, bool) {
    let settings_path = root.join(super::review::SPACE_SETTINGS);
    // Both instances must see the latest saved settings while deciding whether to publish a
    // queued snapshot. Formatting does not supersede a save. The lock stays held through HEAD's advance.
    let settings = match files
        .iter()
        .any(|file| file.path == settings_path)
        .then(|| super::review::space_settings(root))
        .transpose()
    {
        Ok(settings) => settings,
        Err(_) => return (Outcome::Failed, false),
    };
    let git = Git::new(root);
    let files: Vec<_> = files
        .iter()
        .filter(|file| !named::unversioned_publication(root, file))
        .filter_map(|file| Some((inside(root, &file.path)?, file)))
        .filter(|(path, file)| named::recorded_by_itself(root, &git, path, file))
        .filter(|(path, file)| {
            path != super::review::SPACE_SETTINGS
                || settings
                    .as_ref()
                    .is_some_and(|(_, sidecar)| sidecar.holds_json(&file.bytes))
        })
        .collect();
    if files.is_empty() {
        return (Outcome::Nothing, false);
    }
    if !git.keeps() {
        let outcome = if expected || git.unavailable() {
            Outcome::Failed
        } else {
            Outcome::Nothing
        };
        return (outcome, false);
    }
    let Some(seen) = Head::read(&git) else {
        return (Outcome::Failed, false);
    };
    let (here, away): (Vec<_>, Vec<_>) = files
        .into_iter()
        .partition(|(_, file)| file.on.is_here(&seen));
    let outcome = record_here(&git, &seen, &here);
    record_away_groups(&git, outcome, away)
}

/// Records what was saved on other branches than the one checked out, each group on its own branch, and
/// joins what became of them with `outcome`, that of the files of the branch checked out.
fn record_away_groups(
    git: &Git,
    mut outcome: Outcome,
    away: Vec<(String, &SavedFile)>,
) -> (Outcome, bool) {
    let mut left_out = false;
    let mut by_branch: BTreeMap<&CheckedOut, Vec<(String, &SavedFile)>> = BTreeMap::new();
    for (path, file) in away {
        by_branch.entry(&file.on).or_default().push((path, file));
    }
    for (on, files) in by_branch {
        outcome = match (outcome, record_away(git, on, &files)) {
            (Outcome::Failed, _) | (_, Away::Failed) => Outcome::Failed,
            (Outcome::Nothing, Away::Recorded(id)) => Outcome::Recorded(id),
            (kept, Away::LeftOut) => {
                left_out = true;
                kept
            }
            (kept, _) => kept,
        };
    }
    (outcome, left_out)
}

/// The saved files that belong to the branch checked out now.
fn record_here(git: &Git, seen: &Head, files: &[(String, &SavedFile)]) -> Outcome {
    if files.is_empty() {
        return Outcome::Nothing;
    }
    let Some(lock) = IndexLock::new(git) else {
        return Outcome::Failed;
    };
    prepare(git, files, None)
        // The author may have switched branch since the files were sorted: they wait for another pause.
        .map(|version| version.filter(|version| version.head.branch == seen.branch))
        .map(|version| version.map_or(Outcome::Nothing, |version| version.finish(git, lock)))
        .unwrap_or(Outcome::Failed)
}

/// What became of bytes saved on a branch that is not the one checked out now.
enum Away {
    Recorded(String),
    Nothing,
    Failed,
    /// They cannot be recorded on their branch without risk, and are recorded nowhere.
    LeftOut,
}

/// Records bytes saved on `on` by writing the tree and the commit straight to that branch's ref, without
/// checking it out: the branch the author has checked out, her index and her work tree are never touched.
/// Whoever else drives the repository meanwhile wins: the ref moves only from the commit the version was
/// built on.
fn record_away(git: &Git, on: &CheckedOut, files: &[(String, &SavedFile)]) -> Away {
    let CheckedOut::Branch(branch) = on else {
        // Saved on a detached HEAD that is not detached now: no branch to put it on.
        return Away::LeftOut;
    };
    let parent = match away_parent(git, branch) {
        Ok(parent) => parent,
        Err(away) => return away,
    };
    let Some(scratch) = Scratch::new(git) else {
        return Away::Failed;
    };
    let index = scratch.index();
    let Some(changes) = stage_saved(git, &index, Some(&parent), files) else {
        return Away::Failed;
    };
    if changes.is_empty() {
        return Away::Nothing;
    }
    let version = tree_of(git, &index)
        .and_then(|tree| commit(git, &tree, Some(&parent), AUTOMATIC, None, None));
    let Some(version) = version else {
        return Away::Failed;
    };
    let moved = git.advance(branch, &version, &parent, || {
        git.idle()
            && Head::read(git).is_some_and(|head| head.branch.as_deref() != Some(branch.as_str()))
    });
    moved.map_or(Away::Failed, |()| Away::Recorded(version))
}

/// The commit `branch` is at, when it is safe to record on it without checking it out: nothing of the
/// author's is half done, no other work tree of the repository has the branch checked out under its own
/// index, and the branch is still there.
fn away_parent(git: &Git, branch: &str) -> Result<String, Away> {
    if !git.idle() {
        return Err(Away::Failed);
    }
    let linked =
        fs::read_dir(git.dir().join("worktrees")).is_ok_and(|mut dir| dir.next().is_some());
    if linked {
        return Err(Away::LeftOut);
    }
    git.read(&["rev-parse", "--verify", "--quiet", branch], &[])
        .map(text)
        .ok_or_else(|| {
            if git.missing_ref(branch) {
                Away::LeftOut
            } else {
                Away::Failed
            }
        })
}

/// A recovery whose versions are recorded and whose file still holds what it held: putting it there runs no git.
pub(crate) struct Recovery {
    pub(super) space: PathBuf,
    copy: ScratchCopy<'static>,
    pub(super) path: PathBuf,
    pub(super) selected: Vec<u8>,
    /// The hash of the bytes the file was recovered from.
    base: String,
    /// Whether the version holds what the file holds already, and nothing is to be written.
    unchanged: bool,
}

impl Recovery {
    pub(super) fn put(self) -> Result<Stamp, WriteError> {
        if self.unchanged {
            super::still_holds(rustix::fs::CWD, &self.path, &self.base)?;
            return Ok(Stamp::of(&self.path)?);
        }
        self.copy.replace(&self.path, &self.base)
    }
}

impl super::Store {
    /// Puts the recovered bytes in their file, only over the bytes they were recovered from.
    pub(crate) fn put_back(&mut self, recovery: Recovery) -> Result<Stamp, WriteError> {
        let proof = self.review_write(&recovery.path);
        let restored = SavedFile::new(&recovery.path, recovery.selected.clone());
        let stamp = super::side::put_back(recovery)?;
        self.remember_write(restored, proof);
        Ok(stamp)
    }
}

/// Checkpoints the current bytes and publishes the recovery, before the manuscript is replaced.
pub(super) fn recover(
    root: &Path,
    current: SavedFile,
    selected: Vec<u8>,
) -> Result<Recovery, WriteError> {
    let path = recoverable(root, &current)?;
    let git = Git::new(root);
    let base = hash(&current.bytes);
    // A folder that will not take the bytes refuses before any version says they are back.
    let copy = ScratchCopy::new(rustix::fs::CWD, &current.path, &selected)?;
    if record(root, std::slice::from_ref(&current), true) == Outcome::Failed {
        return Err(version_refused());
    }
    let restored = SavedFile {
        bytes: selected,
        path: current.path.clone(),
        mode: current.mode,
        on: CheckedOut::Unknown,
    };
    if !publish_recovery(&git, path, &restored, &current.bytes) {
        return Err(version_refused());
    }
    Ok(Recovery {
        space: root.to_path_buf(),
        copy,
        unchanged: current.bytes == restored.bytes,
        path: current.path,
        selected: restored.bytes,
        base,
    })
}

/// The file's path in the space when its bytes may be put back: it is no part of a close under way and
/// no publication waiting for its version, and it still holds the bytes it is recovered from.
fn recoverable(root: &Path, current: &SavedFile) -> Result<String, WriteError> {
    if named::branch_has_close(root, &current.path) != Some(false)
        || named::unversioned_publication(root, current)
    {
        return Err(version_refused());
    }
    let path = inside(root, &current.path).ok_or_else(version_refused)?;
    super::still_holds(rustix::fs::CWD, &current.path, &hash(&current.bytes))?;
    Ok(path)
}

fn publish_recovery(git: &Git, path: String, restored: &SavedFile, draft: &[u8]) -> bool {
    let Some(lock) = IndexLock::new(git) else {
        return false;
    };
    let Some(version) = prepare(git, &[(path.clone(), restored)], Some(&path)).flatten() else {
        return false;
    };
    // The author may have moved HEAD since the checkpoint. Only recover onto a parent
    // that actually holds the current text.
    let held = version
        .head
        .oid
        .as_ref()
        .and_then(|id| git.read(&["cat-file", "blob", &format!("{id}:./{path}")], &[]));
    held.as_deref() == Some(draft) && version.finish(git, lock).is_recorded()
}

pub(super) fn version_refused() -> WriteError {
    io::Error::other("the automatic version could not be recorded").into()
}

#[derive(Debug, PartialEq, Eq)]
struct Head {
    branch: Option<String>,
    oid: Option<String>,
}

impl Head {
    fn read(git: &Git) -> Option<Self> {
        let branch = git
            .read(&["symbolic-ref", "--quiet", "HEAD"], &[])
            .map(text);
        let reference = branch.as_deref().unwrap_or("HEAD");
        let oid = git
            .read(&["rev-parse", "--verify", "--quiet", reference], &[])
            .map(text);
        if oid.is_none() && !git.missing_ref(reference) {
            return None;
        }
        Some(Self { branch, oid })
    }
}

/// A version ready to publish, with the parent it was built from.
struct Prepared {
    head: Head,
    id: String,
    changes: Vec<Change>,
    scratch: Scratch,
}

impl Prepared {
    fn finish(self, git: &Git, lock: IndexLock) -> Outcome {
        self.publish(git, lock, |_| {}, false)
            .map_or(Outcome::Failed, Outcome::Recorded)
    }

    fn publish(
        self,
        git: &Git,
        mut lock: IndexLock,
        checkpoint: impl Fn(&str),
        named: bool,
    ) -> Option<String> {
        if Head::read(git)? != self.head || !git.idle() {
            return None;
        }
        let feed = refresh_index(git, &self, &mut lock, named)?;
        checkpoint("before");
        advance(git, &self.id, &self.head)?;
        checkpoint("after");
        // The version is in its branch by now. An index that cannot be put in place is not a failed
        // version: git is asked to bring the same entries into the author's own index, which keeps
        // whatever she staged; and when it cannot either, the next version brings the index along.
        if !feed.is_empty() && lock.install().is_err() {
            drop(lock);
            update_index(git, &git.dir().join("index"), &feed, false)
                .noted("versions", "index-not-updated");
        }
        Some(self.id)
    }
}

fn prepare(
    git: &Git,
    files: &[(String, &SavedFile)],
    recovery: Option<&str>,
) -> Option<Option<Prepared>> {
    if !git.idle() {
        return None;
    }
    let head = Head::read(git)?;
    let scratch = Scratch::new(git)?;
    let index = scratch.index();
    let changes = stage_saved(git, &index, head.oid.as_deref(), files)?;
    if changes.is_empty() && recovery.is_none() {
        return Some(None);
    }
    let marker = recovery
        .filter(|path| !changes.iter().any(|change| change.path == path.as_bytes()))
        .map(recovery_marker);
    let tree = tree_of(git, &index)?;
    let id = commit(
        git,
        &tree,
        head.oid.as_deref(),
        AUTOMATIC,
        marker.as_deref(),
        None,
    )?;
    Some(Some(Prepared {
        head,
        id,
        changes,
        scratch,
    }))
}

fn stage_saved(
    git: &Git,
    index: &Path,
    parent: Option<&str>,
    files: &[(String, &SavedFile)],
) -> Option<Vec<Change>> {
    let mut parents = base_tree(git, index, parent)?;
    let projected = automatic_files(git, files, &parents)?;
    let files = projected.iter().map(|(path, file)| (*path, file.as_ref()));
    let mut changes = changes_of(git, files, &mut parents, false)?;
    changes.extend(parents.into_iter().filter_map(|(path, entry)| {
        own_path(&path).then_some(Change {
            path,
            entry: None,
            before: Some(entry),
        })
    }));
    stage_changes(git, index, &changes)?;
    Some(changes)
}

fn automatic_files<'a>(
    git: &Git,
    files: &'a [(String, &'a SavedFile)],
    parents: &BTreeMap<Vec<u8>, Entry>,
) -> Option<Vec<(&'a str, Cow<'a, SavedFile>)>> {
    let mut projected = Vec::new();
    for (path, file) in files {
        if !Path::new(path).ends_with(super::decisions::LOG) {
            projected.push((path.as_str(), Cow::Borrowed(*file)));
            continue;
        }
        let parent = parents.get(path.as_bytes());
        let base = named::blob(git, parent)?;
        let bytes = super::decisions::version_bytes(&base, &file.bytes, |entry| entry.is_none());
        if !bytes.is_empty() || parent.is_some() {
            projected.push((
                path.as_str(),
                Cow::Owned(SavedFile {
                    bytes,
                    ..(*file).clone()
                }),
            ));
        }
    }
    Some(projected)
}

fn stage_changes(git: &Git, index: &Path, changes: &[Change]) -> Option<()> {
    let mut feed = Vec::new();
    for change in changes {
        change.append_to(&mut feed)?;
    }
    if !feed.is_empty() {
        update_index(git, index, &feed, true)?;
    }
    Some(())
}

/// Fills the private index from the captured parent and reads its entries.
fn base_tree(git: &Git, index: &Path, parent: Option<&str>) -> Option<BTreeMap<Vec<u8>, Entry>> {
    let writing = Writing {
        index: Some(index),
        ..Writing::default()
    };
    git.write(
        &[
            "-c",
            "core.splitIndex=false",
            "read-tree",
            "--no-sparse-checkout",
            parent.unwrap_or("--empty"),
        ],
        &[],
        writing,
    )?;
    let listing = git.write(&["ls-files", "--stage", "-z"], &[], writing)?;
    Some(
        index_entries(&listing)
            .map(|(path, entry)| (path.to_vec(), entry))
            .collect(),
    )
}

fn changes_of<'a>(
    git: &Git,
    saved: impl IntoIterator<Item = (&'a str, &'a SavedFile)>,
    before: &mut BTreeMap<Vec<u8>, Entry>,
    include_unchanged: bool,
) -> Option<Vec<Change>> {
    let mut changes = Vec::new();
    for (path, file) in saved {
        let path = path.as_bytes();
        // --index-info can replace a conflicting directory or file even without --replace.
        if directory_conflict(before, path) {
            return None;
        }
        let entry = saved_entry(git, file)?;
        let was = match &entry {
            Some(entry) => before.insert(path.to_vec(), entry.clone()),
            None => before.remove(path),
        };
        if include_unchanged || entry != was {
            changes.push(Change {
                path: path.to_vec(),
                entry,
                before: was,
            });
        }
    }
    Some(changes)
}

fn saved_entry(git: &Git, file: &SavedFile) -> Option<Option<Entry>> {
    if file.mode == "0" {
        return Some(None);
    }
    let hashing = Writing {
        input: Some(&file.bytes),
        ..Writing::default()
    };
    let blob = text(git.write(
        &["hash-object", "-w", "--no-filters", "--stdin"],
        &[],
        hashing,
    )?);
    Some(Some(Entry::new(file.mode, blob)))
}

fn update_index(git: &Git, index: &Path, feed: &[u8], private_tree: bool) -> Option<()> {
    let writing = Writing {
        index: Some(index),
        input: Some(feed),
        ..Writing::default()
    };
    let args = [
        "-c",
        "core.splitIndex=false",
        "update-index",
        "-z",
        "--index-info",
    ];
    let args = if private_tree { &args[..] } else { &args[2..] };
    git.write(args, &[], writing)?;
    Some(())
}

fn tree_of(git: &Git, index: &Path) -> Option<String> {
    let writing = Writing {
        index: Some(index),
        ..Writing::default()
    };
    git.write(&["write-tree"], &[], writing).map(text)
}

fn commit(
    git: &Git,
    tree: &str,
    parent: Option<&str>,
    subject: &str,
    marker: Option<&str>,
    date: Option<&str>,
) -> Option<String> {
    let who = identity(git, own_identity());
    let mut args = vec!["commit-tree", tree];
    if let Some(parent) = parent {
        args.extend(["-p", parent]);
    }
    args.extend(["-m", subject]);
    if let Some(marker) = marker {
        args.extend(["-m", marker]);
    }
    let device = device::trailer(git.root(), None);
    if let Some(device) = &device {
        args.extend(["-m", device]);
    }
    let writing = Writing {
        identity: Some(&who),
        date,
        ..Writing::default()
    };
    git.write(&args, &[], writing).map(text)
}

fn recovery_marker(path: &str) -> String {
    format!("Vivarium-Recovery: {}", hash(path.as_bytes()))
}

/// Advances the original branch, or HEAD itself if detached, from the parent used for the tree.
fn advance(git: &Git, version: &str, head: &Head) -> Option<()> {
    let reference = head.branch.as_deref().unwrap_or("HEAD");
    let old = head.oid.clone().or_else(|| null_oid(git))?;
    git.advance(reference, version, &old, || {
        Head::read(git).as_ref() == Some(head) && git.idle()
    })
}

fn null_oid(git: &Git) -> Option<String> {
    let format = text(git.read(&["rev-parse", "--show-object-format"], &[])?);
    let digits = if format == "sha256" { 64 } else { 40 };
    Some("0".repeat(digits))
}

/// Prepares and flushes the updated index before the ref can move. What it feeds to git to bring the
/// version's entries into the author's index; nothing when there is nothing to bring.
fn refresh_index(
    git: &Git,
    version: &Prepared,
    lock: &mut IndexLock,
    named: bool,
) -> Option<Vec<u8>> {
    if version.changes.is_empty() {
        return Some(Vec::new());
    }
    let copy = version.scratch.index();
    lock.copy_index(&copy).ok()?;
    let feed = index_updates(git, &copy, &version.changes, named)?;
    if feed.is_empty() {
        return Some(feed);
    }
    update_index(git, &copy, &feed, false)?;
    lock.fill(&copy).ok()?;
    Some(feed)
}

fn index_updates(git: &Git, index: &Path, changes: &[Change], named: bool) -> Option<Vec<u8>> {
    let reading = Writing {
        index: Some(index),
        ..Writing::default()
    };
    let listing = git.write(&["ls-files", "--stage", "--debug", "-z"], &[], reading)?;
    let staged = staged_entries(&listing)?;
    let mut feed = Vec::new();
    for change in changes {
        let path = change.path.as_slice();
        let own = staged.get(path);
        let entry = own.map(|(entry, _)| entry);
        // An automatic version leaves what the author staged alone. A named one (a close, a snapshot)
        // makes the index agree with what it recorded: the sealed scenario close-8 asks for it.
        if entry == change.entry.as_ref() || (!named && entry != change.before.as_ref()) {
            continue;
        }
        // Leaving an unchanged entry behind would stage a reversal of this version.
        if own.is_some_and(|(_, flags)| *flags != 0) || directory_conflict(&staged, path) {
            return None;
        }
        change.append_to(&mut feed)?;
    }
    Some(feed)
}

fn directory_conflict<T>(staged: &BTreeMap<Vec<u8>, T>, path: &[u8]) -> bool {
    if path
        .iter()
        .enumerate()
        .any(|(i, byte)| *byte == b'/' && staged.contains_key(&path[..i]))
    {
        return true;
    }
    let mut prefix = path.to_vec();
    prefix.push(b'/');
    staged
        .range(prefix.clone()..)
        .next()
        .is_some_and(|(entry, _)| entry.starts_with(&prefix))
}

/// The identity of a version when the author's git configuration names nobody.
fn own_identity() -> Identity {
    Identity {
        name: "Vivarium".to_owned(),
        email: "vivarium@localhost".to_owned(),
    }
}

/// What git printed, as text; a line of it with nothing around it.
fn text(out: Vec<u8>) -> String {
    String::from_utf8_lossy(&out).trim().to_owned()
}

/// What git printed, as text.
fn owned(out: Vec<u8>) -> String {
    String::from_utf8_lossy(&out).into_owned()
}

/// One file of a tree.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Entry {
    mode: String,
    blob: String,
    stage: u8,
}

impl Entry {
    fn new(mode: &str, blob: String) -> Self {
        Entry {
            mode: mode.to_owned(),
            blob,
            stage: 0,
        }
    }
}

/// Index entries are NUL-delimited and paths stay in their original bytes.
fn index_entries(listing: &[u8]) -> impl Iterator<Item = (&[u8], Entry)> {
    listing.split(|byte| *byte == 0).filter_map(index_entry)
}

fn index_entry(line: &[u8]) -> Option<(&[u8], Entry)> {
    let tab = line.iter().position(|byte| *byte == b'\t')?;
    let (header, path) = line.split_at(tab);
    let mut fields = std::str::from_utf8(header).ok()?.split(' ');
    let mode = fields.next()?;
    let blob = fields.next()?;
    let stage = fields.next()?.parse().ok()?;
    let entry = Entry {
        stage,
        ..Entry::new(mode, blob.to_owned())
    };
    Some((&path[1..], entry))
}

/// The five debug lines follow each NUL-terminated entry, including for paths with tabs,
/// newlines or non-UTF-8 bytes. Where a path is unmerged each of its entries has a nonzero stage.
fn staged_entries(mut listing: &[u8]) -> Option<BTreeMap<Vec<u8>, (Entry, u32)>> {
    let mut staged = BTreeMap::new();
    while !listing.is_empty() {
        let mut fields = listing.splitn(2, |byte| *byte == 0);
        let (path, entry) = index_entry(fields.next()?)?;
        let (flags, rest) = debug_flags(fields.next()?)?;
        staged.insert(path.to_vec(), (entry, flags));
        listing = rest;
    }
    Some(staged)
}

fn debug_flags(input: &[u8]) -> Option<(u32, &[u8])> {
    let mut debug = input.splitn(6, |byte| *byte == b'\n');
    let last = std::str::from_utf8(debug.nth(4)?).ok()?;
    let flags = u32::from_str_radix(last.split_once("\tflags: ")?.1, 16).ok()?;
    Some((flags, debug.next()?))
}

/// A file the new version holds differently from the last one.
struct Change {
    path: Vec<u8>,
    entry: Option<Entry>,
    before: Option<Entry>,
}

impl Change {
    fn append_to(&self, feed: &mut Vec<u8>) -> Option<()> {
        let entry = self.entry.as_ref().or(self.before.as_ref())?;
        let mode = if self.entry.is_some() {
            &entry.mode
        } else {
            "0"
        };
        write!(feed, "{mode} {}\t", entry.blob).ok()?;
        feed.extend(&self.path);
        feed.push(0);
        Some(())
    }
}

fn inside(root: &Path, file: &Path) -> Option<String> {
    let relative = file.strip_prefix(root).ok()?.to_str()?;
    (!relative.is_empty() && !own_path(relative.as_bytes())).then(|| relative.to_owned())
}

/// Whether the path is one no version holds: git's own folder, or what Vivarium can rebuild under
/// `.vivarium/` (the index and its journal, locks and temporary review journals).
/// The author's data there (the decision log, the comments in `leaves/`, the conversations, the
/// settings and a close in progress) belongs in versions like any other file of the work.
fn own_path(relative: &[u8]) -> bool {
    let parts: Vec<&[u8]> = relative.split(|byte| *byte == b'/').collect();
    if parts.iter().any(|component| *component == b".git") {
        return true;
    }
    let Some(at) = parts
        .iter()
        .position(|component| *component == b".vivarium")
    else {
        return false;
    };
    let rest = &parts[at + 1..];
    match rest.first() {
        Some(first) => {
            first.starts_with(b"index.sqlite")
                || *first == b"tmp"
                // The phone's own folder is its device state; the Mac never records it.
                || *first == b"phone"
                || *first == b"migration"
                || *first == b"comment-decisions"
                || first.ends_with(b".lock")
        }
        None => true,
    }
}

fn executable(file: &Path) -> bool {
    fs::metadata(file).is_ok_and(|meta| meta.permissions().mode() & 0o111 != 0)
}

/// Whether `id` names an object of the repository: hexadecimal, as git writes it.
fn is_object_id(id: &str) -> bool {
    (40..=64).contains(&id.len()) && id.chars().all(|c| c.is_ascii_hexdigit())
}

impl Outcome {
    /// Whether a version was recorded.
    pub(crate) fn is_recorded(&self) -> bool {
        matches!(self, Outcome::Recorded(_))
    }
}

#[cfg(test)]
mod tests;
