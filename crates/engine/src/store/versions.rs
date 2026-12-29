//! The versions of an author space: what the engine records, what it lists and what it reads back.
//!
//! Versions use a private index built from one parent and the store's saved bytes. Git never runs
//! the author's filters. The real index is refreshed only for entries that still match the parent.

#[cfg(test)]
mod branch_tests;
mod chosen;
pub(super) mod cloud;
pub(super) mod files;
pub(super) mod ledger;
mod named;
pub(super) mod phone;
mod snapshot;
pub(crate) use chosen::{
    PREFIX as NAMED_PREFIX, holds_once, record_files, record_together, record_with,
};
pub(crate) use named::{close_saved, record_close};
pub(crate) use snapshot::{is_snapshot, record_snapshot};

use crate::trouble_log::Heeded;
use std::borrow::Cow;
use std::collections::BTreeMap;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Duration;

#[cfg(debug_assertions)]
use std::sync::OnceLock;

use super::git::{Git, Identity, Writing, identity};
use super::{ScratchCopy, Stamp, WriteError, hash};

/// The name of a version Vivarium records by itself.
pub(crate) const AUTOMATIC: &str = "Automática";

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

/// A version that changed a file of the space.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Version {
    pub(crate) id: String,
    /// When it was made, in seconds since 1970.
    pub(crate) at: u32,
    /// Its name: the first line of its message.
    pub(crate) subject: String,
    /// Whether Vivarium recorded it by itself.
    pub(crate) automatic: bool,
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

/// The versions that changed `file`, a path inside the space, newest first; none when git refused. A
/// space that keeps no versions has none to list, which is no refusal.
pub(crate) fn list(root: &Path, file: &Path) -> Option<Vec<Version>> {
    let git = Git::new(root);
    if git.unavailable() {
        return None;
    }
    if !git.keeps() {
        return Some(Vec::new());
    }
    let path = inside(root, file)?;
    let Some(head) = Head::read(&git)?.oid else {
        return Some(Vec::new());
    };
    let args = [
        "log",
        "-z",
        "--no-show-signature",
        "--format=%H%x00%ct%x00%s",
        &head,
    ];
    let mut versions = log_versions(&git, &args, &[&path])?;
    // A recovery can leave the file identical to its parent. A path-limited log omits that version.
    // A version the author named is listed for the branch even when it holds the bytes of the one before.
    let recovered = format!("--grep=^{}$", recovery_marker(&path));
    let named = format!("--grep=^{}$", chosen::marker(&path));
    let extra = log_versions(
        &git,
        &[
            "log",
            "-z",
            "--no-show-signature",
            "--format=%H%x00%ct%x00%s",
            &recovered,
            &named,
            &head,
        ],
        &[],
    )?;
    if !extra.is_empty() {
        versions = in_history_order(&git, &head, versions, extra)?;
    }
    Some(versions)
}

fn log_versions(git: &Git, args: &[&str], paths: &[&str]) -> Option<Vec<Version>> {
    let output = owned(git.read(args, paths)?);
    let mut fields = output.split_terminator('\0');
    let mut versions = Vec::new();
    while let (Some(id), Some(at), Some(subject)) = (fields.next(), fields.next(), fields.next()) {
        versions.push(version_of(id, at, subject)?);
    }
    Some(versions)
}

fn in_history_order(
    git: &Git,
    head: &str,
    changed: Vec<Version>,
    recovered: Vec<Version>,
) -> Option<Vec<Version>> {
    let mut by_id: BTreeMap<_, _> = changed
        .into_iter()
        .chain(recovered)
        .map(|version| (version.id.clone(), version))
        .collect();
    let order = git.read(
        &["log", "-z", "--no-show-signature", "--format=%H", head],
        &[],
    )?;
    Some(
        owned(order)
            .split_terminator('\0')
            .filter_map(|id| by_id.remove(id))
            .collect(),
    )
}

