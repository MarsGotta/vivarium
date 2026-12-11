//! Vivarium's engine: the author space on disk, its works and branches, and the single write path.
//!
//! The engine does not depend on the app. It reports what happens on disk through one channel the
//! app hands it at startup, and the app forwards it to the UI.

mod ai;
mod bindings;
mod comments;
mod dictation;
mod engine;
mod error;
mod index;
mod kit;
mod language;
mod listen;
mod migration;
mod payload;
mod planned;
mod publish;
mod random;
mod roots;
mod settings;
mod space;
mod store;
mod tree;
mod voice;

pub use ai::chat::{
    ChatAction, ChatBranch, ChatDecision, ChatPending, ChatProposal, ChatRequest, ChatStage,
    ChatTurn, ChatUpdate, Conversation, UndoScope,
};
pub use ai::draft::DraftNote;
pub use bindings::bindings;
pub use comments::{
    Comment, CommentAction, CommentAuthor, CommentCard, CommentEditState, CommentLabel,
    CommentMessage, CommentPlacement, CommentRange, CommentReason, CommentReceipt, CommentStatus,
};
pub use dictation::{
    DictationEvent, DictationFailure, DictationModel, DownloadEnd, ModelFile, ModelManifest,
    Opened, Transport, delete_model, download_model, model_files, model_status, verify_model,
};
pub use engine::UnknownNameCard;
pub use engine::{
    CreatedTree, DraftAction, DraftCursor, DraftState, DraftUpdate, DraftVersion, Engine,
    EngineEvent, FolderEntry, FolderEntryKind, FolderPreview, KitChoice, NewTreeOptions,
    PracticeGuide, PreviewRoot, RevealTarget, RootDecision, RootIdea, RootIdeaCard, SpaceChoice,
    SpaceDocument, SpaceDocumentView, SystemPane, TreeDetails, TreeDraft, TreeReply, TreeTurn,
    VoicePart, WorkForm, Zeed, ZeedField,
};
pub use error::EngineError;
pub use index::live_findings;
pub use index::{
    ConnectionProblem, CraftRow, FlatStretch, HealthFinding, IndexedCraft, KnowledgeFact, MapEdge,
    MapEdgeKind, MapFact, MapGroup, MapKnowledge, MapNode, MapView, MentionDraft, MentionMark,
    MentionParagraph, MentionRow, MetricType, MetricsDraft, Presence, RepeatedWord, RootKnowledge,
    RootMentions, RootMetrics, RootPair, WorkMetrics,
};
pub use index::{Placement, ThreadState, Timeline, TimelineEvent, TimelinePart, TimelineThread};
#[cfg(debug_assertions)]
pub use language::fixed_misspellings;
#[cfg(debug_assertions)]
pub use language::fixed_suggestions;
pub use language::{IgnoreEdit, IgnoredWords, suggestions};
pub use language::{
    SpellingCheck, SpellingContext, SpellingEdit, SpellingParagraph, SpellingRange, SpellingResult,
    SpellingSettings,
};
pub use listen::{ListenSettings, SpeechControl, SpeechEvent, SpeechPhase, SpeechVoice};
pub use migration::{
    BibleKind, ConflictChoice, ConflictKind, ConflictTexts, DraftFrom, FileDecision, GroupDecision,
    GroupKind, HandFile, HandReason, Inventory, ItemField, ItemFieldKind, Migration,
    MigrationConflict, MigrationGroup, MigrationItem, MigrationOffer, MigrationProblem,
    MigrationReport, MigrationStage, PlaceLevel, PlanHow, PlanKind, PlanRow, UnreadableFile,
};
pub use payload::{
    AddOption, AddParent, AddedBranch, ApiError, ArchivedBranch, Block, BlockEdit, BranchMove,
    BranchNode, BranchStatus, BranchView, ClaudeStatus, CloseDecision, CloseKind, CloseProposal,
    CloseStatus, CodexStatus, CommentCreated, ConsistencyProvider, CopyReceipt, CycleClose,
    DiscussionRequest, ErrorCode, Follow, GapFrequency, GapSince, Gender, LevelInfo, MapStyle,
    MovedBranch, NamedOutcome, NodeStatus, NormKind, NormPiece, NormReport, NormSlip,
    OutsideChange, PlannedReceipt, Preparation, PreparationRoot, PublishInfo, PublishOutcome,
    PublishReceipt, Resume, ReviewLens, ReviewProgress, ReviewSelection, ReviewStage,
    RootCatalogue, RootEdits, RootField, RootFieldEdit, RootGroup, RootSummary, RootType,
    RootValue, RootView, Run, SameModelReason, SaveReceipt, SpaceStatus, TreeEdit, VersionInfo,
    VersionList, VersionText, VoiceChange, VoiceGap, VoiceKindView, VoiceLog, VoicePassage,
    VoicePending, VoiceToward, VoiceView, WhereWeAre, WorkSummary, WorkView,
};
pub use roots::{
    ChatRootProposal, CloseRootProposal, FilledField, NewRelation, RootFault, RootFill,
    RootProposals,
};
pub use settings::{
    DictationSettings, Font, LayoutSettings, Model, ModelSettings, Task, TaskModel, TextSettings,
    Width,
};
pub use space::{Appearance, PlannedDelivery, VersionsState};
