//! A named version of every file of the space, taken before and after a migration. Like a cycle version
//! it is built in a private index from one parent and published with the same ref move, so the author's
//! own index and working tree are never read by git.

use std::collections::BTreeSet;
use std::path::Path;

use super::named::recorded;
use super::{
    Git, Head, IndexLock, Prepared, SavedFile, Scratch, base_tree, changes_of, commit, in_turn,
    inside, own_path, stage_changes, tree_of,
};
use crate::store::hash;

fn marker(key: &str) -> String {
    format!("Vivarium-Migration: {}", hash(key.as_bytes()))
}

/// Whether `id` is the snapshot `record_snapshot` made for `key`: a commit that carries its marker.
pub(crate) fn is_snapshot(root: &Path, key: &str, id: &str) -> bool {
    if !super::is_object_id(id) {
        return false;
    }
    Git::new(root)
        .read(
            &[
                "log",
                "-1",
                "--format=%H",
                "--fixed-strings",
                "--grep",
                &marker(key),
                id,
            ],
            &[],
        )
        .is_some_and(|found| String::from_utf8_lossy(&found).trim() == id)
}

/// Records `files` as the whole of the folders in `scope` (each ending in `/`): each one as it is, and every
/// file the parent version held inside them that is not among them as removed. Everything outside `scope`
/// is left as the parent had it. When the
/// snapshot named by `key` was already recorded, its identifier is returned and nothing is made again.
pub(crate) fn record_snapshot(
    root: &Path,
    subject: &str,
    key: &str,
    date: &str,
    scope: &[&str],
    files: &[SavedFile],
) -> Option<String> {
    let git = Git::new(root);
    if !git.keeps() || !git.idle() {
        return None;
    }
    let marker = marker(key);
    if let Some(saved) = recorded(&git, &Head::read(&git)?, &marker)? {
        return Some(saved);
    }
    let lock = in_turn(|| IndexLock::new(&git))?;
    let version = prepare(&git, root, subject, &marker, date, scope, files)?;
    version.publish(&git, lock, |_| {}, true)
}

/// What the parent version held inside `scope` that is not among `names`, with no dot-file or own file.
fn gone_from<V: Clone>(
    before: &std::collections::BTreeMap<Vec<u8>, V>,
    names: &BTreeSet<Vec<u8>>,
    scope: &[&str],
) -> Vec<(Vec<u8>, V)> {
    before
        .iter()
        .filter(|(path, _)| {
            !names.contains(*path)
                && !own_path(path)
                // A hidden file goes only when the scope names it exactly: it is then one the conversion made.
                && (scope.iter().any(|named| named.as_bytes() == path.as_slice())
                    || !path
                        .split(|byte| *byte == b'/')
                        .any(|part| part.starts_with(b".")))
                && scope
                    .iter()
                    .any(|folder| path.starts_with(folder.as_bytes()))
        })
        .map(|(path, entry)| (path.clone(), entry.clone()))
        .collect()
}

fn prepare(
    git: &Git,
    root: &Path,
    subject: &str,
    marker: &str,
    date: &str,
    scope: &[&str],
    files: &[SavedFile],
) -> Option<Prepared> {
    let head = Head::read(git)?;
    let scratch = Scratch::new(git)?;
    let index = scratch.index();
    let mut before = base_tree(git, &index, head.oid.as_deref())?;
    let wanted: Vec<(String, &SavedFile)> = files
        .iter()
        .filter_map(|file| Some((inside(root, &file.path)?, file)))
        .collect();
    let names: BTreeSet<Vec<u8>> = wanted
        .iter()
        .map(|(path, _)| path.as_bytes().to_vec())
        .collect();
    let gone = gone_from(&before, &names, scope);
    let mut changes = changes_of(
        git,
        wanted.iter().map(|(path, file)| (path.as_str(), *file)),
        &mut before,
        true,
    )?;
    changes.extend(gone.into_iter().map(|(path, entry)| super::Change {
        path,
        entry: None,
        before: Some(entry),
    }));
    stage_changes(git, &index, &changes)?;
    let tree = tree_of(git, &index)?;
    let id = commit(
        git,
        &tree,
        head.oid.as_deref(),
        subject,
        Some(marker),
        Some(date),
    )?;
    Some(Prepared {
        head,
        id,
        changes,
        scratch,
    })
}
