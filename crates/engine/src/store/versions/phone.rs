//! The Mac's side of a phone's sync, in git. The phone's versions are recorded on a side chain that starts where the phone's base
//! was, each with its own time and name; the phone's current state follows; and one merge commit joins that chain to the work's
//! branch with the text the merge gave. Like every version here it is built in a private index and published with one ref move, so
//! the author's own index and working tree are never read by git.
//!
//! Commits are made of nothing but their trees, parents, messages and dates, so asking for the same sync twice makes the same
//! commits: a request that was answered and lost is answered again without recording anything twice.

use crate::trouble_log::Heeded;
use std::collections::BTreeMap;
use std::fs::File;
use std::path::{Path, PathBuf};

use rustix::fs::{FlockOperation, flock};
use vivarium_core::normalize_name;

use super::{
    Change, Git, Head, IndexLock, Prepared, SavedFile, Scratch, Writing, base_tree, changes_of,
    identity, own_identity, stage_changes, text, tree_of,
};
use super::{chosen, named};
use std::sync::Arc;

use crate::store::{git::blob_entry, hash};

/// A file's bytes, shared by every place that names them.
pub(crate) type Bytes = Arc<Vec<u8>>;

/// A version the phone made.
pub(crate) struct Taken {
    pub(crate) id: String,
    pub(crate) name: String,
    pub(crate) at: u32,
    /// What it holds of each file; none for a file it removed.
    pub(crate) files: Vec<(String, Option<Bytes>)>,
}

/// What a sync gives the history.
pub(crate) struct Intake<'a> {
    /// The Mac's commit the phone started from, when it still has one.
    pub(crate) base_commit: &'a str,
    /// The phone's versions, oldest first.
    pub(crate) snapshots: Vec<Taken>,
    /// The phone's files as they are now, the texts that were left for the author excepted.
    pub(crate) phone_files: Vec<(String, Option<Bytes>)>,
    /// The files the merge wrote on the Mac, as it holds them now.
    pub(crate) merged: Vec<(String, Option<Bytes>)>,
    /// The phone's name.
    pub(crate) device: &'a str,
}

/// The Mac's history held for one sync: while it is, no other git records in the space.
pub(crate) struct Held {
    git: Git,
    lock: IndexLock,
    head: Head,
}

impl Held {
    pub(super) fn git(&self) -> &Git {
        &self.git
    }

    pub(super) fn parts(self) -> (Git, IndexLock, Head) {
        (self.git, self.lock, self.head)
    }

    /// The commit the history is at.
    pub(crate) fn at(&self) -> Option<&str> {
        self.head.oid.as_deref()
    }

    /// The names the history has now that differ from one of `paths` only in case or accents.
    pub(crate) fn other_spellings(&self, paths: &[&str]) -> Vec<String> {
        let Some(head) = self.head.oid.as_deref().filter(|_| !paths.is_empty()) else {
            return Vec::new();
        };
        let wanted: BTreeMap<String, &str> = paths
            .iter()
            .map(|path| (normalize_name(path), *path))
            .collect();
        let names = self
            .git
            .read(&["ls-tree", "-r", "-z", "--name-only", head], &[]);
        String::from_utf8_lossy(&names.unwrap_or_default())
            .split('\0')
            .filter(|name| {
                let same = wanted.get(&normalize_name(name));
                same.is_some_and(|path| path != name)
            })
            .map(str::to_owned)
            .collect()
    }
}

/// The file that proves the index was held by a sync, and which holds it while that sync lives.
fn owner(git: &Git) -> PathBuf {
    git.dir().join("vivarium-sync-index")
}

/// Gives the index back when a sync that held it ended without doing so, as when the app is killed.
pub(crate) fn recover(root: &Path) {
    let git = Git::new(root);
    if !git.keeps() {
        return;
    }
    let owner = owner(&git);
    let Ok(file) = File::open(&owner) else { return };
    // Whoever holds the index holds this file too.
    if flock(&file, FlockOperation::NonBlockingLockExclusive).is_ok() {
        named::recover_index(&git, &owner, false).noted("versions", "index-not-recovered");
    }
}

