//! Vivarium's engine: the author space on disk, its works and branches, and the single write path.
//!
//! The engine does not depend on the app. It reports what happens on disk through one channel the
//! app hands it at startup, and the app forwards it to the UI.

mod additions;
mod agent;
mod ai;
mod archived_roots;
mod bindings;
mod canon;
mod comments;
mod continuity;
mod decisions;
mod deliveries;
mod dictation;
mod discoveries;
mod document_views;
mod engine;
mod error;
mod functions;
mod github;
mod hub;
mod index;
mod kit;
mod knowers;
mod language;
mod listen;
mod mac_ai;
mod mac_bring_in;
mod material;
mod metrics_aside;
mod migration;
mod notebook;
mod outline_view;
mod outputs;
mod outside_files;
mod paragraph_proposals;
mod payload;
mod planned;
mod point_of_view;
mod presence;
mod property_views;
mod proposed_changes;
/// The most a media file may weigh to be copied in beside a document.
pub const MAX_MEDIA_BYTES: usize = vivarium_core::MAX_MEDIA_BYTES;

/// A moment as the engine is told it: an ISO 8601 instant on the author's own clock.
pub use vivarium_core::instant_text;

pub use discoveries::{
    Discoveries, DiscoveryAhead, DiscoveryChange, DiscoveryClaim, DiscoveryClue, DiscoveryGroup,
    DiscoveryLook, DiscoveryMoment, DiscoveryPart, DiscoveryPerson, DiscoveryReceipt,
    DiscoverySecret, DiscoveryTrace, DiscoveryUnit, LookKind, MomentWhen, Stands, TraceKind,
};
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
mod rewrites;
mod rich;
mod roots;
mod scenes;
mod second_reading;
mod settings;
mod setups;
mod skills;
mod space;
mod species_kit;
mod store;
mod story_scenes;
mod style;
mod sync;
mod taken_back;
mod templates;
mod tree;
mod trouble_log;
mod undo;
mod views;
mod voice;
mod who_knows;
mod word_look_up;
mod work_search;
mod work_types;

