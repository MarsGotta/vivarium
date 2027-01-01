//! Vivarium's engine: the author space on disk, its works and branches, and the single write path.
//!
//! The engine does not depend on the app. It reports what happens on disk through one channel the
//! app hands it at startup, and the app forwards it to the UI.
//!
//! It is a folder for each domain, named here from the one every other may know to the one nobody else knows. What a domain knows is in
//! `<domain>.rs` and `<domain>/`; the calls of the engine for it are in `<domain>/api`. `tests/architecture` keeps it so.

mod bindings;
mod engine;

/// What every domain stands on: errors, the record of what goes wrong, who writes, locks and places.
mod base;

/// The one way into the folder of the author: files, versions, the copy in the cloud as git sees it, and the cache.
mod store;

/// What a kind of writing brings, as data.
mod kit;

/// The tree of a work: its branches, its levels and how it is ordered.
mod tree;

/// The rules about blocks of text and norm that need no work.
mod text;

/// The roots of a work, their properties, their links and their templates.
mod roots;

/// The open text: saving it, its comments, its scenes, its pictures and what changes outside.
mod writing;

/// The Cuaderno: its notes, its entries and the decisions of the plot.
mod notebook;

/// The Material and the canon.
mod material;

/// Spelling, the norm, reading aloud and dictation.
mod language;

/// The voice of the author, their preferences and their style.
mod voice;

/// What goes out, when, and as what files.
mod publishing;

/// The documents of the space and of a work, and the view each has.
mod documents;

/// What the story holds: the index, the maps, the chronology, the discoveries and the metrics.
mod story;

/// The assistants: their runs, the chat, the reviews, their memory and what they propose.
mod team;

/// The search in the whole work.
mod search;

/// The author space: its works, its settings and how it looks.
mod library;

/// Bringing in a folder the author already has.
mod bring_in;

/// The copy in the cloud.
mod cloud;

/// The paired phone.
mod phone;

pub use crate::team::event::TeamEvent;
pub use bindings::bindings;
pub use bring_in::event::BringInEvent;
pub use cloud::event::CloudEvent;
pub use engine::{Engine, EngineEvent, Services, Trash};
pub use language::event::LanguageEvent;
pub use library::event::LibraryEvent;
pub use roots::event::RootsEvent;
pub use story::event::StoryEvent;
pub use writing::event::WritingEvent;

/// The most a media file may weigh to be copied in beside a document.
pub const MAX_MEDIA_BYTES: usize = vivarium_core::MAX_MEDIA_BYTES;
/// The most a file may weigh to be added to the material of a work.
pub const MAX_MATERIAL_BYTES: usize = vivarium_core::material::MAX_BYTES;

/// A moment as the engine is told it: an ISO 8601 instant on the author's own clock.
pub use vivarium_core::instant_text;

pub use base::assistants::{ClaudeStatus, CodexStatus, Connected, Model};
pub use base::error::{ApiError, EngineError, ErrorCode};
/// The record of what goes wrong: the app opens it, and everything writes it through these.
pub use base::trouble_log::{
    Level, Line, Offset, ScreenTrouble, error_kind, everything as recorded, flush as flush_record,
    folder as record_folder, git_kind, mark_closed, mark_running, note, note_from_screen,
    open as open_record, todays_file as todays_record,
};
pub use base::who::CommentAuthor;

pub use store::decisions::{CloseStatus, CommentReason};
pub use store::layout::PlaceKind;
pub use store::payload::{NamedOutcome, VersionInfo, VersionList};
pub use store::undo::Undoable;

pub use kit::choice::{KitChoice, WorkForm};
pub use kit::payload::{
    Gender, MapStyle, ReviewReading, RootField, RootType, TypeInfo, TypeOrigin, WorkType, WorkTypes,
};
pub use kit::species::{SpeciesChoice, SpeciesEdit, SpeciesLevel, SpeciesView};
pub use kit::templates::{
    HoldsPreview, TemplatePlace, TemplatePropertyEdit, TemplatePropertyView, TemplateSwitch,
    TemplateView,
};
pub use kit::{CommentLabel, SceneKind};