/// The bytes version `id` saved at `file`, a path inside the space.
pub(crate) fn bytes_of(root: &Path, id: &str, file: &Path) -> Option<Vec<u8>> {
    if !is_object_id(id) {
        return None;
    }
    let path = inside(root, file)?;
    Git::new(root).read(&["cat-file", "blob", &format!("{id}:./{path}")], &[])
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

    pub(super) fn removed(path: &Path) -> Self {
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

/// Checkpoints the current bytes and publishes the recovery before replacing the manuscript.
pub(crate) fn recover(
    root: &Path,
    current: SavedFile,
    selected: Vec<u8>,
) -> Result<Stamp, WriteError> {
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
    if current.bytes == restored.bytes {
        super::still_holds(rustix::fs::CWD, &current.path, &base)?;
        return Ok(Stamp::of(&current.path)?);
    }
    copy.replace(&current.path, &base)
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

fn version_refused() -> WriteError {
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
    let device = crate::store::cloud::trailer(git.root(), None);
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

/// How many times the index is put in place before the failure is reported.
const INSTALL_TRIES: usize = 3;

/// How long a version the author asked for waits for the one being kept, and how often it looks.
const PATIENCE: std::time::Duration = std::time::Duration::from_secs(5);
const LOOK_AGAIN: std::time::Duration = std::time::Duration::from_millis(20);

/// Takes the lock when whoever has it lets go. An automatic version gives way instead and is kept
/// after the next pause, but what the author asked for has no next time.
fn in_turn(mut take: impl FnMut() -> Option<IndexLock>) -> Option<IndexLock> {
    let until = std::time::Instant::now() + PATIENCE;
    loop {
        let taken = take();
        if taken.is_some() || std::time::Instant::now() >= until {
            return taken;
        }
        std::thread::sleep(LOOK_AGAIN);
    }
}

struct IndexLock {
    path: PathBuf,
    index: PathBuf,
    file: Option<File>,
    owner: Option<PathBuf>,
}

impl IndexLock {
    fn new(git: &Git) -> Option<Self> {
        let path = git.dir().join("index.lock");
        let file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)
            .ok()?;
        Some(Self {
            path,
            index: git.dir().join("index"),
            file: Some(file),
            owner: None,
        })
    }

    /// The named close leaves a hard link proving which index.lock belongs to it after a crash.
    fn named(git: &Git, owner: PathBuf) -> Option<Self> {
        let path = git.dir().join("index.lock");
        let file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&owner)
            .ok()?;
        if fs::hard_link(&owner, &path).is_err() {
            let _ = fs::remove_file(owner);
            return None;
        }
        Some(Self {
            path,
            index: git.dir().join("index"),
            file: Some(file),
            owner: Some(owner),
        })
    }

    fn copy_index(&self, copy: &Path) -> io::Result<()> {
        fs::remove_file(copy)?;
        match fs::symlink_metadata(&self.index) {
            Ok(meta) if meta.is_file() => fs::copy(&self.index, copy).map(|_| ()),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
            _ => Err(io::Error::other("the author's index is not a regular file")),
        }
    }

    fn fill(&mut self, copy: &Path) -> io::Result<()> {
        let file = self
            .file
            .as_mut()
            .ok_or_else(|| io::Error::other("index lock closed"))?;
        let mut updated = File::open(copy)?;
        file.set_permissions(updated.metadata()?.permissions())?;
        io::copy(&mut updated, file)?;
        file.sync_all()
    }

    /// Puts the filled index in place. The version is in its branch by now, so a refusal is tried
    /// again before it is given up: an index left holding the old bytes would show the version as a
    /// change waiting to be undone. A refusal that lasts leaves the version recorded all the same.
    fn install(&mut self) -> io::Result<()> {
        let mut outcome = fs::rename(&self.path, &self.index);
        for _ in 1..INSTALL_TRIES {
            if outcome.is_ok() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(20));
            outcome = fs::rename(&self.path, &self.index);
        }
        outcome?;
        self.file = None;
        Ok(())
    }
}

impl Drop for IndexLock {
    fn drop(&mut self) {
        if self.file.take().is_some() {
            let _ = fs::remove_file(&self.path);
        }
        if let Some(owner) = self.owner.take() {
            let _ = fs::remove_file(owner);
        }
    }
}

struct Scratch(PathBuf);

impl Scratch {
    fn new(git: &Git) -> Option<Self> {
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let sequence = NEXT.fetch_add(1, Ordering::Relaxed);
        let path = git
            .dir()
            .join(format!("vivarium-index-{}-{sequence}", process::id()));
        fs::create_dir(&path).ok()?;
        Some(Self(path))
    }

    fn index(&self) -> PathBuf {
        self.0.join("index")
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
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

fn version_of(id: &str, at: &str, subject: &str) -> Option<Version> {
    Some(Version {
        id: id.to_owned(),
        at: at.parse().ok()?,
        automatic: subject == AUTOMATIC,
        subject: subject.to_owned(),
    })
}

impl Outcome {
    /// Whether a version was recorded.
    pub(crate) fn is_recorded(&self) -> bool {
        matches!(self, Outcome::Recorded(_))
    }
}

#[cfg(test)]
mod tests {
    use super::{
        AUTOMATIC, Entry, Git, IndexLock, Outcome, SavedFile, Version, bytes_of, index_entries,
        keeps, list, pause, prepare, record as record_snapshots, recover, version_of,
    };
    use std::fs;
    use std::os::unix::fs::PermissionsExt;
    use std::path::{Path, PathBuf};
    use std::process::Command;

    /// A test that fails on an error instead of on an assertion.
    type Tested = Result<(), Box<dyn std::error::Error>>;

    /// What git prints in a folder.
    fn ask_in(dir: &Path, args: &[&str]) -> Result<String, Box<dyn std::error::Error>> {
        let out = Command::new("git").args(args).current_dir(dir).output()?;
        assert!(
            out.status.success(),
            "git {args:?} refused: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        Ok(String::from_utf8(out.stdout)?)
    }

    /// An author space in a temporary folder, removed when the test ends.
    struct Space(PathBuf);

    impl Space {
        fn new(name: &str) -> Result<Self, Box<dyn std::error::Error>> {
            let root = std::env::temp_dir()
                .join(format!("vivarium-versions-{}-{name}", std::process::id()));
            let _ = fs::remove_dir_all(&root);
            fs::create_dir_all(&root)?;
            Ok(Space(root))
        }

        /// What git prints in the space.
        fn ask(&self, args: &[&str]) -> Result<String, Box<dyn std::error::Error>> {
            ask_in(&self.0, args)
        }

        fn run(&self, args: &[&str]) -> Tested {
            self.ask(args).map(|_: String| ())
        }

        /// Makes the space a repository whose every file is in a first version.
        fn with_repository(self) -> Result<Self, Box<dyn std::error::Error>> {
            self.write("vivarium.yml", "vivarium: 1\n")?;
            self.run(&["init", "-q"])?;
            self.run(&["add", "-A"])?;
            self.run(&[
                "-c",
                "user.name=Author",
                "-c",
                "user.email=author@example.invalid",
                "commit",
                "-q",
                "-m",
                "First",
            ])?;
            Ok(self)
        }

        fn write(&self, rel: &str, text: &str) -> Tested {
            let file = self.0.join(rel);
            if let Some(dir) = file.parent() {
                fs::create_dir_all(dir)?;
            }
            fs::write(file, text)?;
            Ok(())
        }

        fn file(&self, rel: &str) -> PathBuf {
            self.0.join(rel)
        }

        /// The names of the versions that changed `rel`, oldest first.
        fn history(&self, rel: &str) -> Result<Vec<String>, Box<dyn std::error::Error>> {
            let listing = self.ask(&["log", "--reverse", "--format=%s", "--", rel])?;
            Ok(listing.lines().map(str::to_owned).collect())
        }

        /// The name of the branch the space is on.
        fn branch(&self) -> Result<String, Box<dyn std::error::Error>> {
            Ok(self
                .ask(&["symbolic-ref", "--quiet", "--short", "HEAD"])?
                .trim()
                .to_owned())
        }
    }

    impl Drop for Space {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn record(root: &Path, paths: &[PathBuf]) -> Outcome {
        let saved: Result<Vec<_>, _> = paths
            .iter()
            .map(|path| fs::read(path).map(|bytes| SavedFile::new(path, bytes)))
            .collect();
        saved.map_or(Outcome::Failed, |files| {
            record_snapshots(root, &files, false)
        })
    }

    #[test]
    fn spelling_2_and_4_a_late_version_cannot_revert_shared_settings() -> Tested {
        use crate::store::review::SPACE_SETTINGS;

        let space = Space::new("shared-settings")?.with_repository()?;
        let root = &space.0;
        let older = queued_spelling_edit(root, "noray", false)?;
        let newer = queued_spelling_edit(root, "caleta", true)?;
        let head = recorded(record_snapshots(root, &newer, true))?;
        assert_eq!(record_snapshots(root, &older, true), Outcome::Nothing);
        assert_eq!(space.ask(&["rev-parse", "HEAD"])?.trim(), head);
        let latest = space.ask(&["show", &format!("HEAD:{SPACE_SETTINGS}")])?;
        assert_eq!(latest.as_bytes(), fs::read(space.file(SPACE_SETTINGS))?);
        let decoded: serde_json::Value = serde_json::from_str(&latest)?;
        assert_eq!(
            decoded["spelling"],
            serde_json::json!({"enabled": true, "words": ["noray", "caleta"]})
        );
        Ok(())
    }

    #[test]
    fn spelling_2_reformatting_settings_keeps_the_queued_dictionary_version() -> Tested {
        use crate::store::review::SPACE_SETTINGS;

        let space = Space::new("reformatted-settings")?.with_repository()?;
        let files = queued_spelling_edit(&space.0, "noray", true)?;
        let reformatted = "{\n  \"spelling\": {\"words\": [\"noray\"], \"enabled\": true}\n}\n";
        space.write(SPACE_SETTINGS, reformatted)?;

        recorded(record_snapshots(&space.0, &files, true))?;
        let latest = space.ask(&["show", &format!("HEAD:{SPACE_SETTINGS}")])?;
        assert_eq!(latest.as_bytes(), files[0].bytes);
        assert_eq!(fs::read_to_string(space.file(SPACE_SETTINGS))?, reformatted);
        Ok(())
    }

    fn queued_spelling_edit(
        root: &Path,
        word: &str,
        enabled: bool,
    ) -> Result<Vec<SavedFile>, Box<dyn std::error::Error>> {
        use crate::{
            SpellingEdit,
            language::settings,
            store::{Moment, Store},
        };

        let mut store = Store::default();
        settings(
            root,
            &mut store,
            Some(SpellingEdit::Add { word: word.into() }),
        )?;
        settings(root, &mut store, Some(SpellingEdit::Enable { enabled }))?;
        let (files, _) = store.take(Moment::Now).ok_or("missing queued settings")?;
        Ok(files)
    }

    #[test]
    fn spelling_2_interrupted_replacement_restores_settings_with_the_original_bytes() -> Tested {
        use crate::{
            language::settings,
            store::{Store, review::SPACE_SETTINGS},
        };

        let space = Space::new("aside-settings")?;
        let original = "{\"spelling\":{\"enabled\":false,\"words\":[\"noray\"]}}\n";
        space.write(".vivarium/.space.json.vivarium-old-123-1", original)?;
        let restored = settings(&space.0, &mut Store::default(), None)?;
        assert!(!restored.enabled);
        assert_eq!(restored.words, ["noray"]);
        assert_eq!(fs::read_to_string(space.file(SPACE_SETTINGS))?, original);
        Ok(())
    }

    /// The identifier of the version `outcome` recorded; fails the test when none was.
    fn recorded(outcome: Outcome) -> Result<String, Box<dyn std::error::Error>> {
        match outcome {
            Outcome::Recorded(id) => Ok(id),
            Outcome::Nothing => Err("nothing was recorded".into()),
            Outcome::Failed => Err("git refused the version".into()),
        }
    }

    /// The newest version that changed `rel`, when there is one.
    fn newest(space: &Space, rel: &str) -> Option<Version> {
        list(&space.0, &space.file(rel))
            .unwrap_or_default()
            .into_iter()
            .next()
    }

    #[test]
    fn a_version_holds_exactly_the_saved_files_with_their_bytes() -> Tested {
        let space = Space::new("saved")?.with_repository()?;
        // A filter of the author's would change the file on its way into a version, as `git add` runs it.
        space.write(".gitattributes", "work/part.md filter=shout\n")?;
        space.run(&["config", "filter.shout.clean", "tr a-z A-Z"])?;
        space.write("work/part.md", "Primera línea.\n")?;
        space.write("work/other.md", "Nunca guardado por el editor.\n")?;

        let id = recorded(record(&space.0, &[space.file("work/part.md")]))?;

        assert_eq!(
            space.history("work/part.md")?,
            [AUTOMATIC],
            "the version holds the file once"
        );
        assert_eq!(
            space.history("work/other.md")?,
            Vec::<String>::new(),
            "a file the store did not save is in the version"
        );
        assert_eq!(
            bytes_of(&space.0, &id, &space.file("work/part.md")),
            Some("Primera línea.\n".as_bytes().to_vec()),
            "the version does not hold the file's exact bytes"
        );
        assert_eq!(
            newest(&space, "work/part.md").map(|version| version.automatic),
            Some(true)
        );
        Ok(())
    }

    #[test]
    fn the_decision_log_is_in_a_version_and_the_cache_is_not() -> Tested {
        let space = Space::new("own")?.with_repository()?;
        space.write("work/.vivarium/index.sqlite", "Cache")?;
        assert_eq!(
            record(&space.0, &[space.file("work/.vivarium/index.sqlite")]),
            Outcome::Nothing
        );
        space.write("work/part.md", "Texto.\n")?;
        space.write("work/.vivarium/decisions.jsonl", "{}\n")?;
        recorded(record(
            &space.0,
            &[
                space.file("work/part.md"),
                space.file("work/.vivarium/decisions.jsonl"),
                space.file("work/.vivarium/index.sqlite"),
            ],
        ))?;

        let held = space.ask(&["show", "--name-only", "--format=", "HEAD"])?;
        let mut held: Vec<&str> = held.lines().filter(|line| !line.is_empty()).collect();
        held.sort_unstable();
        assert_eq!(
            held,
            ["work/.vivarium/decisions.jsonl", "work/part.md"],
            "the version holds the decision log and the part, and not the cache"
        );
        Ok(())
    }

    #[test]
    fn a_file_the_last_version_already_holds_adds_no_version() -> Tested {
        let space = Space::new("unchanged")?.with_repository()?;
        space.write("work/part.md", "Cambiado y deshecho.\n")?;
        recorded(record(&space.0, &[space.file("work/part.md")]))?;

        assert_eq!(
            record(&space.0, &[space.file("work/part.md")]),
            Outcome::Nothing,
            "the same bytes are recorded twice"
        );
        assert_eq!(space.history("work/part.md")?, [AUTOMATIC]);
        Ok(())
    }

    #[test]
    fn the_authors_index_is_left_as_a_commit_made_with_git_leaves_it() -> Tested {
        let space = Space::new("index")?.with_repository()?;
        space.write("work/part.md", "Otra cosa.\n")?;
        recorded(record(&space.0, &[space.file("work/part.md")]))?;

        let status = ask_in(
            &space.0,
            &["status", "--porcelain", "--untracked-files=all"],
        )?;
        assert_eq!(
            status, "",
            "git status shows the version as a change of its own"
        );
        let left: Vec<String> = fs::read_dir(space.file(".git"))?
            .filter_map(Result::ok)
            .map(|entry| entry.file_name().to_string_lossy().into_owned())
            .filter(|name| name.starts_with("vivarium-index"))
            .collect();
        assert!(
            left.is_empty(),
            "Vivarium's own index is left in the repository"
        );
        Ok(())
    }

    #[test]
    fn what_the_author_staged_stays_staged() -> Tested {
        let space = Space::new("staged")?.with_repository()?;
        space.write("work/part.md", "Su borrador.\n")?;
        space.run(&["add", "work/part.md"])?;
        space.write("work/part.md", "Lo que el editor guardó.\n")?;
        recorded(record(&space.0, &[space.file("work/part.md")]))?;

        let staged = ask_in(&space.0, &["show", ":work/part.md"])?;
        assert_eq!(
            staged, "Su borrador.\n",
            "the author's staged text was replaced in the index"
        );
        assert_eq!(
            ask_in(&space.0, &["show", "HEAD:work/part.md"])?,
            "Lo que el editor guardó.\n"
        );
        Ok(())
    }

    /// A space with a work holding `work/part.md` in a first version, and the close journal of that part.
    fn space_with_a_close(name: &str) -> Result<Space, Box<dyn std::error::Error>> {
        let space = Space::new(name)?;
        space.write("work/part.md", "Old.\n")?;
        space.write(
            "work/.vivarium/close/part.md.json",
            r#"{"id":"close-1","proposals":[]}"#,
        )?;
        space.with_repository()
    }

    fn close_part(space: &Space) -> Result<bool, Box<dyn std::error::Error>> {
        let work = crate::store::Directory::open(&space.file("work"))?;
        super::record_close(
            &space.0,
            &work,
            "Close",
            "part.md",
            "close-1",
            "2026-12-16T10:00:00+01:00",
            &[Path::new("part.md")],
        )
        .ok_or_else(|| "the close was not recorded".into())
    }

    #[test]
    fn finishing_a_close_updates_the_index_of_a_part_nothing_staged() -> Tested {
        let space = space_with_a_close("close-unstaged")?;
        space.write("work/part.md", "What the close saved.\n")?;

        assert!(close_part(&space)?);

        assert_eq!(
            ask_in(&space.0, &["show", ":work/part.md"])?,
            "What the close saved.\n"
        );
        assert_eq!(
            ask_in(&space.0, &["status", "--porcelain", "work/part.md"])?,
            ""
        );
        Ok(())
    }

    #[test]
    fn the_authors_hooks_do_not_run() -> Tested {
        let space = Space::new("hooks")?.with_repository()?;
        let marker = space.file(".git/ran-the-hook");
        let hook = space.file(".git/hooks/post-index-change");
        fs::write(&hook, format!("#!/bin/sh\ntouch '{}'\n", marker.display()))?;
        fs::set_permissions(&hook, fs::Permissions::from_mode(0o755))?;
        space.write("work/part.md", "Texto.\n")?;

        recorded(record(&space.0, &[space.file("work/part.md")]))?;

        assert!(
            !marker.exists(),
            "a hook of the author's ran while a version was recorded"
        );
        Ok(())
    }

    /// The identity git's own configuration names in the space, when it names both a name and an address.
    fn configured_identity(space: &Space) -> Result<Option<String>, Box<dyn std::error::Error>> {
        let name = space.ask(&["config", "--get", "user.name"]);
        let email = space.ask(&["config", "--get", "user.email"]);
        let pair = match (name, email) {
            (Ok(name), Ok(email)) if !name.is_empty() && !email.is_empty() => {
                Some(format!("{} <{}>", name.trim(), email.trim()))
            }
            _ => None,
        };
        Ok(pair)
    }

    #[test]
    fn a_version_is_recorded_under_the_identity_of_the_spaces_configuration() -> Tested {
        let space = Space::new("identity")?;
        space.run(&["init", "-q"])?;
        space.run(&["config", "user.name", "Lía Montero"])?;
        space.run(&["config", "user.email", "lia@example.invalid"])?;
        space.write("work/part.md", "Con nombre.\n")?;
        recorded(record(&space.0, &[space.file("work/part.md")]))?;

        assert_eq!(
            space
                .ask(&["log", "-1", "--format=%an <%ae> | %cn <%ce>"])?
                .trim(),
            "Lía Montero <lia@example.invalid> | Lía Montero <lia@example.invalid>"
        );
        Ok(())
    }

    #[test]
    fn a_version_is_recorded_as_vivarium_when_no_configuration_names_anyone() -> Tested {
        let space = Space::new("unnamed")?;
        space.run(&["init", "-q"])?;
        space.write("work/part.md", "Sin nombre.\n")?;
        recorded(record(&space.0, &[space.file("work/part.md")]))?;

        // Git's configuration is whatever this Mac offers beyond the space's own, which names nobody here.
        let expected = configured_identity(&space)?
            .unwrap_or_else(|| "Vivarium <vivarium@localhost>".to_owned());
        assert_eq!(
            space
                .ask(&["log", "-1", "--format=%an <%ae> | %cn <%ce>"])?
                .trim(),
            format!("{expected} | {expected}")
        );
        Ok(())
    }

    #[test]
    fn a_locked_branch_refuses_the_version_until_it_can_be_moved_again() -> Tested {
        let space = Space::new("locked")?.with_repository()?;
        space.write("work/part.md", "Primero.\n")?;
        let lock = space
            .file(".git")
            .join(format!("refs/heads/{}.lock", space.branch()?));
        fs::write(&lock, "")?;
        let refused = record(&space.0, &[space.file("work/part.md")]);

        assert_eq!(
            refused,
            Outcome::Failed,
            "a version was recorded while the branch was locked"
        );
        assert_eq!(space.history("work/part.md")?, Vec::<String>::new());
        assert!(newest(&space, "work/part.md").is_none());

        fs::remove_file(lock)?;
        recorded(record(&space.0, &[space.file("work/part.md")]))?;
        assert_eq!(space.history("work/part.md")?, [AUTOMATIC]);
        Ok(())
    }

    #[test]
    fn a_repository_without_commits_has_an_empty_history() -> Tested {
        let space = Space::new("unborn")?;
        space.run(&["init", "-q"])?;
        space.write("part.md", "Current text.")?;

        assert_eq!(list(&space.0, &space.file("part.md")), Some(Vec::new()));
        Ok(())
    }

    #[test]
    fn a_space_that_keeps_no_versions_records_none_and_stays_as_it_is() -> Tested {
        let space = Space::new("plain")?;
        space.write("work/part.md", "Texto.\n")?;
        assert!(!keeps(&space.0));

        assert_eq!(
            record(&space.0, &[space.file("work/part.md")]),
            Outcome::Nothing
        );
        assert!(
            !space.file(".git").exists(),
            "a repository was created in a space that keeps none"
        );
        assert_eq!(
            list(&space.0, &space.file("work/part.md")),
            Some(Vec::new())
        );
        Ok(())
    }

    #[test]
    fn git_never_reaches_the_repository_around_the_space() -> Tested {
        let outer = Space::new("outer")?.with_repository()?;
        fs::create_dir_all(outer.file("space"))?;
        let inner = Space(outer.file("space"));
        inner.run(&["init", "-q"])?;
        inner.write("part.md", "Dentro del espacio.\n")?;
        let before = outer.ask(&["rev-parse", "HEAD"])?;

        recorded(record(&inner.0, &[inner.file("part.md")]))?;

        assert_eq!(
            list(&inner.0, &inner.file("part.md"))
                .unwrap_or_default()
                .iter()
                .map(|version| version.subject.as_str())
                .collect::<Vec<_>>(),
            [AUTOMATIC],
            "the version is not in the space's own repository"
        );
        assert_eq!(
            outer.ask(&["rev-parse", "HEAD"])?,
            before,
            "the repository around the space gained a version"
        );
        assert_eq!(outer.history("space/part.md")?, Vec::<String>::new());
        Ok(())
    }

    #[test]
    fn a_version_is_read_only_by_an_identifier_of_the_repository() {
        let outside = Path::new("/nowhere");
        assert!(bytes_of(outside, "HEAD", Path::new("/nowhere/x")).is_none());
        assert!(bytes_of(outside, "--upload-pack=anything", Path::new("/nowhere/x")).is_none());
        assert!(bytes_of(outside, "HEAD:other", Path::new("/nowhere/x")).is_none());
    }

    #[test]
    fn a_line_of_the_listing_is_a_version() {
        let id = "a".repeat(40);
        assert_eq!(
            version_of(&id, "1796859261", AUTOMATIC),
            Some(Version {
                id: id.clone(),
                at: 1_796_859_261,
                subject: AUTOMATIC.to_owned(),
                automatic: true,
            })
        );
        assert!(version_of(&id, "yesterday", "x").is_none());
        assert!(
            version_of(&id, "1796859261", "Ciclo cerrado: capítulo 5, parte I")
                .is_some_and(|version| !version.automatic)
        );
    }

    #[test]
    fn an_entry_is_read_from_what_git_prints_for_a_staged_file() -> Tested {
        let (path, entry) = index_entries(b"100644 8b7d1f4f 0\twork/part.md\0")
            .next()
            .ok_or("the entry was not read")?;
        assert_eq!(path, b"work/part.md");
        assert_eq!(entry, Entry::new("100644", "8b7d1f4f".to_owned()));
        assert!(index_entries(b"nothing here").next().is_none());
        Ok(())
    }

    #[test]
    fn a_git_symlink_or_gitfile_cannot_redirect_a_version_to_the_parent() -> Tested {
        let outer = Space::new("outer-links")?.with_repository()?;
        let inner = Space(outer.file("space"));
        inner.write("part.md", "Inside the space.")?;
        let before = outer.ask(&["rev-parse", "HEAD"])?;
        let index = fs::read(outer.file(".git/index"))?;

        std::os::unix::fs::symlink(outer.file(".git"), inner.file(".git"))?;
        assert_not_a_repository(&inner);
        fs::remove_file(inner.file(".git"))?;
        inner.write(".git", "gitdir: ../.git\n")?;
        assert_not_a_repository(&inner);
        assert_git(&outer, &["rev-parse", "HEAD"], &before);
        assert_eq!(fs::read(outer.file(".git/index"))?, index);
        Ok(())
    }

    /// The author's commit of everything she changed, under a name of hers.
    fn commit_all(space: &Space, subject: &str) -> Tested {
        space.run(&[
            "-c",
            "user.name=A",
            "-c",
            "user.email=a@example.invalid",
            "commit",
            "-q",
            "-a",
            "-m",
            subject,
        ])
    }

    /// A repository whose `part.md` changed twice, that lets a clone leave out the bytes of files, and
    /// the version of the first change.
    fn origin_of_two_versions() -> Result<(Space, String), Box<dyn std::error::Error>> {
        let origin = Space::new("partial-origin")?.with_repository()?;
        origin.write("part.md", "Primera.")?;
        origin.run(&["add", "part.md"])?;
        commit_all(&origin, "Uno")?;
        let first = origin.ask(&["rev-parse", "HEAD"])?.trim().to_owned();
        origin.write("part.md", "Segunda.")?;
        commit_all(&origin, "Dos")?;
        origin.run(&["config", "uploadpack.allowFilter", "true"])?;
        Ok((origin, first))
    }

    /// A clone of `origin` that holds the bytes of its newest version only.
    fn partial_clone(origin: &Space) -> Result<Space, Box<dyn std::error::Error>> {
        let space = Space::new("partial-clone")?;
        fs::remove_dir(&space.0)?;
        let url = format!("file://{}", origin.0.display());
        let target = space.0.to_string_lossy().into_owned();
        ask_in(
            &origin.0,
            &["clone", "-q", "--filter=blob:none", &url, &target],
        )?;
        Ok(space)
    }

    /// Whether the space lacks an object, asked without letting git fetch it.
    fn lacks(space: &Space, object: &str) -> bool {
        Command::new("git")
            .args(["cat-file", "-e", object])
            .env("GIT_NO_LAZY_FETCH", "1")
            .current_dir(&space.0)
            .status()
            .is_ok_and(|status| !status.success())
    }

    /// resume-minors: reading the history of a space that is a partial clone never fetches what the
    /// clone left out; a version whose bytes are not here is not read.
    #[test]
    fn reading_history_in_a_partial_clone_never_fetches() -> Tested {
        let (origin, first) = origin_of_two_versions()?;
        let space = partial_clone(&origin)?;
        let missing = format!("{first}:part.md");
        assert!(lacks(&space, &missing), "the clone holds the older bytes");

        assert_eq!(bytes_of(&space.0, &first, &space.file("part.md")), None);
        let listed = list(&space.0, &space.file("part.md")).unwrap_or_default();
        assert!(!listed.is_empty());

        assert!(lacks(&space, &missing), "reading the history fetched");
        Ok(())
    }

    fn assert_not_a_repository(space: &Space) {
        assert!(!keeps(&space.0));
        assert_eq!(record(&space.0, &[space.file("part.md")]), Outcome::Nothing);
    }

    fn assert_git(space: &Space, args: &[&str], expected: &str) {
        let actual = space.ask(args);
        assert_eq!(actual.as_deref().ok(), Some(expected), "git {args:?}");
    }

    #[test]
    fn staged_bytes_at_a_path_git_would_quote_stay_staged() -> Tested {
        let space = Space::new("quoted")?;
        let path = "Novela de Inés/branches/part-2.md";
        space.write(path, "Parent")?;
        let space = space.with_repository()?;
        space.write(path, "Staged by the author")?;
        space.run(&["add", "--", path])?;
        space.write(path, "Saved in Vivarium")?;
        let index = fs::read(space.file(".git/index"))?;

        recorded(record(&space.0, &[space.file(path)]))?;

        assert_eq!(fs::read(space.file(".git/index"))?, index);
        assert_git(
            &space,
            &["show", &format!(":{path}")],
            "Staged by the author",
        );
        assert_git(
            &space,
            &["show", &format!("HEAD:{path}")],
            "Saved in Vivarium",
        );
        Ok(())
    }

    #[test]
    fn switching_to_a_branch_at_the_same_commit_defers_the_version() -> Tested {
        let space = Space::new("switch")?.with_repository()?;
        let git = Git::new(&space.0);
        let prepared = prepare_draft(&space, &git)?;
        let branch = space.branch()?;
        let parent = space.ask(&["rev-parse", "HEAD"])?;
        space.run(&["switch", "-c", "drafts"])?;
        let index = fs::read(space.file(".git/index"))?;

        // versions-1 and versions-7: only the current branch can receive a recording, so retry.
        let lock = IndexLock::new(&git).ok_or("could not lock the index")?;
        assert_eq!(prepared.finish(&git, lock), Outcome::Failed);

        assert_git(&space, &["rev-parse", "HEAD"], &parent);
        assert_git(&space, &["rev-parse", &branch], &parent);
        assert_eq!(fs::read(space.file(".git/index"))?, index);
        Ok(())
    }

    #[test]
    fn an_index_that_cannot_be_put_in_place_does_not_fail_a_version_already_in_its_branch() -> Tested
    {
        let space = Space::new("install-left")?.with_repository()?;
        let git = Git::new(&space.0);
        let prepared = prepare_draft(&space, &git)?;
        let lock = IndexLock::new(&git).ok_or("could not lock the index")?;
        let index = space.file(".git/index");

        let id = prepared.publish(
            &git,
            lock,
            |at| {
                if at == "after" {
                    // Something takes the index's place after the version moved the branch.
                    let _ = fs::remove_file(&index);
                    let _ = fs::create_dir(&index);
                }
            },
            true,
        );

        let id = id.ok_or("the version is reported as failed")?;
        fs::remove_dir(&index)?;
        assert_eq!(space.ask(&["rev-parse", &space.branch()?])?.trim(), id);
        assert!(!space.file(".git/index.lock").exists());
        Ok(())
    }

    /// A version recorded while the lock the filled index waits under is taken away, so that the index
    /// cannot be moved into place; the author had staged a file of her own first.
    fn recorded_without_its_lock(
        space: &Space,
    ) -> Result<Option<String>, Box<dyn std::error::Error>> {
        let git = Git::new(&space.0);
        let prepared = prepare_draft(space, &git)?;
        let lock = IndexLock::new(&git).ok_or("could not lock the index")?;
        let lock_file = space.file(".git/index.lock");
        Ok(prepared.publish(
            &git,
            lock,
            |at| {
                if at == "after" {
                    let _ = fs::remove_file(&lock_file);
                }
            },
            true,
        ))
    }

    #[test]
    fn an_index_that_cannot_be_put_in_place_is_brought_up_to_the_version_keeping_what_was_staged()
    -> Tested {
        let space = Space::new("install-rebuilt")?.with_repository()?;
        space.write("staged.md", "Staged by the author")?;
        space.run(&["add", "staged.md"])?;

        let id = recorded_without_its_lock(&space)?;

        assert!(id.is_some(), "the version is reported as failed");
        // The index agrees with the version, and what the author staged is still staged.
        assert_eq!(
            space.ask(&["diff", "--cached", "--name-only"])?.trim(),
            "staged.md"
        );
        assert_eq!(
            space.ask(&["show", ":staged.md"])?.trim(),
            "Staged by the author"
        );
        assert_eq!(space.ask(&["show", ":part.md"])?.trim(), "Saved bytes.");
        Ok(())
    }

    fn prepare_draft(
        space: &Space,
        git: &Git,
    ) -> Result<super::Prepared, Box<dyn std::error::Error>> {
        let file = space.file("part.md");
        space.write("part.md", "Saved bytes.")?;
        let saved = SavedFile::new(&file, fs::read(&file)?);
        prepare(git, &[("part.md".to_owned(), &saved)], None)
            .flatten()
            .ok_or_else(|| "no version was prepared".into())
    }

    #[test]
    fn a_cache_tracked_in_the_parent_does_not_survive_in_the_new_tree() -> Tested {
        let space = Space::new("tracked-cache")?;
        space.write(".vivarium/index.sqlite", "Cache")?;
        space.write("work/.vivarium/decisions.jsonl", "Decision log")?;
        let space = space.with_repository()?;
        space.write("part.md", "Saved bytes.")?;

        let id = recorded(record(&space.0, &[space.file("part.md")]))?;

        let tree = space.ask(&["ls-tree", "-r", "--name-only", &id])?;
        assert!(!tree.contains(".vivarium/index.sqlite"));
        assert!(tree.contains("work/.vivarium/decisions.jsonl"));
        assert_eq!(fs::read(space.file(".vivarium/index.sqlite"))?, b"Cache");
        assert_git(&space, &["diff", "--cached", "--name-only"], "");
        Ok(())
    }

    #[test]
    fn the_agent_layer_of_the_space_and_of_a_work_is_in_a_version_and_the_cache_is_not() -> Tested {
        let space = Space::new("agent-layer")?.with_repository()?;
        let kept = [
            ".vivarium/agent/identity.md",
            ".vivarium/agent/settings.json",
            "work/.vivarium/agent/work.md",
            "work/.vivarium/agent/memory/ritmo.md",
        ];
        let cache = [".vivarium/index.sqlite", "work/.vivarium/index.sqlite"];
        for name in kept.iter().chain(&cache) {
            space.write(name, "Text.")?;
        }
        let files: Vec<PathBuf> = cache
            .iter()
            .chain(&kept)
            .map(|name| space.file(name))
            .collect();

        let id = recorded(record(&space.0, &files))?;

        let tree = space.ask(&["ls-tree", "-r", "--name-only", &id])?;
        let missing: Vec<&&str> = kept
            .iter()
            .filter(|name| !tree.lines().any(|line| line == **name))
            .collect();
        assert!(missing.is_empty(), "{missing:?} are not in {tree}");
        assert!(!tree.contains("index.sqlite"));
        Ok(())
    }

    #[test]
    fn redirects_inside_dot_git_disable_versions() -> Tested {
        let space = Space::new("redirects")?.with_repository()?;
        space.write("part.md", "Saved bytes.")?;
        for path in [
            "refs",
            "refs/heads",
            "objects",
            "objects/info",
            "logs",
            "index",
            "HEAD",
        ] {
            assert_link_refuses_versions(&space, path)?;
        }
        for path in [".git/commondir", ".git/objects/info/alternates"] {
            space.write(path, "../elsewhere\n")?;
            assert_not_a_repository(&space);
            fs::remove_file(space.file(path))?;
        }
        assert_git(&space, &["log", "-1", "--format=%s"], "First\n");
        Ok(())
    }

    fn assert_link_refuses_versions(space: &Space, path: &str) -> Tested {
        let original = space.file(&format!(".git/{path}"));
        let outside = space.file("away");
        fs::rename(&original, &outside)?;
        std::os::unix::fs::symlink(&outside, &original)?;
        assert_not_a_repository(space);
        fs::remove_file(&original)?;
        fs::rename(outside, original)?;
        Ok(())
    }

    /// versions-git-hardening: the objects folder of `.git` swapped for a link while a version is
    /// written, and swapped back before the branch moves, leaves the branch where it was: the store
    /// checks that the repository is its own right before the move, and git refuses a branch at a
    /// version whose objects are not in it.
    #[test]
    fn objects_written_through_a_link_swapped_back_do_not_move_the_branch() -> Tested {
        let space = Space::new("objects-swap")?.with_repository()?;
        let git = Git::new(&space.0);
        let head = space.ask(&["rev-parse", "HEAD"])?;
        let kept = swap_objects_for_a_link(&space)?;
        let prepared = prepare_draft(&space, &git)?;
        let objects = space.file(".git/objects");
        fs::remove_file(&objects)?;
        fs::rename(&kept, &objects)?;

        let lock = IndexLock::new(&git).ok_or("could not lock the index")?;
        assert_eq!(prepared.finish(&git, lock), Outcome::Failed);

        assert_git(&space, &["rev-parse", "HEAD"], &head);
        space.run(&["fsck", "--no-progress", "--no-dangling"])?;
        Ok(())
    }

    /// Puts a link to a copy of the objects folder in its place, and gives where the folder was kept.
    fn swap_objects_for_a_link(space: &Space) -> Result<PathBuf, Box<dyn std::error::Error>> {
        let objects = space.file(".git/objects");
        let kept = space.file("kept-objects");
        let away = space.file("away-objects");
        fs::rename(&objects, &kept)?;
        ask_in(&space.0, &["init", "-q", "--bare", "away"])?;
        fs::rename(space.file("away/objects"), &away)?;
        copy_objects(&kept, &away)?;
        std::os::unix::fs::symlink(&away, &objects)?;
        Ok(kept)
    }

    /// Copies every object of one objects folder into another.
    fn copy_objects(from: &Path, to: &Path) -> Tested {
        for entry in fs::read_dir(from)? {
            let entry = entry?;
            let target = to.join(entry.file_name());
            if entry.file_type()?.is_dir() {
                fs::create_dir_all(&target)?;
                copy_objects(&entry.path(), &target)?;
            } else {
                fs::copy(entry.path(), target)?;
            }
        }
        Ok(())
    }

    #[test]
    fn git_objects_shared_with_another_directory_disable_versions() -> Tested {
        let space = Space::new("shared-objects")?.with_repository()?;
        let object = space.ask(&["rev-parse", "HEAD:vivarium.yml"])?;
        let (prefix, rest) = object.trim().split_at(2);
        let linked = space.file("part.md");
        space.write("part.md", "Saved bytes.")?;
        fs::hard_link(
            space.file(&format!(".git/objects/{prefix}/{rest}")),
            space.file("shared"),
        )?;

        assert_eq!(record(&space.0, &[linked]), Outcome::Nothing);
        assert!(!keeps(&space.0));
        Ok(())
    }

    #[test]
    fn file_and_directory_conflicts_with_the_parent_defer_recording() -> Tested {
        let space = Space::new("parent-conflicts")?;
        space.write("file", "Parent file")?;
        space.write("dir/child.md", "Parent child")?;
        let space = space.with_repository()?;
        let head = space.ask(&["rev-parse", "HEAD"])?;
        let index = fs::read(space.file(".git/index"))?;
        make_conflicting_paths(&space)?;
        for path in ["file/child.md", "dir"] {
            assert_eq!(record(&space.0, &[space.file(path)]), Outcome::Failed);
        }
        assert_git(&space, &["rev-parse", "HEAD"], &head);
        assert_eq!(fs::read(space.file(".git/index"))?, index);
        Ok(())
    }

    fn make_conflicting_paths(space: &Space) -> Tested {
        fs::rename(space.file("file"), space.file("kept-file"))?;
        fs::rename(space.file("dir"), space.file("kept-dir"))?;
        space.write("file/child.md", "New child")?;
        space.write("dir", "New file")
    }

    #[test]
    fn another_process_holding_the_index_lock_defers_recording() -> Tested {
        let space = Space::new("index-lock")?.with_repository()?;
        let head = space.ask(&["rev-parse", "HEAD"])?;
        let index = fs::read(space.file(".git/index"))?;
        space.write("part.md", "Saved bytes.")?;
        space.write(".git/index.lock", "Owned by another process")?;

        assert_eq!(record(&space.0, &[space.file("part.md")]), Outcome::Failed);
        assert_git(&space, &["rev-parse", "HEAD"], &head);
        assert_eq!(fs::read(space.file(".git/index"))?, index);
        assert_eq!(
            fs::read(space.file(".git/index.lock"))?,
            b"Owned by another process"
        );

        fs::remove_file(space.file(".git/index.lock"))?;
        assert!(record(&space.0, &[space.file("part.md")]).is_recorded());
        assert_git(&space, &["diff", "--cached", "--name-only"], "");
        Ok(())
    }

    /// Runs what the author asks for while another version, kept for 300 ms, holds the lock.
    fn asked_meanwhile<T>(
        space: &Space,
        ask: impl FnOnce() -> Option<T>,
    ) -> Result<bool, Box<dyn std::error::Error>> {
        let lock = space.file(".git/index.lock");
        fs::write(&lock, "Owned by another version")?;
        let other = std::thread::spawn(move || {
            std::thread::sleep(std::time::Duration::from_millis(300));
            fs::remove_file(lock)
        });
        let kept = ask().is_some();
        other.join().map_err(|_| "the other version panicked")??;
        Ok(kept)
    }

    /// An automatic version gives way to the one being kept; what the author asked for waits for it.
    #[test]
    fn what_the_author_asks_for_waits_for_the_version_being_kept() -> Tested {
        let space = space_with_a_close("index-lock-waits")?;
        space.write("work/part.md", "Saved bytes.")?;
        let work = crate::store::Directory::open(&space.file("work"))?;
        let part = Path::new("part.md");
        let (subject, date) = ("Before a change", "2027-01-09T10:00:00Z");
        let files = [(part.to_path_buf(), b"Saved bytes.".to_vec())];
        let saved = [SavedFile::new(
            &space.file("work/part.md"),
            files[0].1.clone(),
        )];
        let root = &space.0;
        assert!(asked_meanwhile(&space, || {
            super::record_with(root, &work, part, subject, date, None)
        })?);
        assert!(asked_meanwhile(&space, || {
            super::record_files(root, &work, &files, (subject, date), None)
        })?);
        assert!(asked_meanwhile(&space, || {
            super::record_close(root, &work, subject, "part.md", "close-1", date, &[part])
        })?);
        assert!(asked_meanwhile(&space, || {
            super::record_snapshot(root, subject, "one", date, &["work/"], &saved)
        })?);
        Ok(())
    }

    #[test]
    fn recording_defers_flagged_entries_to_keep_them_from_becoming_staged_reversals() -> Tested {
        let space = Space::new("index-flags")?;
        let paths = ["assumed.md", "skipped.md", "normal.md"];
        paths
            .into_iter()
            .try_for_each(|file| space.write(file, "Parent text"))?;
        let space = space.with_repository()?;
        space.run(&["update-index", "--assume-unchanged", "assumed.md"])?;
        space.run(&["update-index", "--skip-worktree", "skipped.md"])?;
        let flags = [
            "ls-files",
            "-v",
            "--stage",
            "--",
            "assumed.md",
            "skipped.md",
        ];
        let before = space.ask(&flags)?;
        paths
            .into_iter()
            .try_for_each(|file| space.write(file, "Saved bytes."))?;

        for path in ["assumed.md", "skipped.md"] {
            assert_eq!(record(&space.0, &[space.file(path)]), Outcome::Failed);
        }
        assert_git(&space, &flags, &before);
        assert_git(&space, &["diff", "--cached", "--name-only"], "");

        assert!(record(&space.0, &[space.file("normal.md")]).is_recorded());
        assert_git(&space, &flags, &before);
        assert_git(&space, &["show", "HEAD:assumed.md"], "Parent text");
        assert_git(&space, &["show", "HEAD:skipped.md"], "Parent text");
        assert_git(&space, &["show", ":normal.md"], "Saved bytes.");
        Ok(())
    }

    #[test]
    fn recording_waits_for_the_authors_git_operation_to_finish() -> Tested {
        let space = Space::new("in-progress")?.with_repository()?;
        let head = space.ask(&["rev-parse", "HEAD"])?;
        let index = fs::read(space.file(".git/index"))?;
        space.write("part.md", "Saved bytes.")?;
        assert_operations_defer_recording(&space, &head)?;
        assert_git(&space, &["rev-parse", "HEAD"], &head);
        assert_eq!(fs::read(space.file(".git/index"))?, index);
        recorded(record(&space.0, &[space.file("part.md")]))?;
        Ok(())
    }

    fn assert_operations_defer_recording(space: &Space, head: &str) -> Tested {
        let retired = space.file(".operations-finished");
        fs::create_dir(&retired)?;
        for path in [
            "MERGE_HEAD",
            "CHERRY_PICK_HEAD",
            "REVERT_HEAD",
            "BISECT_LOG",
            "rebase-merge/head",
            "rebase-apply/head",
        ] {
            let marker = format!(".git/{path}");
            space.write(&marker, head)?;
            assert_eq!(
                record(&space.0, &[space.file("part.md")]),
                Outcome::Failed,
                "{marker}"
            );
            assert_eq!(fs::read_to_string(space.file(&marker))?, head);
            let name = path.split('/').next().ok_or("missing marker name")?;
            fs::rename(space.file(&format!(".git/{name}")), retired.join(name))?;
        }
        Ok(())
    }

    /// versions-git-hardening: a squash merge waiting for its commit is the author's operation half
    /// done, as a merge is: no version is put under it.
    #[test]
    fn a_squash_merge_waiting_for_its_commit_defers_recording() -> Tested {
        let space = Space::new("squash")?.with_repository()?;
        squash_an_idea(&space)?;
        assert!(space.file(".git/SQUASH_MSG").exists());
        let head = space.ask(&["rev-parse", "HEAD"])?;
        let index = fs::read(space.file(".git/index"))?;
        space.write("part.md", "Saved bytes.")?;

        assert_eq!(record(&space.0, &[space.file("part.md")]), Outcome::Failed);

        assert_git(&space, &["rev-parse", "HEAD"], &head);
        assert_eq!(fs::read(space.file(".git/index"))?, index);
        commit_all(&space, "Squashed")?;
        recorded(record(&space.0, &[space.file("part.md")]))?;
        Ok(())
    }

    /// Commits a change on a branch of its own, and squash-merges it into the branch the space was on,
    /// leaving the merge to be committed.
    fn squash_an_idea(space: &Space) -> Tested {
        let main = space.branch()?;
        space.run(&["switch", "-q", "-c", "idea"])?;
        space.write("vivarium.yml", "vivarium: 1\nidea: yes\n")?;
        commit_all(space, "Idea")?;
        space.run(&["switch", "-q", &main])?;
        space.run(&["merge", "--squash", "-q", "idea"])
    }

    /// versions-git-hardening: in a sparse checkout, a version keeps every file the parent held,
    /// those the checkout leaves out included, and their flags in the author's index stay as they were.
    #[test]
    fn a_sparse_checkout_keeps_the_files_it_leaves_out_and_their_flags() -> Tested {
        sparse_checkout_keeps_what_it_leaves_out("sparse", &[])
    }

    /// The same with a sparse index, where the folder left out is one entry of the author's index.
    #[test]
    fn a_sparse_index_keeps_the_files_it_leaves_out_and_their_flags() -> Tested {
        sparse_checkout_keeps_what_it_leaves_out("sparse-index", &["--sparse-index"])
    }

    fn sparse_checkout_keeps_what_it_leaves_out(name: &str, options: &[&str]) -> Tested {
        let space = Space::new(name)?;
        space.write("work/part.md", "Parent text")?;
        space.write("notes/idea.md", "Left out")?;
        let space = space.with_repository()?;
        space.run(
            &[
                &["sparse-checkout", "set", "--cone"][..],
                options,
                &["work"],
            ]
            .concat(),
        )?;
        assert!(!space.file("notes/idea.md").exists());
        let flags = ["ls-files", "-v", "--", "notes/idea.md"];
        let before = space.ask(&flags)?;
        space.write("work/part.md", "Saved bytes.")?;

        let id = recorded(record(&space.0, &[space.file("work/part.md")]))?;

        assert_git(
            &space,
            &["show", &format!("{id}:notes/idea.md")],
            "Left out",
        );
        assert_git(
            &space,
            &["show", &format!("{id}:work/part.md")],
            "Saved bytes.",
        );
        assert_git(&space, &flags, &before);
        assert_git(&space, &["status", "--porcelain"], "");
        Ok(())
    }

    /// versions-git-hardening: the author staging the very bytes that wait for a version leaves them
    /// staged as the version holds them, and git sees nothing left to commit.
    #[test]
    fn the_author_staging_the_bytes_that_wait_leaves_a_clean_index() -> Tested {
        let space = Space::new("staged-same")?.with_repository()?;
        space.write("work/part.md", "Lo que el editor guardó.\n")?;
        space.run(&["add", "work/part.md"])?;

        recorded(record(&space.0, &[space.file("work/part.md")]))?;

        assert_git(&space, &["status", "--porcelain"], "");
        assert_git(
            &space,
            &["show", ":work/part.md"],
            "Lo que el editor guardó.\n",
        );
        Ok(())
    }

    #[test]
    fn recording_and_recovery_follow_detached_head_without_moving_a_branch() -> Tested {
        let space = Space::new("detached")?;
        space.write("part.md", "Original bytes.")?;
        let space = space.with_repository()?;
        let branch = space.branch()?;
        let parent = space.ask(&["rev-parse", "HEAD"])?;
        space.run(&["switch", "--detach"])?;
        space.write("part.md", "Saved bytes.")?;
        let file = space.file("part.md");
        let draft = recorded(record(&space.0, std::slice::from_ref(&file)))?;
        assert_git(&space, &["rev-parse", "HEAD"], &format!("{draft}\n"));

        recover(
            &space.0,
            SavedFile::new(&file, b"Saved bytes.".to_vec()),
            b"Original bytes.".to_vec(),
        )
        .map_err(|error| format!("{error:?}"))?;

        assert_git(&space, &["rev-parse", &branch], &parent);
        assert_git(&space, &["rev-parse", "HEAD^"], &format!("{draft}\n"));
        assert_git(&space, &["show", "HEAD:part.md"], "Original bytes.");
        assert_git(&space, &["diff", "--cached", "--name-only"], "");
        assert_eq!(
            fs::read(file).ok().as_deref(),
            Some(b"Original bytes.".as_slice())
        );
        assert!(
            Git::new(&space.0)
                .read(&["symbolic-ref", "-q", "HEAD"], &[])
                .is_none()
        );
        Ok(())
    }

    /// versions-git-hardening: a folder that will not take the restored bytes refuses the restoring
    /// before any version says they are back; the draft stays on disk and waits for its version.
    #[test]
    fn a_folder_that_refuses_the_restored_bytes_refuses_before_any_version_claims_them() -> Tested {
        let space = Space::new("recover-write-refused")?;
        space.write("work/part.md", "Earlier bytes.")?;
        let space = space.with_repository()?;
        let head = space.ask(&["rev-parse", "HEAD"])?;
        space.write("work/part.md", "Current draft.")?;
        let file = space.file("work/part.md");
        let draft = SavedFile::new(&file, fs::read(&file)?);

        let result = read_only(&space.file("work"), || {
            recover(&space.0, draft, b"Earlier bytes.".to_vec())
        })?;

        assert!(result.is_err());
        assert_eq!(fs::read(file)?, b"Current draft.");
        assert_git(&space, &["rev-parse", "HEAD"], &head);
        assert_git(&space, &["show", "HEAD:work/part.md"], "Earlier bytes.");
        Ok(())
    }

    /// What `act` gives while the folder cannot be written in.
    fn read_only<T>(
        folder: &Path,
        act: impl FnOnce() -> T,
    ) -> Result<T, Box<dyn std::error::Error>> {
        let mode = fs::metadata(folder)?.permissions();
        fs::set_permissions(folder, fs::Permissions::from_mode(0o555))?;
        let result = act();
        fs::set_permissions(folder, mode)?;
        Ok(result)
    }

    #[test]
    fn the_pause_is_never_longer_than_five_minutes() {
        assert!(pause() <= super::PAUSE && !pause().is_zero());
    }
}
