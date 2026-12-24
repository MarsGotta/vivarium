//! Vivarium's engine: the author space on disk, its works and branches, and the single write path.
//!
//! The engine does not depend on the app. It reports what happens on disk through one channel the
//! app hands it at startup, and the app forwards it to the UI.

mod agent;
mod ai;
mod archived_roots;
mod bindings;
mod canon;
mod comments;
mod continuity;
mod decisions;
mod dictation;
mod document_views;
mod engine;
mod error;
mod functions;
mod hub;
mod index;
mod kit;
mod language;
mod listen;
mod mac_ai;
mod mac_bring_in;
mod migration;
mod notebook;
mod outline_view;
mod outputs;
mod paragraph_proposals;
mod payload;
mod planned;
mod point_of_view;
mod presence;
/// The most a media file may weigh to be copied in beside a document.
pub const MAX_MEDIA_BYTES: usize = vivarium_core::MAX_MEDIA_BYTES;

/// A moment as the engine is told it: an ISO 8601 instant on the author's own clock.
pub use vivarium_core::instant_text;

pub use document_views::{
    DocumentView, DocumentViewAction, DocumentViewData, DocumentViewReceipt, GenericView, ViewCard,
    ViewDay, ViewLinks, ViewMark, ViewSaying, ViewSegment, ZeedDecisionState, ZeedDecisionView,
    ZeedPersonView, ZeedQuestionView, ZeedView,
};
pub use document_views::{
    GuideChecklistView, GuideItemView, GuideQuoteView, GuideSettledView, GuideToDo, GuideView,
    GuideViewAction, ToneDialView, ToneHeadView, ToneListView, ToneRuleView, ToneView,
};
pub use paragraph_proposals::{
    ParagraphChange, ParagraphProposal, ProposalKind, ViewDocument, ViewMarksOutcome,
    ViewMarksReading,
};
pub use point_of_view::{PointOfView, PointOfViewReceipt, PointOfViewRoot};
mod publication;
mod publish;
mod random;
mod rich;
mod roots;
mod scenes;
mod second_reading;
mod settings;
mod setups;
mod skills;
mod space;
mod store;
mod story_scenes;
mod style;
mod sync;
mod taken_back;
mod tree;
mod voice;
mod work_types;

