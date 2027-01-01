//! Who writes and decides: the author, one of her assistants or Vivarium itself.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Who wrote a comment or a thread message.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum CommentAuthor {
    /// An editorial model.
    Ai,
    /// The author of the work.
    Author,
    /// A deterministic continuity flag derived from a root’s former names.
    Vivarium,
}
