//! What the author can do to a root beyond editing it: relate it, retire it, give it a type,
//! decide what the AI proposed for it, and see what it knows.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::ai::chat::ChatProposal;
use crate::payload::{CloseProposal, RootView};

/// Why a root's header cannot be used.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum RootFault {
    /// The header reads but names no type: the author can choose one.
    MissingType,
    /// The header does not read: only the author's editor can fix it.
    Unreadable,
}

impl From<vivarium_core::HeaderFault> for RootFault {
    fn from(fault: vivarium_core::HeaderFault) -> Self {
        match fault {
            vivarium_core::HeaderFault::MissingType => Self::MissingType,
            vivarium_core::HeaderFault::Unreadable => Self::Unreadable,
        }
    }
}

/// The root a new relation made, or the one the pair already had.
#[derive(Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct NewRelation {
    /// The relationship root, open.
    pub view: RootView,
    /// Whether the pair already had this relationship, so nothing was written.
    pub existing: bool,
}

/// One field of a new root the AI filled in.
#[derive(Debug, Clone, Serialize, Deserialize, TS, schemars::JsonSchema)]
pub struct FilledField {
    /// The kit's key for the field.
    pub key: String,
    /// The text the AI proposes for it.
    pub value: String,
}

/// What the AI proposes for a root the author is creating. Nothing of it is written.
#[derive(Debug, Clone, Serialize, Deserialize, TS, schemars::JsonSchema)]
pub struct RootFill {
    /// Values for the type's text fields.
    pub fields: Vec<FilledField>,
    /// A short text for the root's body, in the author's language.
    pub prose: String,
}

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

pub(crate) fn declarations(config: &ts_rs::Config) -> [String; 7] {
    [
        RootFault::decl(config),
        NewRelation::decl(config),
        FilledField::decl(config),
        RootFill::decl(config),
        ChatRootProposal::decl(config),
        CloseRootProposal::decl(config),
        RootProposals::decl(config),
    ]
}
