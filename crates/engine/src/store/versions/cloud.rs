//! Publishing what was joined with the copy: one commit over this device's branch and the copy's, built in a private index like
//! every version, and published with one move of the branch. The author's index and working tree are not read by git.

use std::path::Path;

use super::phone::{Bytes, Held, commit_tree, saved_files};
use super::{Prepared, Scratch, base_tree, changes_of, chosen, stage_changes, tree_of};
use crate::store::version_names;

/// The copy's version that is being taken in.
pub(crate) struct Theirs<'a> {
    pub(crate) commit: &'a str,
    /// Whether this device's history is wholly in it: then the branch only moves up to it.
    pub(crate) ahead: bool,
    /// The device that made it.
    pub(crate) device: &'a str,
    /// The texts both changed, whose version of the copy stays listed among their versions.
    pub(crate) kept: &'a [&'a str],
}

/// The commit that says where each of the texts both changed was on the other device, so that its versions list it: a history of
/// one file otherwise passes over a side that joining did not take.
fn kept_side(held: &Held, theirs: &Theirs<'_>) -> Option<String> {
    if theirs.kept.is_empty() {
        return Some(theirs.commit.to_owned());
    }
    let tree = format!("{}^{{tree}}", theirs.commit);
    let tree = held.git().read(&["rev-parse", &tree], &[])?;
    let tree = String::from_utf8(tree).ok()?;
    let subject = version_names::kept_from(theirs.device);
    let markers: Vec<String> = theirs
        .kept
        .iter()
        .map(|path| chosen::marker(path))
        .collect();
    let mut messages = vec![subject.as_str()];
    messages.extend(markers.iter().map(String::as_str));
    commit_tree(
        held.git(),
        tree.trim(),
        &[theirs.commit],
        &messages,
        (None, Some(theirs.device)),
    )
}

/// Moves the branch to hold `written`, the files the join wrote as they are now, joined to the copy's version.
pub(crate) fn record_join(
    root: &Path,
    held: Held,
    theirs: &Theirs<'_>,
    written: &[(String, Option<Bytes>)],
) -> Option<String> {
    let kept = kept_side(&held, theirs)?;
    let (git, lock, head) = held.parts();
    let scratch = Scratch::new(&git)?;
    let index = scratch.index();
    let mut before = base_tree(&git, &index, head.oid.as_deref())?;
    let saved = saved_files(root, written);
    let changes = changes_of(
        &git,
        saved.iter().map(|(path, file)| (*path, file)),
        &mut before,
        false,
    )?;
    stage_changes(&git, &index, &changes)?;
    let id = match &head.oid {
        Some(ours) if !theirs.ahead => {
            let tree = tree_of(&git, &index)?;
            let subject = version_names::brought_from(theirs.device);
            commit_tree(&git, &tree, &[ours, &kept], &[&subject], (None, None))?
        }
        _ => theirs.commit.to_owned(),
    };
    Prepared {
        head,
        id,
        changes,
        scratch,
    }
    .publish(&git, lock, |_| {}, true)
}
