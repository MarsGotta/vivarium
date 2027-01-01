//! What the AI has proposed for one root and the author has yet to decide, as the interface reads it.

use serde::Serialize;
use ts_rs::TS;

use crate::team::chat::ChatProposal;
use crate::team::payload::CloseProposal;

/// A chat proposal aimed at a root that the author has not decided.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ChatRootProposal {
    /// The conversation that holds it.
    pub conversation_id: String,
    /// The proposal as the chat shows it.
    pub proposal: ChatProposal,
    /// The part the question was about, or none when it was about the whole work.
    pub part: Option<String>,
    /// The AI that proposed it, as its answer names it.
    pub by: String,
    /// Whether the part it comes from is not published, so what it adds will be a draft.
    pub draft: bool,
}

/// A close proposal aimed at a root that the author has not decided.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct CloseRootProposal {
    /// The part whose close holds it.
    pub branch_id: String,
    /// The proposal as the close shows it.
    pub proposal: CloseProposal,
    /// Whether the part it comes from is not published, so what it adds will be a draft.
    pub draft: bool,
}

/// Everything the AI has proposed for one root and the author has yet to decide.
#[derive(Debug, Clone, Default, Serialize, TS)]
pub struct RootProposals {
    /// From the chat.
    pub chat: Vec<ChatRootProposal>,
    /// From the close of a part.
    pub close: Vec<CloseRootProposal>,
}

/// The types the interface reads of these proposals.
pub(crate) fn declarations(config: &ts_rs::Config) -> [String; 3] {
    [
        ChatRootProposal::decl(config),
        CloseRootProposal::decl(config),
        RootProposals::decl(config),
    ]
}
