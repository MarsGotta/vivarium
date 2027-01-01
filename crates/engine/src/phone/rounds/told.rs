//! How a sync goes and how it ended, as the phone tells it.

use std::path::Path;

use serde::Serialize;
use ts_rs::TS;

use crate::base::error::EngineError;
use crate::base::trouble_log::{Line, Why, variant};
use crate::phone::link::ClientError;
use crate::phone::rounds::relative;
use crate::store::{self, Directory};

pub(crate) fn current(space: &Directory, path: &str) -> Option<Vec<u8>> {
    space.read(&relative(path)?).ok()
}

/// How far a sync has got, for a quiet line on a screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum SyncStage {
    /// Reading what changed here.
    Looking,
    /// Sending what the Mac lacks.
    Sending,
    /// The Mac is merging.
    Merging,
    /// Receiving what the Mac sent back.
    Receiving,
}

/// A step of a sync: `done` of `total` files in the stage.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
pub struct SyncProgress {
    /// The stage.
    pub stage: SyncStage,
    /// How many are done.
    pub done: u32,
    /// How many there are.
    pub total: u32,
}

/// What a sync did on the phone.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SyncReport {
    /// How many of the phone's changes the Mac took in.
    pub taken: u32,
    /// How many files the phone wrote from the Mac's, or took to the place they have there.
    pub received: u32,
    /// How many files the phone removed because the Mac had.
    pub removed: u32,
    /// How many texts wait for the author's choice.
    pub conflicts: u32,
    /// How many files or folders did not travel, or wait for another sync.
    pub left: u32,
    /// Whether the phone came with no base: the first copy.
    pub first_copy: bool,
    /// The Mac's commit the phone is based on now.
    pub commit: String,
    /// How many of what she decided on the phone the Mac wrote in its record: the conversations of trees she created and the other
    /// records the phone keeps for it.
    pub recorded: u32,
    /// How many parts had their notes taken in, both ways.
    pub notes: u32,
}

/// Why a sync did not finish. What was done stays done, and the next sync goes on from there.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum SyncError {
    /// The channel failed.
    #[error("{0}")]
    Link(ClientError),
    /// The Mac does not do it: `otherSpace`, `otherCopy`, `noSpace`, `noVersions`, `tooBig`, `path`, `busy` or `bad`.
    #[error("the Mac refused: {0}")]
    Refused(String),
    /// A file changed on the phone while it was being sent, or on the Mac while it was being received.
    #[error("a file changed in the middle of the sync")]
    Changed,
    /// The phone could not read or write.
    #[error("{0}")]
    Failed(String),
}

impl Why for SyncError {
    fn why(&self, line: Line) -> Option<Line> {
        Some(line.code(&variant(self)))
    }
}

impl From<ClientError> for SyncError {
    fn from(error: ClientError) -> Self {
        SyncError::Link(error)
    }
}

/// Says a stage has begun.
pub(crate) fn stage(progress: &(dyn Fn(SyncProgress) + Sync), stage: SyncStage) {
    progress(SyncProgress {
        stage,
        done: 0,
        total: 0,
    });
}

pub(crate) fn failed(error: impl std::fmt::Display) -> SyncError {
    SyncError::Failed(error.to_string())
}

/// A file, or a folder with all it holds, that did not travel, and why.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct LeftView {
    /// Its path in the space; empty for the whole space.
    pub path: String,
    /// Why, a word: `big`, `linked`, `unreadable`, `name`, `sameName`, `many`, `typing`, `open`, `twice`, `again` or `failed`.
    pub reason: String,
    /// Whether it is so on the Mac, and not on the phone.
    pub on_the_mac: bool,
}

/// What the author chose in a text both sides changed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SyncChoice {
    /// «Quedarme con la mía»: the phone's text stays and goes to the Mac.
    Mine,
    /// «Quedarme con la del Mac»: the Mac's text replaces the phone's.
    Mac,
}

/// The text waiting for a choice at `path`, and the others that wait.
pub(crate) fn take_held(
    root: &Path,
    path: &str,
) -> Result<(store::Held, Vec<store::Held>), EngineError> {
    let mut held = store::held(root)?;
    let at = held
        .iter()
        .position(|item| item.path == path)
        .ok_or_else(|| EngineError::NotFound(path.to_owned()))?;
    let item = held.remove(at);
    Ok((item, held))
}

pub(crate) fn count(many: usize) -> u32 {
    u32::try_from(many).unwrap_or(u32::MAX)
}
