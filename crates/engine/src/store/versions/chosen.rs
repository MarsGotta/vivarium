//! A version the author names. Like a cycle version it is built in a private index from one parent and
//! published with the same ref move, so the author's own index and working tree are never read by git.
//! It holds the branch's file as it is on disk, even when an earlier version already holds those bytes:
//! the marker in its message is what lists it for that branch.

use std::path::{Path, PathBuf};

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
    let file = SavedFile::new(&work.path().join(branch), bytes);
    let version = prepare(&git, work, &[(path, file)], (subject, date), true)?;
    version.publish(&git, lock, |_| {}, true)
}

/// Records in one version called `subject` what the files of a work hold now, each with its bytes, or none when it is gone. Like
/// `record_with` it does not write them, and lists the version for each of them. A file that is as the last version has it is left out.
pub(crate) fn record_together(
    root: &Path,
    work: &Directory,
    files: &[(PathBuf, Option<Vec<u8>>)],
    subject: &str,
    date: &str,
) -> Option<String> {
    let git = Git::new(root);
    let scope = inside(root, work.path())?;
    if files.is_empty() || !git.keeps() || !git.idle() || !work.is_current() {
        return None;
    }
    let files: Vec<(String, SavedFile)> = files
        .iter()
        .filter_map(|(path, bytes)| {
            let whole = work.path().join(path);
            let file = match bytes {
                Some(bytes) => SavedFile::new(&whole, bytes.clone()),
                None => SavedFile::removed(&whole),
            };
            Some((scoped_path(&scope, path)?, file))
        })
        .collect();
    let lock = IndexLock::new(&git)?;
    let version = prepare(&git, work, &files, (subject, date), false)?;
    version.publish(&git, lock, |_| {}, true)
}

fn prepare(
    git: &Git,
    work: &Directory,
    files: &[(String, SavedFile)],
    (subject, date): (&str, &str),
    unchanged: bool,
) -> Option<Prepared> {
    let head = Head::read(git)?;
    let scratch = Scratch::new(git)?;
    let index = scratch.index();
    let mut before = base_tree(git, &index, head.oid.as_deref())?;
    let named = files.iter().map(|(path, file)| (path.as_str(), file));
    let changes = changes_of(git, named, &mut before, unchanged)?;
    if changes.is_empty() {
        return None;
    }
    stage_changes(git, &index, &changes)?;
    let tree = tree_of(git, &index)?;
    let changed = |path: &str| changes.iter().any(|change| change.path == path.as_bytes());
    let markers: Vec<String> = files
        .iter()
        .filter(|(path, _)| changed(path))
        .map(|(path, _)| marker(path))
        .collect();
    let id = commit(
        git,
        &tree,
        head.oid.as_deref(),
        subject,
        Some(&markers.join("\n")),
        Some(date),
    )?;
    work.is_current().then_some(Prepared {
        head,
        id,
        changes,
        scratch,
    })
}
