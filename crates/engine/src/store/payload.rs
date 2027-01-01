//! What the interface is told of this domain: the types it receives and sends.

use serde::Serialize;
use ts_rs::TS;

/// What came of asking to save a named version.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum NamedOutcome {
    /// The version was recorded.
    Saved,
    /// The branch already has a version with that name.
    NameTaken,
    /// The space keeps no versions.
    NotKept,
    /// Git was busy, so nothing was recorded: asking again may work.
    Busy,
}

/// A version that changed a branch's file.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct VersionInfo {
    /// A token for the version, opaque to the UI: it is never shown.
    pub id: String,
    /// When it was made, in seconds since 1970.
    pub at: u32,
    /// Its name: the first line of its message.
    pub subject: String,
    /// Whether Vivarium recorded it by itself, after a pause, at a close or on leaving. When not, it
    /// has a name of its own.
    pub automatic: bool,
}

/// What the Versions tab lists for a branch.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct VersionList {
    /// When the branch's file last changed, in seconds since 1970.
    pub modified_at: u32,
    /// The versions that changed the branch's file, newest first.
    pub versions: Vec<VersionInfo>,
    /// Whether some text the author saved is in no version, because the branch it was saved on was
    /// switched away from, or gone, before the pause and could not take it without risk.
    pub left_out: bool,
}