/// Holds the history of the space for a sync, before it writes anything: none inside when the space keeps no versions, none when git
/// is busy or cannot be asked.
pub(crate) fn hold(root: &Path) -> Option<Option<Held>> {
    let git = Git::new(root);
    if git.unavailable() {
        return None;
    }
    if !git.keeps() {
        return Some(None);
    }
    if !git.idle() {
        return None;
    }
    let lock = IndexLock::named(&git, owner(&git))?;
    flock(
        lock.file.as_ref()?,
        FlockOperation::NonBlockingLockExclusive,
    )
    .ok()?;
    let head = Head::read(&git)?;
    Some(Some(Held { git, lock, head }))
}

/// A file as the commit `commit` holds it.
fn text_at(git: &Git, commit: &str, path: &str) -> Option<Vec<u8>> {
    if !super::is_object_id(commit) {
        return None;
    }
    git.read(&["cat-file", "blob", &format!("{commit}:./{path}")], &[])
}

/// The most past texts of one file that are looked at.
const MOST_PAST: usize = 200;

/// The most past texts that are looked at of all the files that are not where they were.
const MOST_LEFT: usize = 1000;

/// The ids of what the history of the space ever held at `path`, newest first.
fn past_blobs(git: &Git, path: &str) -> Vec<String> {
    ids_in(git, &[path], MOST_PAST, |_, _| true)
}

/// The ids of what the history of the space ever held where there is nothing any more (`gone`), and of the texts it took from their
/// places, newest first.
fn past_of_the_gone(git: &Git, gone: impl Fn(&str) -> bool) -> Vec<String> {
    ids_in(git, &[], MOST_LEFT, |change, path| {
        // Git still quotes a name with a quote or a line end in it.
        let is_text = path.trim_end_matches('"').ends_with(".md");
        is_text && (change.starts_with('D') || gone(path))
    })
}

/// The ids of the texts before and after each change `counts` takes, given what the change was and its path: `most` of them at most.
fn ids_in(
    git: &Git,
    paths: &[&str],
    most: usize,
    counts: impl Fn(&str, &str) -> bool,
) -> Vec<String> {
    let args = [
        // A name with accents is told as it is.
        "-c",
        "core.quotePath=false",
        "log",
        "-m",
        "--full-history",
        "--raw",
        "--no-abbrev",
        "--no-renames",
        "--no-show-signature",
        "--format=",
        "HEAD",
    ];
    let mut found: Vec<String> = Vec::new();
    let told = git.read(&args, paths).map(text).unwrap_or_default();
    // `:100644 100644 <old> <new> M<tab>path`
    let lines = told.lines().filter_map(|line| line.split_once('\t'));
    for (line, path) in lines {
        let mut words = line.split_whitespace().skip(2);
        let (Some(old), Some(new), Some(change)) = (words.next(), words.next(), words.next())
        else {
            continue;
        };
        if !counts(change, path) {
            continue;
        }
        for id in [new, old] {
            if super::is_object_id(id)
                && !id.bytes().all(|byte| byte == b'0')
                && found.len() < most
                && !found.iter().any(|known| known == id)
            {
                found.push(id.to_owned());
            }
        }
    }
    found
}

/// The text with this hash (`wanted`) that one of `paths` held once: at the commit the phone is based on, or in the history.
pub(crate) fn text_known(
    root: &Path,
    commit: &str,
    paths: &[&str],
    wanted: &str,
) -> Option<Vec<u8>> {
    let git = Git::new(root);
    if !git.keeps() {
        return None;
    }
    let is_it = |bytes: &Vec<u8>| hash(bytes) == wanted;
    paths
        .iter()
        .find_map(|path| text_at(&git, commit, path).filter(is_it))
        .or_else(|| {
            paths
                .iter()
                .flat_map(|path| past_blobs(&git, path))
                .find_map(|id| git.read(&["cat-file", "blob", &id], &[]).filter(is_it))
        })
}

/// The texts of the files that are not where they were, by their hash: the ones the commit the phone is based on has where there is
/// nothing any more (`gone`), and the ones the history ever had there. When a file moved and the sync was cut, or the file waited, the
/// phone knows by its new name what the history has only by the old one.
pub(crate) fn left_behind(
    root: &Path,
    commit: &str,
    gone: impl Fn(&str) -> bool,
) -> BTreeMap<String, Vec<u8>> {
    let git = Git::new(root);
    let listed = known(&git, commit)
        .and_then(|commit| git.read(&["ls-tree", "-r", "-z", &commit], &[]))
        .unwrap_or_default();
    let mut ids: Vec<String> = listed
        .split(|byte| *byte == 0)
        .filter_map(blob_entry)
        .filter(|(path, _)| path.to_str().is_some_and(&gone))
        .take(MOST_PAST)
        .map(|(_, id)| id)
        .collect();
    ids.extend(past_of_the_gone(&git, &gone));
    let blobs = git.blobs(ids).into_iter();
    blobs.map(|(_, says)| (hash(&says), says)).collect()
}