pub use tree::draft::{
    RootDecision, RootIdea, RootIdeaCard, TreeDetails, TreeDraft, TreeReply, TreeTurn, Zeed,
    ZeedField,
};
pub use tree::payload::{
    AddOption, AddParent, AddedBranch, ArchivedBranch, BranchMove, BranchNode, BranchStatus,
    DeletedFile, DeletedKind, MovedBranch, NodeStatus, Preparation, PreparationRoot, TreeEdit,
    TreeState, WorkView,
};

pub use text::blocks::{compose_markdown, markdown_blocks};
pub use text::paragraphs::MentionParagraph;
pub use text::payload::{
    Block, BlockEdit, NormKind, NormPiece, NormSlip, RichAlign, RichBlock, RichItem, RichList, Run,
};
pub use text::scenes::{
    PartScenes, SceneAction, SceneData, SceneField, SceneInfo, SceneList, SceneReceipt,
};

pub use roots::additions::{
    AdditionAs, AdditionField, AdditionOptions, AdditionOutcome, AdditionRequest, AdditionRoot,
    AdditionSaved, AdditionSource, AdditionTarget, NewRootRequest, PartAddition, Resolution,
    RootFact,
};
pub use roots::api::links::{LinkAt, LinkRepairText};
pub use roots::archived::{
    ArchivedNote, ArchivedReceipt, ArchivedRefusal, ArchivedRefused, ArchivedRoots,
};
pub use roots::page::{
    IncomingConnection, IncomingKnowledge, IncomingLink, RemovedProperty, RootPageData,
    RootSourceView, UsedProperty,
};
pub use roots::payload::{
    RootCatalogue, RootContext, RootEdits, RootFieldEdit, RootGroup, RootRelation, RootSummary,
    RootValue, RootView, WhereWeAre,
};
pub use roots::property_views::{
    ConnectionView, LabelView, MomentView, PlannedView, PropertyChange, PropertyValueView,
    PropertyView, RootProperties, SinceBranch,
};
pub use roots::{
    FilledField, NewRelation, RootFault, RootFill, RootMedia, RootMediaEdit, RootMediaItem,
    RootMediaKind,
};

pub use writing::api::read_only::DocumentListing;
pub use writing::comments::{
    Comment, CommentAction, CommentCard, CommentEditState, CommentMessage, CommentPlacement,
    CommentRange, CommentReceipt, CommentStatus,
};
pub use writing::media::MediaSlice;
pub use writing::outside_files::{OutsideFile, OutsideKind, OutsideNotice};
pub use writing::payload::{
    BranchView, CommentCreated, CopyReceipt, Follow, OutsideChange, OutsidePassage, OutsidePiece,
    OutsidePieceKind, PartCoverReceipt, PartCoverView, Resume, SaveReceipt, VersionText,
};
pub use writing::point_of_view::{PointOfView, PointOfViewReceipt, PointOfViewRoot};

pub use notebook::api::entries::{Notebook, NotebookSection};
pub use notebook::api::marks::MarkedEntry;
pub use notebook::decisions::{
    DecisionMark, DecisionReport, PlotDecision, RetiredFinding, RetiredHit, RetiredPlace,
};
pub use notebook::notes::{NoteDraft, NotePage, NotePart};
pub use notebook::{NotebookEdit, NotebookEntry, UnreadableNote};

pub use material::canon::{
    CanonDocument, CanonDocumentView, CanonHit, CanonLineView, CanonProposal, CanonSceneView,
    CanonSearch, CanonSearchQuery,
};
pub use material::{MaterialPreview, MaterialUse, Spoken};

pub use language::api::norm::NormReport;
pub use language::api::tools::UnknownNameCard;
pub use language::dictation::settings::DictationSettings;
pub use language::dictation::{
    DictationEvent, DictationFailure, DictationModel, DownloadEnd, ModelFile, ModelManifest,
    Opened, Transport, delete_model, download_model, model_files, model_status, verify_model,
};
#[cfg(debug_assertions)]
pub use language::fixed_misspellings;
#[cfg(debug_assertions)]
pub use language::fixed_suggestions;
pub use language::listen::{ListenSettings, SpeechControl, SpeechEvent, SpeechPhase, SpeechVoice};
#[cfg(debug_assertions)]
pub use language::word_look_up::fixed_definition;
pub use language::word_look_up::{
    EditAction, LookUpIn, PasteOffer, WordEntry, look_up_address, word_entry,
};
pub use language::{
    IgnoreEdit, IgnoredWords, Speller, SpellingCheck, SpellingContext, SpellingEdit,
    SpellingParagraph, SpellingRange, SpellingResult, SpellingSettings, suggestions,
};

