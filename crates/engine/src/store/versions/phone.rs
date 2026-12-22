//! The Mac's side of a phone's sync, in git. The phone's versions are recorded on a side chain that starts where the phone's base
//! was, each with its own time and name; the phone's current state follows; and one merge commit joins that chain to the work's
//! branch with the text the merge gave. Like every version here it is built in a private index and published with one ref move, so
//! the author's own index and working tree are never read by git.
//!
//! Commits are made of nothing but their trees, parents, messages and dates, so asking for the same sync twice makes the same
//! commits: a request that was answered and lost is answered again without recording anything twice.

use std::path::Path;

use super::chosen;
use super::{
    Change, Git, Head, IndexLock, Prepared, SavedFile, Scratch, Writing, base_tree, changes_of,
    identity, own_identity, stage_changes, text, tree_of,
};
use std::sync::Arc;

use crate::store::hash;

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

/// The commit the work's branch is at: empty when it has none yet, none when the space keeps no versions.
pub(crate) fn head_commit(root: &Path) -> Option<String> {
    let git = Git::new(root);
    if !git.keeps() {
        return None;
    }
    Some(Head::read(&git)?.oid.unwrap_or_default())
}

/// A file as the commit `commit` holds it.
pub(crate) fn text_at(root: &Path, commit: &str, path: &str) -> Option<Vec<u8>> {
    if !super::is_object_id(commit) {
        return None;
    }
    Git::new(root).read(&["cat-file", "blob", &format!("{commit}:./{path}")], &[])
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
}

/// The files of a commit as git's staging takes them.
fn saved_files<'a>(root: &Path, files: &'a [(String, Option<Bytes>)]) -> Vec<(&'a str, SavedFile)> {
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

/// Records a commit of `tree` over `parents` under the Mac's own identity, and says its id.
fn commit_tree(
    git: &Git,
    tree: &str,
    parents: &[&str],
    messages: &[&str],
    date: Option<&str>,
) -> Option<String> {
    let who = identity(git, own_identity());
    let mut args = vec!["commit-tree", tree];
    for parent in parents {
        args.extend(["-p", parent]);
    }
    for message in messages {
        args.extend(["-m", message]);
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
    commit_tree(git, &tree, parents, &messages, date).map(Some)
}

/// The version of the phone's that `taken` describes, on top of `tip`.
fn commit_taken(
    git: &Git,
    root: &Path,
    tip: Option<&str>,
    taken: &Taken,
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
        },
    )
}

/// The chain of the phone's own history: its versions, then its current state. None inside when the phone gave nothing.
fn side_chain(git: &Git, root: &Path, intake: &Intake<'_>) -> Option<Option<String>> {
    let mut tip: Option<String> = known(git, intake.base_commit);
    let mut chain_started = false;
    for taken in &intake.snapshots {
        tip = commit_taken(git, root, tip.as_deref(), taken)?;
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
    let id = commit_tree(git, &tree, &parents, &[&subject, &marker], None)?;
    let published = Prepared {
        head,
        id,
        changes,
        scratch,
    }
    .publish(git, lock, |_| {}, true)?;
    Some(published)
}

/// Records what a sync took in, and says the commit the Mac's branch is at afterwards. None when git refused: nothing of the
/// author's was changed, and the sync is asked again.
pub(crate) fn record_intake(root: &Path, intake: &Intake<'_>) -> Option<String> {
    let git = Git::new(root);
    if !git.keeps() || !git.idle() {
        return None;
    }
    let lock = IndexLock::new(&git)?;
    let head = Head::read(&git)?;
    let theirs = side_chain(&git, root, intake)?;
    record_merge(&git, root, intake, head, (theirs.as_deref(), lock))
}