pub use agent::{
    AgentContext, AgentDocument, AgentDocumentView, AgentLayer, AgentNotice, Effort, MemoryEntry,
    MemoryKind, MemoryStatus, MemoryView, ModelRoute, NoticeKind, Origin, Piece, PieceId,
    SentContext, TaskRoute, TrayDecision, TrayItem, TrayKind, TrayOffer, TrayOperation,
};
pub use ai::chat::{
    ChatAction, ChatBranch, ChatCitation, ChatDecision, ChatPending, ChatPlace, ChatPlaceKind,
    ChatProposal, ChatRequest, ChatScreen, ChatStage, ChatTurn, ChatUpdate, Conversation,
    UndoScope,
};
pub use ai::draft::DraftNote;
pub use archived_roots::{
    ArchivedNote, ArchivedReceipt, ArchivedRefusal, ArchivedRefused, ArchivedRoots,
};
pub use bindings::bindings;
pub use canon::{
    CanonDocument, CanonDocumentView, CanonHit, CanonImport, CanonLineView, CanonProposal,
    CanonSceneView, CanonSearch, CanonSearchQuery,
};
pub use comments::{
    Comment, CommentAction, CommentAuthor, CommentCard, CommentEditState, CommentLabel,
    CommentMessage, CommentPlacement, CommentRange, CommentReason, CommentReceipt, CommentStatus,
};
pub use continuity::{BrokenLink, LinkFile, LinkProblemKind};
pub use decisions::{
    DecisionReport, PlaceKind, PlotDecision, RetiredFinding, RetiredHit, RetiredPlace,
};
pub use dictation::{
    DictationEvent, DictationFailure, DictationModel, DownloadEnd, ModelFile, ModelManifest,
    Opened, Transport, delete_model, download_model, model_files, model_status, verify_model,
};
pub use engine::MapPin;
pub use engine::TreeRecord;
pub use engine::UnknownNameCard;
pub use engine::WhereWeAreView;
pub use engine::{
    ConflictView, Leaving, StartedOver, SyncChoice, SyncError, SyncProgress, SyncReport, SyncStage,
    SyncState,
};
pub use engine::{CopiedFolder, LeftFile, LeftWhy};
pub use engine::{
    CreatedTree, DraftAction, DraftCursor, DraftState, DraftUpdate, DraftVersion, Engine,
    EngineEvent, ExampleCard, FolderEntry, FolderEntryKind, FolderPreview, KitChoice,
    NewTreeOptions, PracticeGuide, PreferenceCard, PreferenceEdit, PreferencesView, PreviewRoot,
    RevealTarget, RootDecision, RootIdea, RootIdeaCard, SpaceChoice, SpaceDocument,
    SpaceDocumentView, SystemPane, TreeDetails, TreeDraft, TreeReply, TreeTurn, VoicePart,
    WorkForm, Zeed, ZeedField,
};
pub use engine::{DocumentListing, LinkAt, LinkRepairText};
pub use engine::{Flushed, FlushedOne, Queued, QueuedKind};
pub use engine::{
    KnowledgeView, LedgerKnows, LedgerRow, MediaSlice, Notebook, NotebookSection, OutlinePerson,
    OutlineReference, OutlineRow, OutlineSection, OutlineStructure, PartCoverReceipt,
    PartCoverView,
};
pub use engine::{MergedNotes, Note, NoteConflict, PartNotes, PhoneRecord};
pub use engine::{compose_markdown, markdown_blocks};
pub use error::EngineError;
pub use functions::{
    ArcFunction, CellState, CharacterFunction, FunctionCell, FunctionPart, FunctionWarning,
    MoveView, StoryFunctions, UnknownMove,
};
pub use hub::{
    Agents, ClientError, Clock, HelloReply, Hub, HubConfig, HubView, Identity, MacTarget,
    PairedDevice, PairedMac, PairingConfirm, PairingOffer, PairingPayload, PayloadError, Route,
    Session, confirmation_code, fingerprint_of, hello, pair, route_of,
};
pub use index::live_findings;
pub use index::{
    ConnectionProblem, CraftRow, FlatStretch, GroupSpan, HealthFinding, IndexedCraft,
    KnowledgeFact, MapEdge, MapEdgeKind, MapFact, MapGroup, MapKnowledge, MapNode, MapView,
    MentionDraft, MentionMark, MentionParagraph, MentionRow, MetricType, MetricsDraft, Presence,
    RepeatedWord, RootKnowledge, RootMentions, RootMetrics, RootPair, WorkMetrics,
};
pub use index::{EdgeEnd, EdgeOrigin, EdgeOriginKind, MapEdgeDetail};
pub use index::{
    Placement, ThreadState, Timeline, TimelineEpisode, TimelineEvent, TimelinePart, TimelineThread,
};
pub use index::{
    RelationScenes, TogetherMember, TogetherPart, TogetherReason, TogetherScene, TogetherWhy,
};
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
pub use mac_ai::{AiCall, AiContext, AiReply, CloseStep, LineChoice, ModelChoice};
pub use mac_bring_in::{Asking, BringInCall, BringInReply};
pub use migration::{
    BibleKind, ConflictChoice, ConflictKind, ConflictTexts, DraftFrom, Duplicate, FileDecision,
    GroupDecision, GroupKind, HandFile, HandReason, Inventory, ItemField, ItemFieldKind, KitBy,
    KitOption, Migration, MigrationConflict, MigrationGroup, MigrationItem, MigrationOffer,
    MigrationProblem, MigrationReport, MigrationStage, NameSource, PlaceLevel, PlanHow, PlanKind,
    PlanRow, PlannedWork, SpaceName, SpacePlan, UnreadableFile, WorkHow,
};
pub use notebook::{NotebookEdit, NotebookEntry};
pub use outline_view::{
    OutlineBreak, OutlineGroup, OutlineLine, OutlineMark, OutlineMoveCheck, OutlineNaming,
    OutlineNarrator, OutlineRoot, OutlineRuleView, OutlineRulesView, OutlineSegment, OutlineState,
    OutlineStation, OutlineUnit, OutlineView,
};
pub use outputs::OutputsReceipt;
pub use payload::{
    AddOption, AddParent, AddedBranch, ApiError, ArchivedBranch, Block, BlockEdit, BranchMove,
    BranchNode, BranchStatus, BranchView, ClaudeStatus, CloseDecision, CloseKind, CloseProposal,
    CloseStatus, CodexStatus, CommentCreated, ConsistencyProvider, CopyReceipt, CycleClose,
    DeletedFile, DeletedKind, DiscussionRequest, ErrorCode, Follow, Followed, GapFrequency,
    GapSince, Gender, MapStyle, MovedBranch, NamedOutcome, NodeStatus, NormKind, NormPiece,
    NormReport, NormSlip, OutsideChange, PlannedReceipt, Preparation, PreparationRoot, PublishInfo,
    PublishOutcome, PublishReceipt, Resume, ReviewLens, ReviewProgress, ReviewSelection,
    ReviewStage, RichAlign, RichBlock, RichItem, RichList, RootCatalogue, RootContext, RootEdits,
    RootField, RootFieldEdit, RootGroup, RootRelation, RootSummary, RootType, RootValue, RootView,
    Run, SameModelReason, SaveReceipt, SpaceStatus, TreeEdit, TypeInfo, TypeOrigin, VersionInfo,
    VersionList, VersionText, VoiceChange, VoiceGap, VoiceKindView, VoiceLog, VoicePassage,
    VoicePending, VoiceSkillReceipt, VoiceToward, VoiceView, WhereWeAre, WorkSummary, WorkType,
    WorkTypes, WorkView,
};
pub use presence::{PresenceChoice, PresencePreview, PresenceProposal, PresenceScope};
pub use publication::{Calendar, CalendarEntry, PublicationChange, StateReceipt, UnlockReceipt};
pub use roots::{
    ChatRootProposal, CloseRootProposal, FilledField, NewRelation, RootFault, RootFill, RootMedia,
    RootMediaEdit, RootMediaItem, RootMediaKind, RootProposals,
};
pub use scenes::{
    PartScenes, SceneAction, SceneData, SceneField, SceneInfo, SceneKind, SceneList, SceneReceipt,
};
pub use second_reading::{
    SecondReadingOutcome, SecondReadingRecord, SecondReadingSkip, SecondReadingState,
    SecondReadingTrigger,
};
pub use settings::{
    DictationSettings, Font, LayoutSettings, Model, ModelSettings, Task, TaskModel, TextSettings,
    Width,
};
pub use setups::{SetupItem, SetupKind, StorySetups};
pub use skills::{SkillInfo, SkillKind, SkillMode, SkillSource};
pub use space::{Appearance, PlannedDelivery, VersionsState};
pub use story_scenes::{SceneRef, SceneSuggestions, StoryWarning, StoryWarningKind, TimelineScene};
pub use style::{
    DialectCard, ResourceCard, ResourceHolder, ResourcePart, StyleCapsView, StyleCard, StyleReport,
    StyleWork,
};
pub use sync::{
    Begin, Call, Conflict, FileState, Hunk, Merged, Reply, Snapshot, SyncContext, SyncHost,
};
