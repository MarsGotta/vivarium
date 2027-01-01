//! What the history holds of a file: the versions that changed it, and the bytes each saved.

use std::collections::BTreeMap;
use std::path::Path;

use crate::store::git::Git;
use crate::store::version_names::AUTOMATIC;
use crate::store::versions::{Head, chosen, inside, is_object_id, owned, recovery_marker};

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

pub(super) fn version_of(id: &str, at: &str, subject: &str) -> Option<Version> {
    Some(Version {
        id: id.to_owned(),
        at: at.parse().ok()?,
        automatic: subject == AUTOMATIC,
        subject: subject.to_owned(),
    })
}
