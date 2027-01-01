//! What the interface is told of this domain: the types it receives and sends.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::store::decisions::CloseStatus;
use crate::voice::payload::VoiceChange;
use crate::writing::comments::CommentRange;

/// The provider running the prepublication consistency phase.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum ConsistencyProvider {
    Codex,
    Claude,
}

/// A stage derived from Claude's protocol, without passing raw model output to the interface.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum ReviewStage {
    /// A review stopped at the author’s request.
    Cancelled,
    ReadingBranch,
    ReadingContext,
    Reviewing,
    Done,
    Missing,
    Outdated,
    SignedOut,
    McpUnavailable,
    /// The part under review could not be read, even when the model read it once more.
    Unreadable,
    UsageLimit,
    IntegrityError,
    Error,
}

/// The saved revision and UTF-16 ranges the author chose to review.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ReviewSelection {
    pub revision: String,
    pub ranges: Vec<CommentRange>,
}

/// A reply to an open comment, or a request to send a message already stored with it.
#[derive(Debug, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct DiscussionRequest {
    pub revision: String,
    pub id: String,
    pub text: Option<String>,
}

/// Why the consistency check was made by Claude.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum SameModelReason {
    /// Codex is not installed or not signed in.
    CodexOff,
    /// Codex's ChatGPT session expired.
    CodexExpired,
    /// Codex was started and could not finish.
    CodexFailed,
    /// The author chose Claude for the consistency check.
    Chosen,
}

/// Progress belongs to the branch that started the run, even while the author navigates.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ReviewProgress {
    pub work_id: String,
    pub branch_id: String,
    pub stage: ReviewStage,
    pub comment_id: Option<String>,
    pub lens: Option<String>,
    pub comments_by_lens: Vec<u32>,
    /// Which of the kit's readings this is, when the author asked for one.
    pub reading: Option<String>,
    pub provider: Option<ConsistencyProvider>,
    pub fallback: bool,
    /// The run is the independent second reading before a part is approved.
    pub second_reading: bool,
    /// Why Claude did the consistency check, when it did; the check is then by the model that may
    /// have written the text.
    pub same_model_reason: Option<SameModelReason>,
    /// When the usage limit that stopped the review is lifted, in seconds since 1970, when Claude said.
    #[ts(type = "number | null")]
    pub reset_at: Option<u64>,
}

/// The published branch and proposals displayed in its cycle close.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct CycleClose {
    /// The branch's recorded publication date, when present.
    pub published: Option<String>,
    /// The label of the branch's immediate parent, when it has one.
    pub parent: Option<String>,
    /// The subject of the close's named version.
    pub version: String,
    /// Whether the space keeps versions.
    pub keeps_versions: bool,
    /// Whether an existing close can be resumed without another run.
    pub prepared: bool,
    /// The kit's name for the plan of the episode, when the kit has one.
    pub plan_label: Option<String>,
    /// The proposals received so far.
    pub proposals: Vec<CloseProposal>,
}

/// What a close proposal changes.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum CloseKind {
    /// A root's text, or the work's where-we-are.
    #[default]
    Root,
    /// The plan of the part's episode: what is still to decide.
    Plan,
    /// One dated entry in the practice log of the author space.
    Practice,
    /// What a character moves in the part, written in the part's own front matter.
    Function,
    /// Someone who finds something out in the part, written in that root's «Quién lo sabe».
    Discovery,
}

impl CloseKind {
    /// The word the records of the close and of the assistants hold for it.
    pub(crate) fn word(self) -> &'static str {
        match self {
            Self::Root => "root",
            Self::Plan => "plan",
            Self::Practice => "practice",
            Self::Function => "function",
            Self::Discovery => "discovery",
        }
    }
}

/// Who finds out what a discovery proposal is about, and how far.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct FoundOut {
    /// As the root's header writes the person: a path from the root, or `reader`.
    pub who: String,
    /// The person's name; none for who reads.
    pub name: Option<String>,
    /// Whether they know it now, rather than only suspect it.
    pub knows: bool,
    /// The note that links the sentence to the part.
    pub note: String,
}

/// An exact edit proposed for the author to decide.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct CloseProposal {
    /// Identifies this proposal in the close and the decision log.
    pub id: String,
    /// Work-relative file identifier.
    pub target: String,
    /// The root's title, when this proposal is for a root.
    pub title: Option<String>,
    /// The root's type label, when known to the kit.
    pub root_type: Option<String>,
    /// The heading surrounding the quote, when present.
    pub section: Option<String>,
    /// Exact saved text that the replacement would change.
    pub quote: String,
    /// The replacement initially proposed by the agent.
    pub replacement: String,
    /// The author's replacement when they edited and accepted the proposal.
    pub edited: Option<String>,
    /// The author's decision, if any.
    pub status: CloseStatus,
    /// What the proposal changes in the author's voice, when it is a voice proposal.
    #[serde(default)]
    pub voice: Option<VoiceChange>,
    /// What the proposal changes.
    #[serde(default)]
    pub kind: CloseKind,
    /// For a plan proposal, what is still left to decide, as the card shows it.
    #[serde(default)]
    pub note: Option<String>,
    /// For a discovery proposal, who finds it out.
    #[serde(default)]
    pub found: Option<FoundOut>,
    /// The AI whose run proposed it, as its conversations name it; none in a close that did not keep it.
    #[serde(default)]
    pub by: Option<String>,
}

/// The decision the author makes on a close proposal.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum CloseDecision {
    /// Apply the proposal, optionally with the author's wording.
    Accept {
        /// The author's replacement if they made an edit.
        edited: Option<String>,
    },
    /// Decline the proposal.
    Reject {
        /// The author's reason in their own words, if provided.
        reason: Option<String>,
    },
}