pub use voice::payload::{
    GapFrequency, GapSince, VoiceAction, VoiceChange, VoiceGap, VoiceKindView, VoiceLog,
    VoicePassage, VoicePending, VoiceSentence, VoiceSkillReceipt, VoiceToward, VoiceVersion,
    VoiceView,
};
pub use voice::preferences::{ExampleCard, PreferenceCard, PreferenceEdit, PreferencesView};
pub use voice::style::{
    DialectCard, ResourceCard, ResourceHolder, ResourcePart, StyleCapsView, StyleCard, StyleReport,
    StyleWork,
};
pub use voice::traits::VoicePart;

pub use publishing::deliveries::{Deliveries, Delivery, DeliveryChange, DeliveryMove};
pub use publishing::outputs::{OutputFormat, OutputsReceipt};
pub use publishing::payload::{
    BookChange, BookChoice, BookFailure, BookGroup, BookReceipt, BookSummary, BookWhy,
    PlannedReceipt, PublishInfo, PublishOutcome, PublishReceipt,
};
pub use publishing::publication::{
    Calendar, CalendarEntry, PublicationChange, StateReceipt, UnlockReceipt,
};

pub use documents::outline::{
    OutlineBreak, OutlineChange, OutlineGroup, OutlineLine, OutlineMark, OutlineMoveCheck,
    OutlineNaming, OutlineNarrator, OutlinePerson, OutlineReceipt, OutlineReference, OutlineRoot,
    OutlineRow, OutlineRuleView, OutlineRulesView, OutlineSection, OutlineSegment, OutlineState,
    OutlineStation, OutlineStructure, OutlineThreadType, OutlineUnit, OutlineView, OutlineVoice,
    SchemeStation, ThreadAt,
};
pub use documents::space_documents::{PracticeGuide, SpaceDocument, SpaceDocumentView};
pub use documents::views::{
    DocumentView, DocumentViewAction, DocumentViewData, DocumentViewReceipt, GenericView,
    GuideChecklistView, GuideExampleView, GuideItemView, GuideMarkView, GuideQuoteView,
    GuideSettledView, GuideToDo, GuideView, GuideViewAction, ToneDialView, ToneHeadView,
    ToneListView, ToneRuleView, ToneView, ViewCard, ViewDay, ViewLinks, ViewMark, ViewSaying,
    ViewSegment, ZeedDecisionState, ZeedDecisionView, ZeedPersonView, ZeedQuestionView, ZeedView,
};

pub use story::api::map_pins::MapPin;
pub use story::api::mentions::PreviewRoot;
pub use story::api::where_we_are::WhereWeAreView;
pub use story::continuity::{BrokenLink, LinkFile, LinkProblemKind};
pub use story::discoveries::{
    Discoveries, DiscoveryAhead, DiscoveryChange, DiscoveryClaim, DiscoveryClue, DiscoveryGroup,
    DiscoveryLook, DiscoveryMoment, DiscoveryPart, DiscoveryPerson, DiscoveryReceipt,
    DiscoverySecret, DiscoveryTrace, DiscoveryUnit, LookKind, MomentWhen, Stands, TraceKind,
};
pub use story::functions::{
    ArcFunction, CellState, CharacterFunction, FunctionCell, FunctionPart, FunctionWarning,
    MoveView, StoryFunctions, UnknownMove,
};
pub use story::index::{
    BoardColumn, BoardPart, BoardRow, ColumnGroup, ConnectionProblem, CraftRow, EdgeEnd,
    EdgeOrigin, EdgeOriginKind, FlatStretch, GroupSpan, HealthFinding, IndexedCraft, KnowledgeFact,
    LevelStretch, MapEdge, MapEdgeDetail, MapEdgeKind, MapFact, MapGroup, MapKnowledge, MapNode,
    MapView, MentionDraft, MentionMark, MentionRow, MetricType, MetricsBoard, MetricsDraft,
    NamedRoot, PartParagraph, PartWord, Placement, Presence, Question, QuestionKind,
    RelationScenes, RepeatedWord, RootKnowledge, RootMentions, RootMetrics, RootPair, ScaleMarks,
    SharedMention, SharedName, ThreadState, TimeScale, Timeline, TimelineEpisode, TimelineEvent,
    TimelinePart, TimelineThread, TogetherMember, TogetherPart, TogetherReason, TogetherScene,
    TogetherWhy, WorkMetrics, live_findings,
};
pub use story::metrics_aside::AsideChange;
pub use story::payload::{DatePart, FirstMention, MomentRoot, RootMoments, Understanding};
pub use story::presence::{PresenceChoice, PresencePreview, PresenceProposal, PresenceScope};
pub use story::setups::{SetupItem, SetupKind, StorySetups};
pub use story::story_scenes::{
    SceneRef, SceneSuggestions, StoryWarning, StoryWarningKind, TimelineScene,
};
pub use story::views::{ViewKind, ViewNews, WorkViews};
pub use story::who_knows::{
    KnowsCell, KnowsMoment, KnowsPerson, KnowsSecret, KnowsState, LaterKnows, WhoKnows,
};