pub use additions::{
    AdditionAs, AdditionField, AdditionOptions, AdditionOutcome, AdditionRequest, AdditionRoot,
    AdditionSaved, AdditionSource, AdditionTarget, NewRootRequest, PartAddition, Resolution,
    RootFact,
};
pub use agent::{
    AgentContext, AgentDocument, AgentDocumentView, AgentLayer, AgentNotice, Effort, MemoryEntry,
    MemoryKind, MemoryStatus, MemoryView, ModelRoute, NoticeKind, Origin, Piece, PieceId,
    SentContext, TaskRoute, TrayDecision, TrayItem, TrayKind, TrayOffer, TrayOperation,
};
pub use ai::catalogue::{ListedModel, ModelCatalogue};
pub use ai::chat::{
    ChatAction, ChatBranch, ChatCitation, ChatDecision, ChatPending, ChatPlace, ChatPlaceKind,
    ChatProposal, ChatRequest, ChatScreen, ChatStage, ChatTurn, ChatUpdate, Conversation,
    ConversationChange, UndoScope,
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
pub use deliveries::{Deliveries, Delivery, DeliveryChange, DeliveryMove};
pub use dictation::{
    DictationEvent, DictationFailure, DictationModel, DownloadEnd, ModelFile, ModelManifest,
    Opened, Transport, delete_model, download_model, model_files, model_status, verify_model,
};
pub use engine::MapPin;
pub use engine::TreeRecord;
pub use engine::UnknownNameCard;
pub use engine::WhereWeAreView;
pub use engine::{
    CloudAnswer, CloudArriving, CloudArrivingTree, CloudChange, CloudChangeDetail, CloudConnect,
    CloudDay, CloudDeletedTree, CloudDevice, CloudFile, CloudFound, CloudIncoming,
    CloudJoinedParagraph, CloudKeys, CloudOutcome, CloudPassage, CloudPlace, CloudProgress,
    CloudQuestion, CloudQuestionKind, CloudRefusal, CloudState, CloudStatus, GithubCopies,
    GithubCopy, GithubCreate, GithubPage, GithubSignIn,
};
pub use engine::{ComeIn, FolderHolds, FolderOffer, FolderUse, PickedFolder};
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
pub use engine::{DecisionMark, MarkedEntry};
pub use engine::{DocumentListing, LinkAt, LinkRepairText};
pub use engine::{Flushed, FlushedOne, Queued, QueuedKind};
pub use engine::{
    IncomingConnection, IncomingKnowledge, IncomingLink, RemovedProperty, RootPageData,
    RootSourceView, UsedProperty,
};
pub use engine::{
    KnowledgeView, LedgerKnows, LedgerRow, MediaSlice, Notebook, NotebookSection, OutlinePerson,
    OutlineReference, OutlineRow, OutlineSection, OutlineStructure, PartCoverReceipt,
    PartCoverView,
};
pub use engine::{LastReading, ReadingDone, ReadingRequest};
pub use engine::{MergedNotes, Note, NoteConflict, PartNotes, PhoneRecord};
pub use engine::{NoteDraft, NotePage, NotePart};
pub use engine::{OutsidePassage, OutsidePiece, OutsidePieceKind};
pub use engine::{compose_markdown, markdown_blocks};
pub use error::EngineError;
pub use functions::{
    ArcFunction, CellState, CharacterFunction, FunctionCell, FunctionPart, FunctionWarning,
    MoveView, StoryFunctions, UnknownMove,
};
pub use hub::{
    Agents, ClientError, Clock, HUB_PROTOCOL, HelloReply, Hub, HubConfig, HubView, Identity,
    MacTarget, PairedDevice, PairedMac, PairingConfirm, PairingOffer, PairingPayload, PayloadError,
    Route, Session, confirmation_code, fingerprint_of, hello, pair, route_of,
};
pub use index::live_findings;
pub use index::{
    BoardColumn, BoardPart, BoardRow, ColumnGroup, LevelStretch, MetricsBoard, NamedRoot,
    PartParagraph, PartWord, Question, QuestionKind, SharedMention, SharedName,
};
pub use index::{
    ConnectionProblem, CraftRow, FlatStretch, GroupSpan, HealthFinding, IndexedCraft,
    KnowledgeFact, MapEdge, MapEdgeKind, MapFact, MapGroup, MapKnowledge, MapNode, MapView,
    MentionDraft, MentionMark, MentionParagraph, MentionRow, MetricType, MetricsDraft, Presence,
    RepeatedWord, RootKnowledge, RootMentions, RootMetrics, RootPair, WorkMetrics,
};
pub use index::{EdgeEnd, EdgeOrigin, EdgeOriginKind, MapEdgeDetail};
pub use index::{
    Placement, ScaleMarks, ThreadState, TimeScale, Timeline, TimelineEpisode, TimelineEvent,
    TimelinePart, TimelineThread,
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
    Speller, SpellingCheck, SpellingContext, SpellingEdit, SpellingParagraph, SpellingRange,
    SpellingResult, SpellingSettings,
};
pub use listen::{ListenSettings, SpeechControl, SpeechEvent, SpeechPhase, SpeechVoice};
pub use mac_ai::{AiCall, AiContext, AiReply, CloseStep, LineChoice, ModelChoice};
pub use mac_bring_in::{Asking, BringInCall, BringInReply};
pub use material::{MaterialPreview, MaterialUse, Spoken};
pub use metrics_aside::AsideChange;
pub use migration::{
    BibleKind, ConflictChoice, ConflictKind, ConflictTexts, DraftFrom, Duplicate, FileDecision,
    GroupDecision, GroupKind, HandFile, HandReason, Inventory, ItemField, ItemFieldKind, KitBy,
    KitOption, Migration, MigrationConflict, MigrationGroup, MigrationItem, MigrationOffer,
    MigrationProblem, MigrationReport, MigrationStage, NameSource, PlaceLevel, PlanHow, PlanKind,
    PlanRow, PlannedWork, SpaceName, SpacePlan, UnreadableFile, WorkHow,
};
pub use notebook::{NotebookEdit, NotebookEntry, UnreadableNote};
pub use outline_view::{
    OutlineBreak, OutlineChange, OutlineGroup, OutlineLine, OutlineMark, OutlineMoveCheck,
    OutlineNaming, OutlineNarrator, OutlineReceipt, OutlineRoot, OutlineRuleView, OutlineRulesView,
    OutlineSegment, OutlineState, OutlineStation, OutlineThreadType, OutlineUnit, OutlineView,
    OutlineVoice, SchemeStation, ThreadAt,
};
pub use outputs::{OutputFormat, OutputsReceipt};
pub use outside_files::{OutsideFile, OutsideKind, OutsideNotice};
pub use payload::{
    AddOption, AddParent, AddedBranch, ApiError, ArchivedBranch, Block, BlockEdit, BranchMove,
    BranchNode, BranchStatus, BranchView, ClaudeStatus, CloseDecision, CloseKind, CloseProposal,
    CloseStatus, CodexStatus, CommentCreated, ConsistencyProvider, CopyReceipt, CycleClose,
    DeletedFile, DeletedKind, DiscussionRequest, ErrorCode, Follow, Followed, FoundOut,
    GapFrequency, GapSince, Gender, MapStyle, MovedBranch, NamedOutcome, NodeStatus, NormKind,
    NormPiece, NormReport, NormSlip, OutsideChange, PlannedReceipt, Preparation, PreparationRoot,
    PublishInfo, PublishOutcome, PublishReceipt, Resume, ReviewProgress, ReviewReading,
    ReviewSelection, ReviewStage, RichAlign, RichBlock, RichItem, RichList, RootCatalogue,
    RootContext, RootEdits, RootField, RootFieldEdit, RootGroup, RootRelation, RootSummary,
    RootType, RootValue, RootView, Run, SameModelReason, SaveReceipt, SpaceStatus, TreeEdit,
    TreeState, TypeInfo, TypeOrigin, VersionInfo, VersionList, VersionText, VoiceAction,
    VoiceChange, VoiceGap, VoiceKindView, VoiceLog, VoicePassage, VoicePending, VoiceSentence,
    VoiceSkillReceipt, VoiceToward, VoiceVersion, VoiceView, WhereWeAre, WorkSummary, WorkType,
    WorkTypes, WorkView,
};
pub use payload::{
    BookChange, BookChoice, BookFailure, BookGroup, BookReceipt, BookSummary, BookWhy,
};
pub use payload::{DatePart, Understanding};
pub use presence::{PresenceChoice, PresencePreview, PresenceProposal, PresenceScope};
pub use property_views::{
    ConnectionView, LabelView, MomentView, PlannedView, PropertyChange, PropertyValueView,
    PropertyView, RootProperties, SinceBranch,
};
pub use publication::{Calendar, CalendarEntry, PublicationChange, StateReceipt, UnlockReceipt};
pub use roots::{
    ChatRootProposal, CloseRootProposal, FilledField, NewRelation, RootFault, RootFill, RootMedia,
    RootMediaEdit, RootMediaItem, RootMediaKind, RootProposals,
};
pub use scenes::{
    PartScenes, SceneAction, SceneData, SceneField, SceneInfo, SceneKind, SceneList, SceneReceipt,
};
pub use second_reading::{
    SecondReadingOutcome, SecondReadingRecord, SecondReadingRequest, SecondReadingRun,
    SecondReadingSkip, SecondReadingState, SecondReadingTrigger,
};
pub use settings::{
    DictationSettings, Font, LayoutSettings, LibraryOrder, Model, ModelSettings, Task, TaskModel,
    TextSettings, Width,
};
pub use setups::{SetupItem, SetupKind, StorySetups};
pub use skills::{SkillInfo, SkillKind, SkillMode, SkillSource};
pub use space::{Appearance, PlannedDelivery, VersionsState};
pub use store::cloud::{
    CloudLeftWhy, FileChange, FileChangeKind, FileJoined, FileSummary, SummaryKind,
};
pub use story_scenes::{SceneRef, SceneSuggestions, StoryWarning, StoryWarningKind, TimelineScene};
pub use style::{
    DialectCard, ResourceCard, ResourceHolder, ResourcePart, StyleCapsView, StyleCard, StyleReport,
    StyleWork,
};
pub use sync::{
    Begin, Call, Conflict, FileState, Hunk, Merged, Reply, Snapshot, SyncContext, SyncHost,
};
pub use templates::{
    HoldsPreview, SpeciesEdit, SpeciesLevel, SpeciesView, TemplatePlace, TemplatePropertyEdit,
    TemplatePropertyView, TemplateSwitch, TemplateView,
};
/// The record of what goes wrong: the app opens it, and everything writes it through these.
pub use trouble_log::{
    Level, Line, Offset, ScreenTrouble, error_kind, everything as recorded, flush as flush_record,
    folder as record_folder, git_kind, mark_closed, mark_running, note, note_from_screen,
    open as open_record, todays_file as todays_record,
};
pub use undo::Undoable;
pub use views::{ViewKind, ViewNews, WorkViews};
pub use who_knows::{
    KnowsCell, KnowsMoment, KnowsPerson, KnowsSecret, KnowsState, LaterKnows, WhoKnows,
};
#[cfg(debug_assertions)]
pub use word_look_up::fixed_definition;
pub use word_look_up::{EditAction, LookUpIn, PasteOffer, WordEntry, look_up_address, word_entry};
pub use work_search::{
    SearchArea, SearchAreaResults, SearchContext, SearchCounts, SearchGroup, SearchPage,
    SearchPlace, SearchRange, SearchRecheck, SearchReport, SearchResult, SearchSpeaker, SearchSpot,
    SearchUnread, SearchWordCount,
};
