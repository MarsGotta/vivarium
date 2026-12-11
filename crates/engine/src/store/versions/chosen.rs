//! A version the author names. Like a cycle version it is built in a private index from one parent and
//! published with the same ref move, so the author's own index and working tree are never read by git.
//! It holds the branch's file as it is on disk, even when an earlier version already holds those bytes:
//! the marker in its message is what lists it for that branch.

use std::path::Path;

use super::named::scoped_path;
use super::{
    Git, Head, IndexLock, Prepared, SavedFile, Scratch, base_tree, changes_of, commit, inside,
    stage_changes, tree_of,
};
use crate::store::{Directory, hash};

/// What every named version's name starts with: the interface shows the name after it.
pub(crate) const PREFIX: &str = "Versión con nombre: ";

/// The line of a named version's message that lists it for `path`, a path inside the space.
pub(super) fn marker(path: &str) -> String {
    format!("Vivarium-Named: {}", hash(path.as_bytes()))
}

/// Records the saved bytes of `branch` as a version called `name`. None when the space keeps no
/// versions, git is busy or refuses, or the work changed while it was made.
pub(crate) fn record_named(
    root: &Path,
    work: &Directory,
    branch: &Path,
    name: &str,
    date: &str,
) -> Option<String> {
    record_with(root, work, branch, &format!("{PREFIX}{name}"), date, None)
}

/// Records `bytes` as the branch's file in a version called `subject`, or the file as it is saved
/// when there are none. It does not write the file: it keeps what the file does not hold, such as
/// the text another program replaced, or the text the author had typed and not saved.
pub(crate) fn record_with(
    root: &Path,
    work: &Directory,
    branch: &Path,
    subject: &str,
    date: &str,
    bytes: Option<Vec<u8>>,
) -> Option<String> {
    let git = Git::new(root);
    let scope = inside(root, work.path())?;
    if !git.keeps() || !git.idle() || !work.is_current() {
        return None;
    }
    let path = scoped_path(&scope, branch)?;
    let lock = IndexLock::new(&git)?;
    let bytes = match bytes {
        Some(bytes) => bytes,
        None => work.read(branch).ok()?,
    };
    let version = prepare(
        &git,
        work,
        &SavedFile::new(&work.path().join(branch), bytes),
        &path,
        subject,
        date,
    )?;
    version.publish(&git, lock, |_| {}, true)
}

fn prepare(
    git: &Git,
    work: &Directory,
    file: &SavedFile,
    path: &str,
    subject: &str,
    date: &str,
) -> Option<Prepared> {
    let head = Head::read(git)?;
    let scratch = Scratch::new(git)?;
    let index = scratch.index();
    let mut before = base_tree(git, &index, head.oid.as_deref())?;
    let changes = changes_of(git, [(path, file)], &mut before, true)?;
    stage_changes(git, &index, &changes)?;
    let tree = tree_of(git, &index)?;
    let id = commit(
        git,
        &tree,
        head.oid.as_deref(),
        subject,
        Some(&marker(path)),
        Some(date),
    )?;
    work.is_current().then_some(Prepared {
        head,
        id,
        changes,
        scratch,
    })
}
