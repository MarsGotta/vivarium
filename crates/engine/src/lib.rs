//! Vivarium's engine: the author space on disk, its works and branches, and the single write path.
//!
//! The engine does not depend on the app. It reports what happens on disk through one channel the
//! app hands it at startup, and the app forwards it to the UI.

mod ai;
mod bindings;
mod comments;
mod engine;
mod error;
mod index;
mod kit;
mod language;
mod listen;
mod payload;
mod planned;
mod publish;
mod random;
mod roots;
mod space;
mod store;
mod tree;

pub use bindings::bindings;
pub use comments::{
    Comment, CommentAction, CommentAuthor, CommentCard, CommentEditState, CommentLabel,
    CommentMessage, CommentPlacement, CommentRange, CommentReason, CommentReceipt, CommentStatus,
};
pub use engine::{Engine, EngineEvent, PreviewRoot};
pub use error::EngineError;
pub use index::{MentionDraft, MentionMark, MentionParagraph, MentionRow, RootMentions};
#[cfg(debug_assertions)]
pub use language::fixed_misspellings;
pub use language::{
    SpellingCheck, SpellingContext, SpellingEdit, SpellingParagraph, SpellingRange, SpellingResult,
    SpellingSettings,
};
pub use listen::{ListenSettings, SpeechControl, SpeechEvent, SpeechPhase, SpeechVoice};
pub use payload::{
    AddOption, AddParent, AddedBranch, ApiError, Block, BlockEdit, BranchNode, BranchStatus,
    BranchView, ClaudeStatus, CloseDecision, CloseProposal, CloseStatus, CommentCreated,
    CopyReceipt, CycleClose, ErrorCode, Follow, Gender, LevelInfo, NodeStatus, NormKind, NormPiece,
    NormReport, NormSlip, OutsideChange, PlannedReceipt, PublishInfo, PublishOutcome,
    PublishReceipt, Resume, ReviewLens, ReviewProgress, ReviewSelection, ReviewStage,
    RootCatalogue, RootEdits, RootField, RootFieldEdit, RootSummary, RootType, RootValue, RootView,
    Run, SaveReceipt, SpaceStatus, VersionInfo, VersionList, VersionText, WhereWeAre, WorkSummary,
    WorkView,
};
pub use space::Appearance;
