//! A comment as the leaves of a part hold it and as the screens read it.

use serde::{Deserialize, Serialize};
use ts_rs::TS;
use vivarium_core::{CommentSpan, Quote};

use crate::base::assistants::Model;
use crate::base::who::CommentAuthor;
use crate::kit::CommentLabel;
use crate::store::decisions::CommentReason;
use crate::text::payload::Block;

/// How the author resolved a comment.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum CommentStatus {
    /// Still open.
    Open,
    /// Proposal accepted.
    Accepted,
    /// Comment declined.
    Rejected,
    /// Closed by the author without applying or declining it.
    Resolved,
}

/// A message saved with the comment.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
pub struct CommentMessage {
    /// Who wrote it.
    pub author: CommentAuthor,
    /// Its text.
    pub text: String,
    /// When it was written.
    pub at: String,
    /// The model that answered, for a message of the AI that says so.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub model: Option<Model>,
}

/// A version 1 comment as recorded in a leaves file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Comment {
    /// The comment's identifier.
    pub id: String,
    /// Who wrote the comment.
    pub author: CommentAuthor,
    /// Its editorial label, if any.
    pub label: Option<CommentLabel>,
    /// The work-relative root contradicted by this comment, if supplied.
    #[serde(default)]
    pub root: Option<String>,
    /// The original quote.
    pub quote: String,
    /// Context before the quote.
    pub prefix: String,
    /// Context after the quote.
    pub suffix: String,
    /// The rationale or personal note.
    pub rationale: String,
    /// The suggested replacement, if any.
    pub proposal: Option<String>,
    /// Whether the proposal from a discussion replaced an earlier one.
    /// Absent when the proposal did not come from a discussion.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub proposal_updated: Option<bool>,
    /// Whether the author has made a decision.
    pub status: CommentStatus,
    /// Why the author declined it, if given.
    pub reason: Option<CommentReason>,
    /// When it was created.
    pub created_at: String,
    /// The model that left it, for a comment of the AI that says so.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub model: Option<Model>,
    /// Whether the second reading left it, the one made before a part is approved. Absent when it did not.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub second_reading: Option<bool>,
    /// Messages recorded with it.
    #[serde(default)]
    pub thread: Vec<CommentMessage>,
}

impl Comment {
    pub(super) fn pending_reply(&self) -> Option<&str> {
        self.thread
            .last()
            .filter(|last| last.author == CommentAuthor::Author)
            .map(|last| last.text.as_str())
    }

    pub(super) fn can_resend(&self) -> bool {
        self.pending_reply().is_some()
            || (self.author == CommentAuthor::Author && self.thread.is_empty())
    }

    pub(super) fn original_anchor(&self) -> Quote {
        Quote {
            quote: self.quote.clone(),
            prefix: self.prefix.clone(),
            suffix: self.suffix.clone(),
        }
    }
}

/// A range in one editor paragraph, measured in UTF-16 code units.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct CommentRange {
    /// The paragraph's id.
    pub block_id: String,
    /// First code unit.
    pub start: u32,
    /// One past the last code unit.
    pub end: u32,
}

impl From<CommentSpan> for CommentRange {
    fn from(span: CommentSpan) -> Self {
        Self {
            block_id: span.block_id,
            start: span.start,
            end: span.end,
        }
    }
}

impl From<CommentRange> for CommentSpan {
    fn from(range: CommentRange) -> Self {
        Self {
            block_id: range.block_id,
            start: range.start,
            end: range.end,
        }
    }
}

/// Where a comment is after the author's editor edits. An empty set means detached.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
pub struct CommentPlacement {
    /// The comment's id.
    pub id: String,
    /// The ranges still covering the quote.
    pub ranges: Vec<CommentRange>,
}

/// Comment positions and the acceptance checkpoint held by the editor's undo history.
#[derive(Debug, Deserialize, TS)]
pub struct CommentEditState {
    /// Where the open comments are in the edited document.
    pub placements: Vec<CommentPlacement>,
    /// The revision recorded at an acceptance boundary, when one is in the editor history.
    pub checkpoint: Option<String>,
}

/// One card as the editor and panel read it.
#[derive(Debug, Clone, Serialize, TS)]
pub struct CommentCard {
    /// The saved comment.
    pub comment: Comment,
    /// Each paragraph range it highlights. An open comment without ranges is detached.
    pub ranges: Vec<CommentRange>,
}

/// An action the author takes on the review.
#[derive(Debug, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum CommentAction {
    /// Keep a private note on the selection.
    Note {
        /// The id for this note.
        id: String,
        /// The current selection.
        ranges: Vec<CommentRange>,
        /// The note.
        text: String,
    },
    /// Accept a proposed replacement at the shown anchor.
    Accept {
        /// The open comment.
        id: String,
        /// The anchor as shown.
        ranges: Vec<CommentRange>,
        /// The original text shown on the card.
        quote: String,
        /// The replacement shown on the card.
        proposal: String,
        /// The author's edited wording, when accepting from the chat card.
        #[ts(optional)]
        replacement: Option<String>,
    },
    /// Close a comment without applying or rejecting it.
    Resolve {
        /// The open comment.
        id: String,
    },
    /// Remove a comment's record from the work. The prose is never touched.
    Delete {
        /// The comment, open or not.
        id: String,
    },
    /// Reject a comment.
    Reject {
        /// The open comment.
        id: String,
        /// The replacement shown on the card, if it had one.
        proposal: Option<String>,
        /// The reason, if selected.
        reason: Option<CommentReason>,
    },
}

/// The review and branch after an action.
#[derive(Debug, Serialize, TS)]
pub struct CommentReceipt {
    /// The updated branch revision.
    pub revision: String,
    /// Reading time when acceptance changed the prose.
    pub reading_minutes: Option<u32>,
    /// Updated cards in prose order.
    pub cards: Vec<CommentCard>,
    /// The updated editor document, if acceptance changed the prose.
    pub blocks: Option<Vec<Block>>,
    /// Whether a pending decision still needs to finish writing its record.
    pub recorded: bool,
}
