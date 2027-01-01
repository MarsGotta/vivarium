//! The assistants Vivarium can ask, and whether each of them can answer.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// An AI the author has connected.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, PartialOrd, Ord, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum Model {
    Claude,
    Codex,
}

/// The connection that the official Claude Code CLI reports.
#[derive(Debug, Clone, Deserialize, Serialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum ClaudeStatus {
    Missing,
    Outdated,
    SignedOut,
    Connected { account: Option<String> },
    Error,
}

/// The authentication mode reported by the official Codex CLI.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum CodexStatus {
    Missing,
    SignedOut,
    Connected,
    Expired,
    Error,
}

/// Which of the two can answer now.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Connected {
    pub claude: bool,
    pub codex: bool,
}