pub use crate::team::assistants::Effort;
pub use crate::team::assistants::ListedModel;
pub use crate::team::assistants::ModelCatalogue;
pub use crate::team::assistants::ModelRoute;
pub use crate::team::assistants::ModelSettings;
pub use crate::team::assistants::Task;
pub use crate::team::assistants::TaskModel;
pub use crate::team::assistants::TaskRoute;
pub use crate::team::chat::ChatAction;
pub use crate::team::chat::ChatBranch;
pub use crate::team::chat::ChatCitation;
pub use crate::team::chat::ChatDecision;
pub use crate::team::chat::ChatPending;
pub use crate::team::chat::ChatPlace;
pub use crate::team::chat::ChatPlaceKind;
pub use crate::team::chat::ChatProposal;
pub use crate::team::chat::ChatRequest;
pub use crate::team::chat::ChatScreen;
pub use crate::team::chat::ChatStage;
pub use crate::team::chat::ChatTurn;
pub use crate::team::chat::ChatUpdate;
pub use crate::team::chat::ChatWriting;
pub use crate::team::chat::Conversation;
pub use crate::team::chat::ConversationChange;
pub use crate::team::chat::UndoScope;
pub use crate::team::closing::ChatRootProposal;
pub use crate::team::closing::CloseRootProposal;
pub use crate::team::closing::RootProposals;
pub use crate::team::drafts::DraftAction;
pub use crate::team::drafts::DraftCursor;
pub use crate::team::drafts::DraftNote;
pub use crate::team::drafts::DraftState;
pub use crate::team::drafts::DraftUpdate;
pub use crate::team::drafts::DraftVersion;
pub use crate::team::memory::AgentContext;
pub use crate::team::memory::AgentDocument;
pub use crate::team::memory::AgentDocumentView;
pub use crate::team::memory::AgentLayer;
pub use crate::team::memory::AgentNotice;
pub use crate::team::memory::MemoryEntry;
pub use crate::team::memory::MemoryKind;
pub use crate::team::memory::MemoryStatus;
pub use crate::team::memory::MemoryView;
pub use crate::team::memory::NoticeKind;
pub use crate::team::memory::Origin;
pub use crate::team::memory::Piece;
pub use crate::team::memory::PieceId;
pub use crate::team::memory::SentContext;
pub use crate::team::memory::SkillInfo;
pub use crate::team::memory::SkillKind;
pub use crate::team::memory::SkillMode;
pub use crate::team::memory::SkillSource;
pub use crate::team::memory::TrayDecision;
pub use crate::team::memory::TrayItem;
pub use crate::team::memory::TrayKind;
pub use crate::team::memory::TrayOffer;
pub use crate::team::memory::TrayOperation;
pub use crate::team::payload::CloseDecision;
pub use crate::team::payload::CloseKind;
pub use crate::team::payload::CloseProposal;
pub use crate::team::payload::ConsistencyProvider;
pub use crate::team::payload::CycleClose;
pub use crate::team::payload::DiscussionRequest;
pub use crate::team::payload::FoundOut;
pub use crate::team::payload::ReviewProgress;
pub use crate::team::payload::ReviewSelection;
pub use crate::team::payload::ReviewStage;
pub use crate::team::payload::SameModelReason;
pub use crate::team::proposals::ParagraphChange;
pub use crate::team::proposals::ParagraphProposal;
pub use crate::team::proposals::ProposalKind;
pub use crate::team::proposals::ViewDocument;
pub use crate::team::proposals::ViewMarksOutcome;
pub use crate::team::proposals::ViewMarksReading;
pub use crate::team::review::LastReading;
pub use crate::team::review::ReadingDone;
pub use crate::team::review::ReadingRequest;
pub use crate::team::review::SecondReadingOutcome;
pub use crate::team::review::SecondReadingRecord;
pub use crate::team::review::SecondReadingRequest;
pub use crate::team::review::SecondReadingRun;
pub use crate::team::review::SecondReadingSkip;
pub use crate::team::review::SecondReadingState;
pub use crate::team::review::SecondReadingTrigger;

