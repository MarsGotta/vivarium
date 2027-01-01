//! The drafts the author asks for: what she asks and what comes back.

mod history;
mod proposal;

pub(crate) use history::Anchor;
pub(crate) use history::{Entry, History, Pending, joined, unsafe_placement};
pub use proposal::DraftNote;
pub(crate) use proposal::{DraftProposal, PROPOSE, definition, propose};

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::base::assistants::Model;
use crate::team::chat::ChatStage;
use crate::text::payload::Run;

#[derive(Debug, Clone, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct DraftCursor {
    pub(crate) block_id: String,
    pub(crate) offset: u32,
}

#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct DraftVersion {
    pub(crate) id: String,
    pub(crate) created_at: String,
    pub(crate) note: DraftNote,
    pub(crate) paragraphs: Vec<Vec<Run>>,
    pub(crate) discarded: bool,
    /// The model that wrote this version; none for the versions kept before the author could choose.
    pub(crate) model: Option<Model>,
}

#[derive(Debug, Clone, Default, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct DraftState {
    pub(crate) versions: Vec<DraftVersion>,
    pub(crate) active: Option<String>,
    pub(crate) cursor: Option<DraftCursor>,
    pub(crate) stale: bool,
    pub(crate) stage: Option<ChatStage>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum DraftAction {
    Request {
        cursor: Option<DraftCursor>,
        direction: String,
        /// Writes this draft with this model, only this time; the draft task keeps its own.
        model: Option<Model>,
    },
    Again {
        id: String,
        /// Writes this version with this model, only this time.
        model: Option<Model>,
    },
    Stop,
    Restore {
        id: String,
    },
    Edit {
        id: String,
        paragraphs: Vec<Vec<Run>>,
    },
    Accept {
        id: String,
    },
    Discard {
        id: String,
    },
}

#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct DraftUpdate {
    pub(crate) work_id: String,
    pub(crate) branch_id: String,
    pub(crate) stage: ChatStage,
}

impl DraftAction {
    /// The model the author asked for this one run.
    pub(crate) fn model(&self) -> Option<Model> {
        match self {
            Self::Request { model, .. } | Self::Again { model, .. } => *model,
            _ => None,
        }
    }
}
