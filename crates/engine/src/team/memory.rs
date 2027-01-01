//! What the team keeps, and what the engine puts around the model in every chat turn. The assistants are
//! guests with no hands, so the engine composes their context: the editorial team's identity, what the
//! author says about herself and about the work, the agreements and preferences she kept, the skills
//! on offer and where she is now. The pieces live in plain files under `.vivarium/agent/`, in the
//! space and in each work, over a layer that ships with the app; they are versioned with the rest of
//! her folder, and she writes them herself. Nothing here is created before she or a later phase
//! writes it: a missing file means the defaults.

mod apply;
mod assemble;
mod clean;
mod corrections;
mod documents;
mod entries;
mod events;
mod key_order;
mod layers;
mod panel;
mod records;
mod rules;
mod search;
mod settings;
mod skills;
mod stage;
mod tray;

pub use assemble::{AgentNotice, NoticeKind, Origin, Piece, PieceId, SentContext};
pub(crate) use assemble::{Assembly, assemble, caps_of, fixed_layer, where_piece};
pub(crate) use corrections::{
    considered as corrections_considered, waiting as waiting_corrections,
};
pub use documents::{AgentDocument, AgentDocumentView};
pub(crate) use documents::{delete_memory, read_document, save_document};
pub use entries::{AgentLayer, MemoryEntry, MemoryKind, MemoryStatus, MemoryView};
pub(crate) use entries::{entries, read_memory, text_of};
pub(crate) use events::{Events, TurnPiece, resolve as resolve_events};
pub(crate) use key_order::pretty;
pub(crate) use layers::Layers;
pub use panel::AgentContext;
pub(crate) use records::{Entry, close_records, journal, journal_tells, outcomes};
pub(crate) use rules::known_rules;
pub(crate) use search::{conversation_hits, memory_hits};
pub(crate) use settings::{Settings, read};
pub use skills::{SkillInfo, SkillKind, SkillMode, SkillSource};
pub(crate) use skills::{Skills, choose_hidden, choose_mode};
pub(crate) use stage::{Context, New, Provenance, Refusal, TRAY_LIMIT, Target, elsewhere, stage};
pub(crate) use tray::{
    Stored, decide as decide_tray, keep as keep_tray, list as tray_list, offer as offer_tray,
    waiting as tray_waiting,
};
pub use tray::{TrayDecision, TrayExample, TrayItem, TrayKind, TrayOffer, TrayOperation};

use crate::team::assistants::{Effort, ModelRoute, TaskRoute};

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