/// The commit, when it is one this repository holds.
fn known(git: &Git, commit: &str) -> Option<String> {
    if !super::is_object_id(commit) {
        return None;
    }
    git.read(
        &[
            "rev-parse",
            "--verify",
            "--quiet",
            &format!("{commit}^{{commit}}"),
        ],
        &[],
    )
    .map(text)
}

/// Whether the space's history holds the commit.
pub(crate) fn knows_commit(root: &Path, commit: &str) -> bool {
    known(&Git::new(root), commit).is_some()
}

fn is_ancestor(git: &Git, older: &str, newer: &str) -> bool {
    git.read(&["merge-base", "--is-ancestor", older, newer], &[])
        .is_some()
}

fn clock(at: u32) -> String {
    format!("@{at} +0000")
}

/// How a commit is told apart: its subject, the lines that list it, its date and whether it is recorded when it changes nothing.
struct Message<'a> {
    subject: &'a str,
    markers: &'a [String],
    date: Option<&'a str>,
    always: bool,
    /// The device that made it, when it is not this one.
    device: Option<&'a str>,
}

/// The files of a commit as git's staging takes them.
pub(super) fn saved_files<'a>(
    root: &Path,
    files: &'a [(String, Option<Bytes>)],
) -> Vec<(&'a str, SavedFile)> {
    files
        .iter()
        .map(|(path, bytes)| {
            let file = match bytes {
                Some(bytes) => SavedFile::new(&root.join(path), (**bytes).clone()),
                None => SavedFile::removed(&root.join(path)),
            };
            (path.as_str(), file)
        })
        .collect()
}

/// Records a commit of `tree` over `parents` under the Mac's own identity, and says its id. A connected space's commit says the
/// device that made it: this one, or `device`.
pub(super) fn commit_tree(
    git: &Git,
    tree: &str,
    parents: &[&str],
    messages: &[&str],
    (date, device): (Option<&str>, Option<&str>),
) -> Option<String> {
    let who = identity(git, own_identity());
    let mut args = vec!["commit-tree", tree];
    for parent in parents {
        args.extend(["-p", parent]);
    }
    for message in messages {
        args.extend(["-m", message]);
    }
    let trailer = crate::store::cloud::trailer(git.root(), device);
    if let Some(trailer) = &trailer {
        args.extend(["-m", trailer]);
    }
    let writing = Writing {
        identity: Some(&who),
        date,
        ..Writing::default()
    };
    git.write(&args, &[], writing).map(text)
}

/// A commit holding `parent`'s tree with `files` changed, or none when it would hold nothing new and `always` is not asked.
fn commit_on(
    git: &Git,
    root: &Path,
    parents: &[&str],
    files: &[(String, Option<Bytes>)],
    message: &Message<'_>,
) -> Option<Option<String>> {
    let Message {
        subject,
        markers,
        date,
        always,
        device,
    } = *message;
    let scratch = Scratch::new(git)?;
    let index = scratch.index();
    let mut before = base_tree(git, &index, parents.first().copied())?;
    let saved = saved_files(root, files);
    let changes = changes_of(
        git,
        saved.iter().map(|(path, file)| (*path, file)),
        &mut before,
        false,
    )?;
    if changes.is_empty() && !always && parents.len() < 2 {
        return Some(None);
    }
    stage_changes(git, &index, &changes)?;
    let tree = tree_of(git, &index)?;
    let mut messages = vec![subject];
    messages.extend(markers.iter().map(String::as_str));
    commit_tree(git, &tree, parents, &messages, (date, device)).map(Some)
}

/// The version of the phone's that `taken` describes, on top of `tip`.
fn commit_taken(
    git: &Git,
    root: &Path,
    tip: Option<&str>,
    taken: &Taken,
    device: &str,
) -> Option<Option<String>> {
    let mut markers = vec![format!("Vivarium-Phone: {}", hash(taken.id.as_bytes()))];
    if taken.name.starts_with(super::chosen::PREFIX) {
        markers.extend(taken.files.iter().map(|(path, _)| chosen::marker(path)));
    }
    let parents: Vec<&str> = tip.into_iter().collect();
    commit_on(
        git,
        root,
        &parents,
        &taken.files,
        &Message {
            subject: &taken.name,
            markers: &markers,
            date: Some(&clock(taken.at)),
            always: true,
            device: Some(device),
        },
    )
}

