//! What a paired phone asks of its Mac's editorial team, and what the Mac answers. Claude Code and Codex never run on the phone: the
//! phone sends what the author asked, the Mac runs its team with Vivarium's tools on its own copy (the same engine paths the
//! desktop's chat and drafts use), and what comes back is read, never applied, until the author decides.
//!
//! The requests ride the hub's channel as one step each. A run's progress is read by asking again (`Watch`), which waits a few
//! seconds for news, so a phone that loses the connection loses nothing: the run goes on on the Mac and the next `Watch` finds it.
//! Every request that starts something carries the phone's own id, and the Mac answers a second request with the same id by
//! naming what the first started, so a request that was answered and lost is never run twice.

use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::ai::chat::{ChatAction, ChatRequest};
use crate::engine::DraftAction;

/// What the phone asks.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(
    tag = "type",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum AiCall {
    /// A chat message (or the retry of a failed one), with the context the desktop chat sends: the part, her selection and the
    /// panel she has open. `id` is the phone's own id for this request.
    Send {
        /// The phone's id for this request.
        id: String,
        /// The work the conversation belongs to.
        work_id: String,
        /// The message, as the desktop sends it.
        request: ChatRequest,
    },
    /// Where a conversation's run stands, once it is past `seen`; waits a few seconds for news.
    Watch {
        /// The work.
        work_id: String,
        /// The conversation.
        conversation_id: String,
        /// The last version the phone has.
        seen: u64,
    },
    /// The conversations of a work, as saved.
    Conversations {
        /// The work.
        work_id: String,
    },
    /// One conversation, as saved.
    Conversation {
        /// The work.
        work_id: String,
        /// The conversation.
        conversation_id: String,
    },
    /// The author accepts, rejects or sets aside one proposal of a conversation: the Mac's engine writes it, as on the desktop.
    Decide {
        /// The work.
        work_id: String,
        /// The conversation.
        conversation_id: String,
        /// The proposal.
        proposal_id: String,
        /// What she decided, with the exact text she accepts.
        action: ChatAction,
    },
    /// Stops the reply being written.
    Stop {
        /// The work.
        work_id: String,
        /// The conversation.
        conversation_id: String,
    },
    /// A step of the draft the AI writes for a part: asking for one, again, restoring, accepting or discarding. `id` is the
    /// phone's own id for this request.
    Draft {
        /// The phone's id for this request.
        id: String,
        /// The work.
        work_id: String,
        /// The part.
        branch_id: String,
        /// What she asks of the draft.
        action: DraftAction,
    },
    /// What the part's draft holds now.
    DraftState {
        /// The work.
        work_id: String,
        /// The part.
        branch_id: String,
    },
}

impl AiCall {
    /// The phone's id of a request that starts something, which the Mac remembers.
    #[must_use]
    pub fn request_id(&self) -> Option<&str> {
        match self {
            Self::Send { id, .. } | Self::Draft { id, .. } => Some(id),
            _ => None,
        }
    }

    /// Gives the request its id, when it is one that starts something.
    pub fn with_id(&mut self, new: &str) {
        if let Self::Send { id, .. } | Self::Draft { id, .. } = self {
            new.clone_into(id);
        }
    }

    /// The work the request is about.
    #[must_use]
    pub fn work(&self) -> &str {
        match self {
            Self::Send { work_id, .. }
            | Self::Watch { work_id, .. }
            | Self::Conversations { work_id }
            | Self::Conversation { work_id, .. }
            | Self::Decide { work_id, .. }
            | Self::Stop { work_id, .. }
            | Self::Draft { work_id, .. }
            | Self::DraftState { work_id, .. } => work_id,
        }
    }
}

/// What the Mac answers. Each payload is the desktop's own JSON for it, typed in `ui/src/engine/bindings.ts`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum AiReply {
    /// A run started, or the request was already known and this is what it started.
    #[serde(rename_all = "camelCase")]
    Started {
        /// The conversation the run writes in (`draft` for a draft).
        conversation_id: String,
        /// The Mac had this request already and started nothing new.
        repeated: bool,
    },
    /// Where a run stands: `conversation` as it is now, `version` to ask past, `done` when no more will come.
    #[serde(rename_all = "camelCase")]
    Progress {
        /// Grows with each change.
        version: u64,
        /// The `Conversation`.
        conversation: serde_json::Value,
        /// The run ended.
        done: bool,
    },
    /// The `Conversation[]` of the work.
    #[serde(rename_all = "camelCase")]
    Conversations {
        /// The conversations.
        items: serde_json::Value,
    },
    /// One `Conversation`, as saved or as a decision left it.
    #[serde(rename_all = "camelCase")]
    Conversation {
        /// The conversation.
        conversation: serde_json::Value,
    },
    /// The reply to a stop.
    Stopped,
    /// The `DraftState` of a part.
    #[serde(rename_all = "camelCase")]
    Draft {
        /// The state.
        state: serde_json::Value,
    },
    /// The Mac does not do it: `noSpace`, `busy`, `notFound`, `stale`, `invalid` or `bad`.
    #[serde(rename_all = "camelCase")]
    Refused {
        /// The reason, a word.
        reason: String,
        /// What the engine said, for a log and never for the author's eyes.
        detail: String,
    },
}

impl AiReply {
    /// A refusal with its reason.
    #[must_use]
    pub fn refused(reason: &str) -> Self {
        Self::Refused {
            reason: reason.to_owned(),
            detail: String::new(),
        }
    }
}

/// Where a request comes from, which the Mac needs to answer it.
pub struct AiContext<'a> {
    /// The hub's own folder, where the Mac remembers the requests it has started.
    pub folder: &'a Path,
    /// The name the phone gave itself.
    pub device: &'a str,
}
