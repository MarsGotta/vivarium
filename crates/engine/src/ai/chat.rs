//! Work-owned chat history and the data exchanged with the desktop.

mod decision;
mod documents;
mod live;
mod orient;
mod run;
mod selection;
mod slot;
mod tools;

pub use documents::ChatPending;
pub(crate) use documents::DocumentDecision;
pub(super) use live::Plan as LivePlan;
pub(super) use run::Scope;
pub(crate) use run::{Kept, ProseProposal, Turn, TurnRecord, start, start_draft};
pub(crate) use selection::ChatAnchor;
pub(super) use slot::Slot;
pub(super) use tools::{call, definitions, graph, outline_tool};

use std::io;
use std::path::Path;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::agent::SentContext;
use crate::payload::ReviewSelection;
use crate::settings::Model;
use crate::store::{Directory, review::Sidecar};

pub(crate) const FOLDER: &str = ".vivarium/conversations";

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Conversation {
    #[ts(skip)]
    pub(crate) version: u8,
    pub id: String,
    pub title: String,
    pub updated_at: String,
    /// The model the author moved this conversation to; without it, the chat task's model answers.
    #[serde(default)]
    pub model: Option<Model>,
    pub turns: Vec<ChatTurn>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ChatTurn {
    pub id: String,
    pub branch: ChatBranch,
    pub quote: Option<String>,
    pub question: String,
    pub model: Option<String>,
    pub reading: Vec<String>,
    pub answer: String,
    pub stage: ChatStage,
    #[ts(type = "number | null")]
    pub reset_at: Option<u64>,
    pub proposals: Vec<ChatProposal>,
    pub branch_proposals: Vec<String>,
    #[ts(skip)]
    pub(crate) selection: Option<ReviewSelection>,
    #[ts(skip)]
    #[serde(default)]
    pub(crate) anchor: Option<ChatAnchor>,
    /// What the engine sent with this turn's question: the fixed layer's pieces and «dónde estás».
    #[serde(default)]
    pub sent: Option<SentContext>,
    /// The author asked the team to prepare itself with this question.
    #[ts(skip)]
    #[serde(default)]
    pub(crate) prepare: bool,
}

#[derive(Debug, Copy, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[serde(rename_all = "camelCase")]
pub enum ChatStage {
    Thinking,
    Done,
    Stopped,
    UsageLimit,
    Disconnected,
    Error,
    IntegrityError,
    /// Claude Code started with something Vivarium did not give it, so the answer was stopped.
    LaunchRefused,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ChatBranch {
    pub id: String,
    pub label: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ChatProposal {
    pub id: String,
    pub target: String,
    pub label: String,
    pub quote: String,
    pub replacement: String,
    pub rationale: String,
    pub status: ChatDecision,
    revision: String,
    #[serde(default)]
    pub(crate) field: Option<String>,
    #[serde(default)]
    pending: Option<ChatPending>,
    /// What the card proposes: a change to a document, or a plot decision the notebook does not hold.
    #[serde(default)]
    pub kind: ChatProposalKind,
}

/// What a chat card proposes.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum ChatProposalKind {
    /// An exact replacement in a document's body or a root's field.
    #[default]
    Document,
    /// A new entry of the work's notebook: a plot decision, with the whole file as its text.
    Decision,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, TS)]
#[serde(rename_all = "camelCase")]
pub enum ChatDecision {
    Open,
    Accepted,
    Rejected,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum ChatRequest {
    Send {
        conversation_id: Option<String>,
        branch_id: String,
        text: String,
        selection: Option<ReviewSelection>,
        /// Moves the conversation to this model, from this question on.
        model: Option<Model>,
        /// The panel the author has open, as the UI names it.
        panel: Option<String>,
        /// This question is «Preparar el equipo»: the team reads her notes and proposes its identity.
        #[serde(default)]
        prepare: Option<bool>,
    },
    Retry {
        conversation_id: String,
        /// Moves the conversation to this model before the failed turn runs again.
        model: Option<Model>,
        /// The panel the author has open, as the UI names it.
        panel: Option<String>,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum ChatAction {
    Accept {
        shown: Box<ChatProposal>,
        replacement: String,
    },
    /// Sets the card aside, with the reason she gave when she gave one.
    Reject {
        #[serde(default)]
        reason: Option<String>,
    },
}

#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ChatUpdate {
    pub work_id: String,
    pub conversation: Conversation,
}

impl Conversation {
    /// Opens an accepted proposal again, as the next revision of its id, after the author took it back.
    pub(crate) fn reopen(&mut self, id: &str) -> Option<String> {
        let proposal = self
            .turns
            .iter_mut()
            .flat_map(|turn| turn.proposals.iter_mut())
            .find(|proposal| proposal.id == id && proposal.status == ChatDecision::Accepted)?;
        let next = crate::roots::undo::next_id(id);
        proposal.id.clone_from(&next);
        proposal.status = ChatDecision::Open;
        proposal.pending = None;
        Some(next)
    }
}

/// Where an accepted proposal can be taken back.
#[derive(Debug, Deserialize, TS)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum UndoScope {
    Chat { conversation_id: String },
    Close { branch_id: String },
}

pub(crate) fn file(work: &Directory, id: &str) -> io::Result<Sidecar> {
    if id.len() != 36
        || !id
            .bytes()
            .all(|byte| byte.is_ascii_hexdigit() || byte == b'-')
    {
        return Err(io::Error::other("invalid conversation id"));
    }
    crate::store::review::read_sidecar(work, Path::new(FOLDER).join(format!("{id}.json")))
}

pub(crate) fn list(work: &Directory, active: Option<&str>) -> io::Result<Vec<Conversation>> {
    let entries = match work.entries(Path::new(FOLDER)) {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(error),
    };
    let mut conversations = entries
        .into_iter()
        .filter_map(|(name, folder)| {
            let id = name.to_str().filter(|_| !folder)?.strip_suffix(".json")?;
            read_conversation(work, id, active)
        })
        .collect::<Vec<_>>();
    // The moments, not their texts: a conversation written before is in UTC, and one written since in her own time.
    conversations.sort_by_cached_key(|conversation| {
        let moment = vivarium_core::instant_of(&conversation.updated_at);
        (std::cmp::Reverse(moment), conversation.id.clone())
    });
    Ok(conversations)
}

fn read_conversation(work: &Directory, id: &str, active: Option<&str>) -> Option<Conversation> {
    let mut conversation = file(work, id).ok()?.decode::<Conversation>().ok()??;
    if conversation.id != id || conversation.version != 1 {
        return None;
    }
    if let Some(turn) = conversation.turns.last_mut()
        && turn.stage == ChatStage::Thinking
        && active != Some(id)
    {
        turn.stage = ChatStage::Error;
    }
    Some(conversation)
}
