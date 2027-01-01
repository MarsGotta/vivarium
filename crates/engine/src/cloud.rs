//! The copy in the cloud, as git sees it: a private remote of the space's own repository. Nothing here ever forces a push or writes
//! over what the copy holds. What git prints is read only to tell one refusal from another, and is never shown or kept.

pub(crate) mod api;
mod both;
mod contradicted;
mod download;
mod empty_phone;
pub(crate) mod event;
mod files;
mod free;
pub(crate) mod github;
pub(crate) mod hidden;
mod history;
mod image;
mod join;
#[cfg(test)]
mod join_front;
#[cfg(test)]
mod join_rule;
pub(crate) mod land;
mod landing;
mod look;
mod orphans;
pub(crate) mod payload;
pub(crate) mod places;
mod questions;
pub(crate) mod sign_in;
mod spellings;
mod things;
mod transport;
mod union;
mod unwritten;

pub(crate) use crate::store::device::{Settings, forget, save, settings};
pub(crate) use download::{
    Download, begin as begin_download, is_stopped, pending_download_if, reach as download_reach,
    set_stopped,
};
pub(crate) use empty_phone::replace_the_mark;
pub use files::CloudLeftWhy;
pub(crate) use files::{LeftOut, SPACE_MARK, Sweep, is_space, sweep, uploads};
pub(crate) use free::{ROOT_MOST, as_expected, beside_free, holds, identity_at};
pub(crate) use history::{
    Commit, Joining, brought, commits, device_of, devices, file_at, ids_at, joinings, mark_of,
    readable, removed_trees, stamp, text_at, tree_files, waiting,
};
pub use history::{FileChange, FileChangeKind, FileJoined, FileLevel, FileSummary, SummaryKind};
pub(crate) use image::image;
pub(crate) use join::{Asker, Join, Side, contest, join, meet, past_states, texts};
pub(crate) use landing::{Landing, drop_landing, landing, save_landing};
pub(crate) use questions::{Holding, Question, QuestionKind, askable, questions, showable, shown};
pub(crate) use things::taken_with;
pub(crate) use transport::{Found, Tip, heads, probe};
#[cfg(test)]
pub(crate) use unwritten::HASH_FAILS;
pub(crate) use unwritten::{Disk, Unwritten, Waiting, save_unwritten, unwritten};

use crate::store::git::{Git, Writing};

/// The copy's tracking ref: the last commit of the copy this repository has seen.
pub(crate) const TRACKED: &str = "refs/vivarium/cloud";
/// The branch the copy keeps the work on.
pub(crate) const BRANCH: &str = "refs/heads/main";
/// One ref per device, each with when it last caught up.
const DEVICES: &str = "refs/vivarium/devices/";

/// The biggest file the copy takes. The engine's tests have a small one, so that they pass it without writing hundreds of megabytes.
pub(crate) const MAX_UPLOAD: u64 = if cfg!(test) {
    64 * 1024
} else {
    100 * 1024 * 1024
};

/// The commit a ref of the space is at.
pub(crate) fn commit_at(git: &Git, reference: &str) -> Option<String> {
    let commit = format!("{reference}^{{commit}}");
    git.read(&["rev-parse", "--verify", "--quiet", &commit], &[])
        .map(line)
}

/// Forgets what was last seen of a copy, before another one is connected.
pub(crate) fn untrack(git: &Git) {
    git.write(&["update-ref", "-d", TRACKED], &[], Writing::default());
}

/// Points a ref of Vivarium's own, or a branch being brought, at a commit.
pub(crate) fn point(git: &Git, reference: &str, commit: &str) -> Option<()> {
    git.write(&["update-ref", reference, commit], &[], Writing::default())
        .map(drop)
}

/// The nearest commit both histories hold; none when they share nothing.
pub(crate) fn merge_base(git: &Git, one: &str, other: &str) -> Option<String> {
    git.read(&["merge-base", one, other], &[]).map(line)
}

/// Whether `older` is in the history of `newer`.
pub(crate) fn holds_commit(git: &Git, newer: &str, older: &str) -> bool {
    git.read(&["merge-base", "--is-ancestor", older, newer], &[])
        .is_some()
}

fn line(bytes: Vec<u8>) -> String {
    String::from_utf8_lossy(&bytes).trim().to_owned()
}
