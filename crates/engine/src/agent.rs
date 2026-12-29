//! The agent layer: what the engine itself puts around the model in every chat turn. The agents are
//! guests with no hands, so the engine composes their context: the editorial team's identity, what the
//! author says about herself and about the work, the agreements and preferences she kept, the skills
//! on offer and where she is now. The pieces live in plain files under `.vivarium/agent/`, in the
//! space and in each work, over a layer that ships with the app; they are versioned with the rest of
//! her folder, and she writes them herself. Nothing here is created before she or a later phase
//! writes it: a missing file means the defaults.

mod apply;
mod assemble;
mod clean;
mod closing;
mod corrections;
mod documents;
mod effort;
mod events;
mod key_order;
mod layers;
mod memory;
mod model_choice;
mod models;
mod panel;
mod records;
mod search;
mod settings;
mod stage;
mod tray;

pub use assemble::{AgentNotice, NoticeKind, Origin, Piece, PieceId, SentContext};
pub use documents::{AgentDocument, AgentDocumentView};
pub use effort::Effort;
pub use memory::{AgentLayer, MemoryEntry, MemoryKind, MemoryStatus, MemoryView};
pub use models::{ModelRoute, TaskRoute};
pub use panel::AgentContext;
pub use tray::{TrayDecision, TrayExample, TrayItem, TrayKind, TrayOffer, TrayOperation};

pub(crate) use assemble::{Assembly, assemble, caps_of, fixed_layer, where_piece};
#[cfg(test)]
pub(crate) use closing::Rejection;
pub(crate) use closing::{Group, audit as audit_memories, rejections};
pub(crate) use corrections::{
    Correction, considered as corrections_considered, keep as keep_correction,
    waiting as waiting_corrections,
};
pub(crate) use documents::{delete_memory, read_document, save_document};
pub(crate) use events::{Events, TurnPiece, resolve as resolve_events};
pub(crate) use layers::Layers;
pub(crate) use memory::{entries, read_memory};
pub(crate) use model_choice::{
    adopt as adopt_models, choose as choose_model, routing, space_models, space_routes, work_models,
};
pub(crate) use models::{RawModels, Routing, name_ok, provider as model_provider, word};
pub(crate) use records::{
    Decided, Entry, Verdict, close_records, decided, journal, journal_tells, outcomes,
};
pub(crate) use search::{conversation_hits, memory_hits};
pub(crate) use stage::{Context, New, Provenance, Refusal, Target, elsewhere, stage};
pub(crate) use tray::{
    Stored, decide as decide_tray, keep as keep_tray, list as tray_list, offer as offer_tray,
    waiting as tray_waiting,
};

/// The TypeScript declarations of the types the memory panel and the chat turns share with the UI.
pub(crate) fn declarations(cfg: &ts_rs::Config) -> Vec<String> {
    use ts_rs::TS;
    vec![
        Origin::decl(cfg),
        PieceId::decl(cfg),
        Piece::decl(cfg),
        SentContext::decl(cfg),
        NoticeKind::decl(cfg),
        AgentNotice::decl(cfg),
        AgentLayer::decl(cfg),
        MemoryKind::decl(cfg),
        MemoryStatus::decl(cfg),
        MemoryEntry::decl(cfg),
        MemoryView::decl(cfg),
        AgentContext::decl(cfg),
        TrayKind::decl(cfg),
        TrayOperation::decl(cfg),
        TrayExample::decl(cfg),
        TrayItem::decl(cfg),
        TrayOffer::decl(cfg),
        TrayDecision::decl(cfg),
        AgentDocument::decl(cfg),
        AgentDocumentView::decl(cfg),
        Effort::decl(cfg),
        ModelRoute::decl(cfg),
        TaskRoute::decl(cfg),
    ]
}