/// The phone's files as they are now, on top of `tip`; none when they add nothing.
fn commit_phone_state(
    git: &Git,
    root: &Path,
    tip: Option<&str>,
    intake: &Intake<'_>,
) -> Option<Option<String>> {
    if intake.phone_files.is_empty() {
        return Some(None);
    }
    let parents: Vec<&str> = tip.into_iter().collect();
    commit_on(
        git,
        root,
        &parents,
        &intake.phone_files,
        &Message {
            subject: &format!("Estado de {}", intake.device),
            markers: &[format!(
                "Vivarium-Phone-State: {}",
                hash(intake.device.as_bytes())
            )],
            date: None,
            always: false,
            device: Some(intake.device),
        },
    )
}

/// The chain of the phone's own history: its versions, then its current state. None inside when the phone gave nothing.
fn side_chain(git: &Git, root: &Path, intake: &Intake<'_>) -> Option<Option<String>> {
    let mut tip: Option<String> = known(git, intake.base_commit);
    let mut chain_started = false;
    for taken in &intake.snapshots {
        tip = commit_taken(git, root, tip.as_deref(), taken, intake.device)?;
        chain_started = true;
    }
    if let Some(next) = commit_phone_state(git, root, tip.as_deref(), intake)? {
        tip = Some(next);
        chain_started = true;
    }
    Some(tip.filter(|_| chain_started))
}

/// What the merge commit follows: the work's branch, and the phone's chain when the branch does not hold it already.
fn merge_parents<'a>(git: &Git, head: &'a Head, theirs: Option<&'a str>) -> Vec<&'a str> {
    let mut parents: Vec<&str> = head.oid.iter().map(String::as_str).collect();
    if let (Some(theirs), Some(ours)) = (theirs, head.oid.as_deref()) {
        if !is_ancestor(git, theirs, ours) {
            parents.push(theirs);
        }
    } else if let Some(theirs) = theirs {
        parents.push(theirs);
    }
    parents
}

/// What the merge writes on the work's branch, as changes over the tree the branch is at.
fn merge_changes(
    git: &Git,
    root: &Path,
    merged: &[(String, Option<Bytes>)],
    index: &Path,
    head: Option<&str>,
) -> Option<Vec<Change>> {
    let mut before = base_tree(git, index, head)?;
    let saved = saved_files(root, merged);
    changes_of(
        git,
        saved.iter().map(|(path, file)| (*path, file)),
        &mut before,
        false,
    )
}

/// The merge: the work's branch with what the merge wrote, joined to the phone's chain when it has one.
fn record_merge(
    git: &Git,
    root: &Path,
    intake: &Intake<'_>,
    head: Head,
    (theirs, lock): (Option<&str>, IndexLock),
) -> Option<String> {
    let parents = merge_parents(git, &head, theirs);
    let scratch = Scratch::new(git)?;
    let index = scratch.index();
    let changes = merge_changes(git, root, &intake.merged, &index, head.oid.as_deref())?;
    let already = head.oid.clone().unwrap_or_default();
    let joins = parents.len() > usize::from(head.oid.is_some());
    if changes.is_empty() && !joins {
        return Some(already);
    }
    stage_changes(git, &index, &changes)?;
    let tree = tree_of(git, &index)?;
    let subject = format!("Sincronizado con {}", intake.device);
    let marker = format!("Vivarium-Sync: {}", hash(intake.device.as_bytes()));
    let id = commit_tree(git, &tree, &parents, &[&subject, &marker], (None, None))?;
    let published = Prepared {
        head,
        id,
        changes,
        scratch,
    }
    .publish(git, lock, |_| {}, true)?;
    Some(published)
}

/// Records what a sync took in, in the history it holds, and says the commit the Mac's branch is at afterwards. None when git refused.
pub(crate) fn record_intake(root: &Path, held: Held, intake: &Intake<'_>) -> Option<String> {
    let Held { git, lock, head } = held;
    let theirs = side_chain(&git, root, intake)?;
    record_merge(&git, root, intake, head, (theirs.as_deref(), lock))
}