pub use search::work_search::{
    SearchArea, SearchAreaResults, SearchContext, SearchCounts, SearchGroup, SearchPage,
    SearchPlace, SearchRange, SearchRecheck, SearchReport, SearchResult, SearchSpeaker, SearchSpot,
    SearchUnread, SearchWordCount,
};

pub use library::add_tree::{ComeIn, FolderHolds, FolderOffer, FolderUse, PickedFolder};
pub use library::finder::{RevealTarget, SystemPane};
pub use library::new_tree::{CreatedTree, NewTreeOptions};
pub use library::payload::{Followed, SpaceStatus, WorkSummary};
pub use library::settings::{Font, LayoutSettings, LibraryOrder, TextSettings, Width};
pub use library::space::{
    Appearance, FolderEntry, FolderEntryKind, FolderPreview, PlannedDelivery, SpaceChoice,
    VersionsState,
};

pub use bring_in::migration::{
    BibleKind, ConflictChoice, ConflictKind, ConflictTexts, DraftFrom, Duplicate, FileDecision,
    GroupDecision, GroupKind, HandFile, HandReason, Inventory, ItemField, ItemFieldKind, KitBy,
    KitOption, Migration, MigrationConflict, MigrationGroup, MigrationItem, MigrationOffer,
    MigrationProblem, MigrationReport, MigrationStage, NameSource, PlaceLevel, PlanHow, PlanKind,
    PlanRow, PlannedWork, SpaceName, SpacePlan, UnreadableFile, WorkHow,
};

pub use cloud::api::{CloudKeys, GithubCopies, GithubCopy};
pub use cloud::payload::{
    CloudAnswer, CloudArriving, CloudArrivingTree, CloudChange, CloudChangeDetail, CloudConnect,
    CloudDay, CloudDeletedTree, CloudDevice, CloudFile, CloudFound, CloudIncoming,
    CloudJoinedParagraph, CloudOutcome, CloudPassage, CloudPlace, CloudProgress, CloudQuestion,
    CloudQuestionKind, CloudRefusal, CloudState, CloudStatus,
};
pub use cloud::sign_in::{GithubCreate, GithubPage, GithubSignIn};
pub use cloud::{
    CloudLeftWhy, FileChange, FileChangeKind, FileJoined, FileLevel, FileSummary, SummaryKind,
};

pub use phone::ai::{Flushed, FlushedOne, Queued, QueuedKind};
pub use phone::api::rounds::{ConflictView, Leaving, StartedOver, SyncState};
pub use phone::bring_in::{CopiedFolder, LeftFile, LeftWhy};
pub use phone::host::ai::{AiCall, AiContext, AiReply, CloseStep, LineChoice, ModelChoice};
pub use phone::host::bring_in::{Asking, BringInCall, BringInReply};
pub use phone::link::{
    Agents, Caller, ClientError, Clock, HUB_PROTOCOL, HelloReply, Host, Hub, HubConfig, HubView,
    Identity, MacTarget, PairedDevice, PairedMac, PairingConfirm, PairingOffer, PairingPayload,
    PayloadError, Route, Session, confirmation_code, fingerprint_of, hello, pair, route_of,
};
pub use phone::notes::{MergedNotes, Note, NoteConflict, PartNotes};
pub use phone::records::{PhoneRecord, TreeRecord};
pub use phone::rounds::told::{SyncChoice, SyncError, SyncProgress, SyncReport, SyncStage};
pub use phone::rounds::{
    Begin, Call, Conflict, FileState, Hunk, Merged, Reply, Snapshot, SyncContext,
};
