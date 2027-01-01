use ts_rs::{Config, TS};

use crate::base::assistants::{ClaudeStatus, CodexStatus, Model};
use crate::base::error::{ApiError, ErrorCode};
use crate::base::trouble_log::ScreenTrouble;
use crate::base::who::CommentAuthor;
use crate::bring_in::migration::{
    BibleKind, ConflictChoice, ConflictKind, ConflictTexts, DraftFrom, Duplicate, FileDecision,
    GroupDecision, GroupKind, HandFile, HandReason, Inventory, ItemField, ItemFieldKind, KitBy,
    KitOption, Migration, MigrationConflict, MigrationGroup, MigrationItem, MigrationOffer,
    MigrationProblem, MigrationReport, MigrationStage, NameSource, PlaceLevel, PlanHow, PlanKind,
    PlanRow, PlannedWork, SpaceName, SpacePlan, UnreadableFile, WorkHow,
};
use crate::documents::outline::{
    self, OutlinePerson, OutlineReference, OutlineRow, OutlineSection, OutlineStructure,
};
use crate::documents::space_documents::{PracticeGuide, SpaceDocument, SpaceDocumentView};
use crate::kit::CommentLabel;
use crate::kit::choice::{KitChoice, WorkForm};
use crate::kit::payload::{
    Gender, InsertWords, MapStyle, NumberingMode, NumeralStyle, ReviewReading, RootField,
    RootReference, RootType, TypeInfo, TypeOrigin, WorkType, WorkTypes,
};
use crate::kit::species::{SpeciesChoice, SpeciesEdit, SpeciesLevel, SpeciesView};
use crate::kit::templates::{
    HoldsPreview, TemplatePlace, TemplatePropertyEdit, TemplatePropertyView, TemplateSwitch,
    TemplateView,
};
use crate::language::api::norm::NormReport;
use crate::language::api::tools::UnknownNameCard;
use crate::language::dictation::settings::DictationSettings;
use crate::language::dictation::{DictationEvent, DictationFailure, DictationModel};
use crate::language::listen::{
    ListenSettings, SpeechControl, SpeechEvent, SpeechPhase, SpeechVoice,
};
use crate::language::word_look_up::{EditAction, LookUpIn, PasteOffer, WordEntry};
use crate::language::{
    IgnoreEdit, IgnoredWords, SpellingCheck, SpellingEdit, SpellingParagraph, SpellingRange,
    SpellingResult, SpellingSettings,
};
use crate::library::add_tree::{ComeIn, FolderHolds, FolderOffer, FolderUse, PickedFolder};
use crate::library::finder::{RevealTarget, SystemPane};
use crate::library::new_tree::{CreatedTree, NewTreeOptions};
use crate::library::payload::{Followed, SpaceStatus, WorkSummary};
use crate::library::settings::{Font, LayoutSettings, LibraryOrder, TextSettings, Width};
use crate::library::space::{
    Appearance, FolderEntry, FolderEntryKind, FolderPreview, PlannedDelivery, SpaceChoice,
    VersionsState,
};
use crate::material::{self, canon};
use crate::notebook::api::entries::{Notebook, NotebookSection};
use crate::notebook::api::marks::MarkedEntry;
use crate::notebook::decisions::{
    DecisionMark, DecisionReport, PlotDecision, RetiredFinding, RetiredHit, RetiredPlace,
};
use crate::notebook::notes::{NoteDraft, NotePage, NotePart};
use crate::notebook::{EntryMedia, NotebookEdit, NotebookEntry, UnreadableNote};
use crate::phone::ai::{Flushed, FlushedOne, Queued, QueuedKind};
use crate::phone::api::rounds::{ConflictView, SyncState};
use crate::phone::host::ai::{
    AiCall, AiReply, CloseStep, LineChoice, ModelChoice, SecondReadingAsk,
};
use crate::phone::host::bring_in::{Asking, BringInCall, BringInReply};
use crate::phone::link::{HubView, PairedDevice, PairingConfirm, PairingOffer};
use crate::phone::notes::NoteConflict;
use crate::phone::records::{PhoneRecord, TreeRecord};
use crate::phone::rounds::Hunk;
use crate::phone::rounds::told::{LeftView, SyncProgress, SyncStage};
use crate::publishing::deliveries::{Deliveries, Delivery, DeliveryChange, DeliveryMove};
use crate::publishing::outputs::{OutputFormat, OutputsReceipt};
use crate::publishing::payload::{
    BookChange, BookChoice, BookFailure, BookGroup, BookReceipt, BookSummary, BookWhy,
    PlannedReceipt, PublishInfo, PublishOutcome, PublishReceipt,
};
use crate::publishing::publication::{
    Calendar, CalendarEntry, PublicationChange, StateReceipt, UnlockReceipt,
};
use crate::roots::api::links::LinkRepairText;
use crate::roots::archived::{
    ArchivedNote, ArchivedReceipt, ArchivedRefusal, ArchivedRefused, ArchivedRoots,
};
use crate::roots::page::{
    IncomingConnection, IncomingKnowledge, IncomingLink, RemovedProperty, RootPageData,
    RootSourceView, UsedProperty,
};
use crate::roots::payload::{
    RootCatalogue, RootCell, RootContext, RootEdits, RootFieldEdit, RootGroup, RootRecordEdit,
    RootRelation, RootSummary, RootValue, RootView, WhereWeAre,
};
use crate::roots::property_views::{
    ConnectionView, LabelView, MomentView, PlannedView, PropertyChange, PropertyValueView,
    PropertyView, RootProperties, SinceBranch,
};
use crate::roots::{self, RootMedia, RootMediaEdit, RootMediaItem, RootMediaKind, additions};
use crate::search::work_search::{
    SearchArea, SearchAreaResults, SearchContext, SearchCounts, SearchGroup, SearchPage,
    SearchPlace, SearchRange, SearchRecheck, SearchReport, SearchResult, SearchSpeaker, SearchSpot,
    SearchUnread, SearchWordCount,
};
use crate::store::decisions::{CloseStatus, CommentReason};
use crate::store::layout::{DocumentKind, PlaceKind};
use crate::store::payload::{NamedOutcome, VersionInfo, VersionList};
use crate::store::undo::Undoable;
use crate::story::api::map_pins::MapPin;
use crate::story::api::mentions::PreviewRoot;
use crate::story::api::where_we_are;
use crate::story::continuity::{BrokenLink, LinkFile, LinkProblemKind};
use crate::story::index::{
    BoardColumn, BoardPart, BoardRow, ColumnGroup, ConnectionProblem, CraftRow, FlatStretch,
    GroupSpan, HealthFinding, IndexedCraft, LevelStretch, MentionDraft, MentionMark, MentionRow,
    MetricType, MetricsBoard, MetricsDraft, NamedRoot, PartParagraph, PartWord, Presence, Question,
    QuestionKind, RelationScenes, RepeatedWord, RootMentions, RootMetrics, RootPair, SharedMention,
    SharedName, TogetherMember, TogetherPart, TogetherReason, TogetherScene, TogetherWhy,
    WorkMetrics, map_declarations, timeline_declarations,
};
use crate::story::metrics_aside::AsideChange;
use crate::story::{
    self, discoveries, functions, presence, setups, story_scenes, views, who_knows,
};
use crate::team::assistants::{ListedModel, ModelCatalogue, ModelSettings, Task, TaskModel};
use crate::team::chat::{
    ChatAction, ChatBranch, ChatCitation, ChatDecision, ChatPending, ChatPlace, ChatPlaceKind,
    ChatProposal, ChatProposalKind, ChatRequest, ChatScreen, ChatStage, ChatTurn, ChatUpdate,
    ChatWriting, Conversation, ConversationChange, UndoScope,
};
use crate::team::drafts::{
    Anchor as DraftAnchor, DraftAction, DraftCursor, DraftNote, DraftState, DraftUpdate,
    DraftVersion,
};
use crate::team::memory::{SkillInfo, SkillKind, SkillMode, SkillSource};
use crate::team::payload::{
    CloseDecision, CloseKind, CloseProposal, ConsistencyProvider, CycleClose, DiscussionRequest,
    FoundOut, ReviewProgress, ReviewSelection, ReviewStage, SameModelReason,
};
use crate::team::proposals::{
    ChangeBlock, ChangeCard, ChangeItem, NewProperty, NoteEdit, PartEdit, ProposedChange, RootEdit,
    SceneEdit, ShownProperty, TemplateChange, TreeSetting,
};
use crate::team::review::{
    LastReading, ReadingDone, ReadingRequest, SecondReadingOutcome, SecondReadingRecord,
    SecondReadingRequest, SecondReadingRun, SecondReadingSkip, SecondReadingState,
    SecondReadingTrigger,
};
use crate::text::paragraphs::MentionParagraph;
use crate::text::payload::{
    Block, BlockEdit, LeftBlock, MediaBlockKind, NormKind, NormPiece, NormSlip, RichAlign,
    RichBlock, RichItem, RichList, Run, WorkBlockKind,
};
use crate::text::scenes;
use crate::tree::draft::{
    RootDecision, RootIdea, RootIdeaCard, TreeDetails, TreeDraft, TreeReply, TreeTurn, Zeed,
    ZeedField,
};
use crate::tree::payload::{
    AddOption, AddParent, AddedBranch, ArchivedBranch, BranchMove, BranchNode, BranchStatus,
    DeletedFile, DeletedKind, MovedBranch, NodeStatus, Preparation, PreparationRoot, TreeEdit,
    TreeState, WorkDocument, WorkView,
};
use crate::voice::payload::{
    GapFrequency, GapSince, NewExample, TraitAt, VoiceAction, VoiceChange, VoiceEvidence,
    VoiceExample, VoiceGap, VoiceKindView, VoiceLog, VoiceMoved, VoicePassage, VoicePending,
    VoicePlace, VoiceQuote, VoiceSentence, VoiceSkillReceipt, VoiceToward, VoiceTrait,
    VoiceVersion, VoiceView,
};
use crate::voice::preferences::{ExampleCard, PreferenceCard, PreferenceEdit, PreferencesView};
use crate::writing::comments::{
    Comment, CommentAction, CommentCard, CommentEditState, CommentMessage, CommentPlacement,
    CommentRange, CommentReceipt, CommentStatus,
};
use crate::writing::outside_files::{OutsideFile, OutsideKind, OutsideNotice};
use crate::writing::payload::{
    BranchView, CommentCreated, CopyReceipt, Follow, OutsideChange, OutsidePassage, OutsidePiece,
    OutsidePieceKind, PartCoverReceipt, PartCoverView, Resume, SaveReceipt, VersionText,
};
use crate::writing::point_of_view;

const HEADER: &str = "// Generated from the Rust payload types by `cargo run -p vivarium-app --example export_bindings`.\n\
// Do not edit by hand: change the Rust type and generate this file again.\n";

/// What the phone reads of a sync with its Mac.
fn sync_declarations(cfg: &Config) -> [String; 7] {
    [
        Hunk::decl(cfg),
        NoteConflict::decl(cfg),
        ConflictView::decl(cfg),
        LeftView::decl(cfg),
        SyncState::decl(cfg),
        SyncStage::decl(cfg),
        SyncProgress::decl(cfg),
    ]
}

/// The hub's: the paired devices and the pairing window Ajustes › Conexiones shows.
fn hub_declarations(cfg: &Config) -> [String; 4] {
    [
        PairingConfirm::decl(cfg),
        PairedDevice::decl(cfg),
        PairingOffer::decl(cfg),
        HubView::decl(cfg),
    ]
}

/// What the phone says to its Mac's team and hears from it, and what waits on the phone for the Mac to take it.
fn phone_ai_declarations(cfg: &Config) -> [String; 13] {
    [
        DraftAnchor::decl(cfg),
        SecondReadingAsk::decl(cfg),
        CloseStep::decl(cfg),
        ModelChoice::decl(cfg),
        LineChoice::decl(cfg),
        TreeRecord::decl(cfg),
        PhoneRecord::decl(cfg),
        AiCall::decl(cfg),
        AiReply::decl(cfg),
        QueuedKind::decl(cfg),
        Queued::decl(cfg),
        FlushedOne::decl(cfg),
        Flushed::decl(cfg),
    ]
}

/// What the phone says to its Mac to bring a folder in, and hears back.
fn phone_bring_in_declarations(cfg: &Config) -> [String; 3] {
    [
        BringInCall::decl(cfg),
        Asking::decl(cfg),
        BringInReply::decl(cfg),
    ]
}

/// What the phone and its Mac say to each other: the pairing, the team and a folder brought in.
fn phone_declarations(cfg: &Config) -> impl Iterator<Item = String> {
    hub_declarations(cfg)
        .into_iter()
        .chain(phone_ai_declarations(cfg))
        .chain(phone_bring_in_declarations(cfg))
}

fn declarations(cfg: &Config) -> Vec<String> {
    [
        ErrorCode::decl(cfg),
        ApiError::decl(cfg),
        Gender::decl(cfg),
        TypeInfo::decl(cfg),
        NumberingMode::decl(cfg),
        NumeralStyle::decl(cfg),
        TypeOrigin::decl(cfg),
        WorkType::decl(cfg),
        WorkTypes::decl(cfg),
        NodeStatus::decl(cfg),
        BranchStatus::decl(cfg),
        WorkSummary::decl(cfg),
        Followed::decl(cfg),
        SpaceStatus::decl(cfg),
        BranchNode::decl(cfg),
        DocumentKind::decl(cfg),
        WorkDocument::decl(cfg),
        WorkView::decl(cfg),
        Run::decl(cfg),
        Block::decl(cfg),
        MediaBlockKind::decl(cfg),
        PartCoverView::decl(cfg),
        PartCoverReceipt::decl(cfg),
        MapPin::decl(cfg),
        ArchivedNote::decl(cfg),
        ArchivedRoots::decl(cfg),
        ArchivedRefusal::decl(cfg),
        ArchivedReceipt::decl(cfg),
        ArchivedRefused::decl(cfg),
    ]
    .into_iter()
    .chain(tree_declarations(cfg))
    .chain(delivery_declarations(cfg))
    .chain(comment_declarations(cfg))
    .chain(branch_declarations(cfg))
    .chain(shell_declarations(cfg))
    .chain(space_declarations(cfg))
    .chain(close_declarations(cfg))
    .chain(root_declarations(cfg))
    .chain(voice_declarations(cfg))
    .chain(mention_declarations(cfg))
    .chain(review_declarations(cfg))
    .chain(metrics_declarations(cfg))
    .chain(language_declarations(cfg))
    .chain(style_declarations(cfg))
    .chain(where_we_are::declarations(cfg))
    .chain(phone_declarations(cfg))
    .chain(page_declarations(cfg))
    .collect()
}

/// The pages that span a work: the search and the views of «Vistas».
fn page_declarations(cfg: &Config) -> impl Iterator<Item = String> {
    search_declarations(cfg)
        .into_iter()
        .chain(views::declarations(cfg))
}

/// «Buscar en toda la obra».
fn search_declarations(cfg: &Config) -> [String; 15] {
    [
        SearchArea::decl(cfg),
        SearchCounts::decl(cfg),
        SearchReport::decl(cfg),
        SearchAreaResults::decl(cfg),
        SearchGroup::decl(cfg),
        SearchPage::decl(cfg),
        SearchResult::decl(cfg),
        SearchRange::decl(cfg),
        SearchContext::decl(cfg),
        SearchPlace::decl(cfg),
        SearchSpeaker::decl(cfg),
        SearchSpot::decl(cfg),
        SearchWordCount::decl(cfg),
        SearchUnread::decl(cfg),
        SearchRecheck::decl(cfg),
    ]
}

/// What the author does with whole trees in the library, and the folders that can come into it.
fn tree_declarations(cfg: &Config) -> [String; 7] {
    [
        TreeState::decl(cfg),
        LibraryOrder::decl(cfg),
        FolderUse::decl(cfg),
        FolderHolds::decl(cfg),
        FolderOffer::decl(cfg),
        PickedFolder::decl(cfg),
        ComeIn::decl(cfg),
    ]
}

/// Entregas and the notebook's actions that can be taken back.
fn delivery_declarations(cfg: &Config) -> [String; 7] {
    [
        Delivery::decl(cfg),
        Deliveries::decl(cfg),
        DeliveryChange::decl(cfg),
        DeliveryMove::decl(cfg),
        Undoable::decl(cfg),
        DecisionMark::decl(cfg),
        MarkedEntry::decl(cfg),
    ]
}

/// The language and craft types: ignored words, suggestions' companions and the unknown-name card.
fn language_declarations(cfg: &Config) -> [String; 28] {
    [
        UnknownNameCard::decl(cfg),
        PlotDecision::decl(cfg),
        Notebook::decl(cfg),
        NotebookSection::decl(cfg),
        NotebookEntry::decl(cfg),
        EntryMedia::decl(cfg),
        NotebookEdit::decl(cfg),
        UnreadableNote::decl(cfg),
        NotePart::decl(cfg),
        NotePage::decl(cfg),
        NoteDraft::decl(cfg),
        OutlineStructure::decl(cfg),
        OutlineSection::decl(cfg),
        OutlineRow::decl(cfg),
        OutlineReference::decl(cfg),
        OutlinePerson::decl(cfg),
        PlaceKind::decl(cfg),
        LinkProblemKind::decl(cfg),
        BrokenLink::decl(cfg),
        LinkFile::decl(cfg),
        LinkRepairText::decl(cfg),
        RetiredHit::decl(cfg),
        RetiredPlace::decl(cfg),
        DecisionReport::decl(cfg),
        RetiredFinding::decl(cfg),
        FlatStretch::decl(cfg),
        IgnoredWords::decl(cfg),
        IgnoreEdit::decl(cfg),
    ]
}

/// The style and preference types: the caps, what a part says against them and the author's rules; and the menu on the text.
fn style_declarations(cfg: &Config) -> [String; 16] {
    use crate::voice::style::{
        DialectCard, ResourceCard, ResourceHolder, ResourcePart, StyleCapsView, StyleCard,
        StyleReport, StyleWork,
    };
    [
        WordEntry::decl(cfg),
        LookUpIn::decl(cfg),
        EditAction::decl(cfg),
        PasteOffer::decl(cfg),
        StyleWork::decl(cfg),
        StyleCapsView::decl(cfg),
        StyleCard::decl(cfg),
        DialectCard::decl(cfg),
        ResourcePart::decl(cfg),
        ResourceHolder::decl(cfg),
        ResourceCard::decl(cfg),
        StyleReport::decl(cfg),
        ExampleCard::decl(cfg),
        PreferenceCard::decl(cfg),
        PreferencesView::decl(cfg),
        PreferenceEdit::decl(cfg),
    ]
}

fn branch_declarations(cfg: &Config) -> [String; 46] {
    [
        RichList::decl(cfg),
        RichAlign::decl(cfg),
        RichItem::decl(cfg),
        RichBlock::decl(cfg),
        BranchView::decl(cfg),
        WhereWeAre::decl(cfg),
        Follow::decl(cfg),
        Resume::decl(cfg),
        BlockEdit::decl(cfg),
        SaveReceipt::decl(cfg),
        PlannedReceipt::decl(cfg),
        CopyReceipt::decl(cfg),
        LeftBlock::decl(cfg),
        WorkBlockKind::decl(cfg),
        InsertWords::decl(cfg),
        BookChoice::decl(cfg),
        BookFailure::decl(cfg),
        BookGroup::decl(cfg),
        BookReceipt::decl(cfg),
        BookSummary::decl(cfg),
        BookChange::decl(cfg),
        BookWhy::decl(cfg),
        AddParent::decl(cfg),
        AddOption::decl(cfg),
        AddedBranch::decl(cfg),
        BranchMove::decl(cfg),
        MovedBranch::decl(cfg),
        Preparation::decl(cfg),
        PreparationRoot::decl(cfg),
        OutsideChange::decl(cfg),
        OutsideKind::decl(cfg),
        OutsideFile::decl(cfg),
        OutsideNotice::decl(cfg),
        OutsidePieceKind::decl(cfg),
        OutsidePiece::decl(cfg),
        OutsidePassage::decl(cfg),
        NormKind::decl(cfg),
        NormPiece::decl(cfg),
        NormSlip::decl(cfg),
        NormReport::decl(cfg),
        VersionInfo::decl(cfg),
        VersionList::decl(cfg),
        VersionText::decl(cfg),
        PublishInfo::decl(cfg),
        PublishOutcome::decl(cfg),
        PublishReceipt::decl(cfg),
    ]
}

/// The shapes of the workspace shell: archived branches, edits to the tree, named versions.
fn shell_declarations(cfg: &Config) -> [String; 8] {
    [
        SpaceDocument::decl(cfg),
        SpaceDocumentView::decl(cfg),
        PracticeGuide::decl(cfg),
        ArchivedBranch::decl(cfg),
        DeletedFile::decl(cfg),
        DeletedKind::decl(cfg),
        TreeEdit::decl(cfg),
        NamedOutcome::decl(cfg),
    ]
}

fn close_declarations(cfg: &Config) -> [String; 6] {
    [
        CloseStatus::decl(cfg),
        CloseKind::decl(cfg),
        FoundOut::decl(cfg),
        CloseDecision::decl(cfg),
        CloseProposal::decl(cfg),
        CycleClose::decl(cfg),
    ]
}

fn voice_declarations(cfg: &Config) -> [String; 22] {
    [
        VoiceEvidence::decl(cfg),
        VoicePending::decl(cfg),
        GapFrequency::decl(cfg),
        GapSince::decl(cfg),
        VoiceToward::decl(cfg),
        VoiceChange::decl(cfg),
        VoicePassage::decl(cfg),
        VoiceGap::decl(cfg),
        VoiceKindView::decl(cfg),
        VoiceLog::decl(cfg),
        VoiceView::decl(cfg),
        VoiceSkillReceipt::decl(cfg),
        VoiceQuote::decl(cfg),
        VoicePlace::decl(cfg),
        VoiceMoved::decl(cfg),
        VoiceExample::decl(cfg),
        VoiceTrait::decl(cfg),
        TraitAt::decl(cfg),
        NewExample::decl(cfg),
        VoiceAction::decl(cfg),
        VoiceVersion::decl(cfg),
        VoiceSentence::decl(cfg),
    ]
}

fn metrics_declarations(cfg: &Config) -> [String; 26] {
    [
        HealthFinding::decl(cfg),
        ConnectionProblem::decl(cfg),
        Presence::decl(cfg),
        RepeatedWord::decl(cfg),
        IndexedCraft::decl(cfg),
        CraftRow::decl(cfg),
        RootMetrics::decl(cfg),
        RootPair::decl(cfg),
        MetricType::decl(cfg),
        GroupSpan::decl(cfg),
        WorkMetrics::decl(cfg),
        MetricsDraft::decl(cfg),
        MetricsBoard::decl(cfg),
        BoardPart::decl(cfg),
        BoardColumn::decl(cfg),
        LevelStretch::decl(cfg),
        ColumnGroup::decl(cfg),
        BoardRow::decl(cfg),
        QuestionKind::decl(cfg),
        NamedRoot::decl(cfg),
        Question::decl(cfg),
        SharedMention::decl(cfg),
        SharedName::decl(cfg),
        PartParagraph::decl(cfg),
        PartWord::decl(cfg),
        AsideChange::decl(cfg),
    ]
}

fn space_declarations(cfg: &Config) -> [String; 18] {
    [
        FolderEntryKind::decl(cfg),
        FolderEntry::decl(cfg),
        FolderPreview::decl(cfg),
        SpaceChoice::decl(cfg),
        RevealTarget::decl(cfg),
        SystemPane::decl(cfg),
        WorkForm::decl(cfg),
        KitChoice::decl(cfg),
        Zeed::decl(cfg),
        TreeDetails::decl(cfg),
        TreeTurn::decl(cfg),
        RootIdea::decl(cfg),
        RootDecision::decl(cfg),
        RootIdeaCard::decl(cfg),
        TreeDraft::decl(cfg),
        TreeReply::decl(cfg),
        NewTreeOptions::decl(cfg),
        CreatedTree::decl(cfg),
    ]
}

fn comment_declarations(cfg: &Config) -> [String; 13] {
    [
        CommentAuthor::decl(cfg),
        CommentLabel::decl(cfg),
        CommentStatus::decl(cfg),
        CommentReason::decl(cfg),
        CommentMessage::decl(cfg),
        Comment::decl(cfg),
        CommentRange::decl(cfg),
        CommentPlacement::decl(cfg),
        CommentEditState::decl(cfg),
        CommentCard::decl(cfg),
        CommentAction::decl(cfg),
        CommentReceipt::decl(cfg),
        CommentCreated::decl(cfg),
    ]
}

/// The roots' types, kept apart so each list of declarations stays short.
fn root_declarations(cfg: &Config) -> Vec<String> {
    vec![
        RootCatalogue::decl(cfg),
        RootRelation::decl(cfg),
        RootCell::decl(cfg),
        RootEdits::decl(cfg),
        RootField::decl(cfg),
        RootFieldEdit::decl(cfg),
        RootGroup::decl(cfg),
        RootRecordEdit::decl(cfg),
        RootReference::decl(cfg),
        RootSummary::decl(cfg),
        RootType::decl(cfg),
        MapStyle::decl(cfg),
        RootValue::decl(cfg),
        RootView::decl(cfg),
        RootContext::decl(cfg),
        TemplatePropertyView::decl(cfg),
        TemplateView::decl(cfg),
        RootSourceView::decl(cfg),
        IncomingConnection::decl(cfg),
        IncomingLink::decl(cfg),
        IncomingKnowledge::decl(cfg),
        RootPageData::decl(cfg),
        UsedProperty::decl(cfg),
        RemovedProperty::decl(cfg),
        TemplatePlace::decl(cfg),
        HoldsPreview::decl(cfg),
        TemplateSwitch::decl(cfg),
        SpeciesChoice::decl(cfg),
        SpeciesLevel::decl(cfg),
        SpeciesView::decl(cfg),
        PropertyValueView::decl(cfg),
        PropertyView::decl(cfg),
        LabelView::decl(cfg),
        ConnectionView::decl(cfg),
        RootProperties::decl(cfg),
        PropertyChange::decl(cfg),
        MomentView::decl(cfg),
        PlannedView::decl(cfg),
        SinceBranch::decl(cfg),
        TemplatePropertyEdit::decl(cfg),
        SpeciesEdit::decl(cfg),
        RootMedia::decl(cfg),
        RootMediaItem::decl(cfg),
        RootMediaKind::decl(cfg),
        RootMediaEdit::decl(cfg),
    ]
}

fn mention_declarations(cfg: &Config) -> [String; 12] {
    [
        TogetherReason::decl(cfg),
        TogetherWhy::decl(cfg),
        RelationScenes::decl(cfg),
        TogetherMember::decl(cfg),
        TogetherPart::decl(cfg),
        TogetherScene::decl(cfg),
        MentionDraft::decl(cfg),
        MentionMark::decl(cfg),
        MentionParagraph::decl(cfg),
        MentionRow::decl(cfg),
        PreviewRoot::decl(cfg),
        RootMentions::decl(cfg),
    ]
}

fn review_declarations(cfg: &Config) -> [String; 19] {
    [
        ClaudeStatus::decl(cfg),
        CodexStatus::decl(cfg),
        ConsistencyProvider::decl(cfg),
        SameModelReason::decl(cfg),
        ReviewReading::decl(cfg),
        ReviewStage::decl(cfg),
        ReviewSelection::decl(cfg),
        ReviewProgress::decl(cfg),
        DiscussionRequest::decl(cfg),
        SecondReadingTrigger::decl(cfg),
        SecondReadingSkip::decl(cfg),
        SecondReadingOutcome::decl(cfg),
        SecondReadingRecord::decl(cfg),
        SecondReadingState::decl(cfg),
        SecondReadingRequest::decl(cfg),
        SecondReadingRun::decl(cfg),
        ReadingRequest::decl(cfg),
        ReadingDone::decl(cfg),
        LastReading::decl(cfg),
    ]
}

fn chat_declarations(cfg: &Config) -> [String; 30] {
    [
        ConversationChange::decl(cfg),
        ChatBranch::decl(cfg),
        ChatStage::decl(cfg),
        ChatDecision::decl(cfg),
        ChatPending::decl(cfg),
        ChatProposalKind::decl(cfg),
        ProposedChange::decl(cfg),
        NewProperty::decl(cfg),
        RootEdit::decl(cfg),
        PartEdit::decl(cfg),
        SceneEdit::decl(cfg),
        NoteEdit::decl(cfg),
        ShownProperty::decl(cfg),
        TemplateChange::decl(cfg),
        TreeSetting::decl(cfg),
        ChangeBlock::decl(cfg),
        ChangeItem::decl(cfg),
        ChangeCard::decl(cfg),
        ChatProposal::decl(cfg),
        ChatPlaceKind::decl(cfg),
        ChatPlace::decl(cfg),
        ChatCitation::decl(cfg),
        ChatScreen::decl(cfg),
        ChatTurn::decl(cfg),
        Conversation::decl(cfg),
        ChatRequest::decl(cfg),
        ChatAction::decl(cfg),
        UndoScope::decl(cfg),
        ChatUpdate::decl(cfg),
        ChatWriting::decl(cfg),
    ]
}

/// The library's own types: versions, planned deliveries
fn library_declarations(cfg: &Config) -> Vec<String> {
    vec![
        ZeedField::decl(cfg),
        PlannedDelivery::decl(cfg),
        VersionsState::decl(cfg),
        PublicationChange::decl(cfg),
        StateReceipt::decl(cfg),
        UnlockReceipt::decl(cfg),
        CalendarEntry::decl(cfg),
        Calendar::decl(cfg),
        OutputFormat::decl(cfg),
        OutputsReceipt::decl(cfg),
    ]
}

fn migration_declarations(cfg: &Config) -> Vec<String> {
    vec![
        MigrationStage::decl(cfg),
        MigrationOffer::decl(cfg),
        PlanHow::decl(cfg),
        PlanKind::decl(cfg),
        PlanRow::decl(cfg),
        Inventory::decl(cfg),
        GroupKind::decl(cfg),
        BibleKind::decl(cfg),
        GroupDecision::decl(cfg),
        ItemFieldKind::decl(cfg),
        ItemField::decl(cfg),
        PlaceLevel::decl(cfg),
        DraftFrom::decl(cfg),
        MigrationItem::decl(cfg),
        MigrationGroup::decl(cfg),
        MigrationProblem::decl(cfg),
        HandReason::decl(cfg),
        HandFile::decl(cfg),
        FileDecision::decl(cfg),
        UnreadableFile::decl(cfg),
        ConflictChoice::decl(cfg),
        ConflictKind::decl(cfg),
        MigrationConflict::decl(cfg),
        ConflictTexts::decl(cfg),
        MigrationReport::decl(cfg),
        Migration::decl(cfg),
        WorkHow::decl(cfg),
        KitBy::decl(cfg),
        NameSource::decl(cfg),
        KitOption::decl(cfg),
        SpaceName::decl(cfg),
        PlannedWork::decl(cfg),
        Duplicate::decl(cfg),
        SpacePlan::decl(cfg),
    ]
}

/// `Array<T>` written as `T[]`, the form the UI's lint asks for.
fn short_arrays(text: &str) -> String {
    let mut out = text.to_owned();
    while let Some(at) = out.rfind("Array<") {
        let start = at + "Array<".len();
        let Some(end) = out[start..].find('>').map(|end| start + end) else {
            break;
        };
        let element = &out[start..end];
        let array = if element.contains(" | ") && !element.starts_with('(') {
            format!("({element})[]")
        } else {
            format!("{element}[]")
        };
        out.replace_range(at..=end, &array);
    }
    out
}

/// An object type alias written as an `interface`, the form the UI's lint asks for; unions stay as they are.
fn as_interface(decl: &str) -> String {
    let object = decl
        .strip_prefix("type ")
        .and_then(|rest| rest.split_once(" = {"))
        .filter(|(_, body)| !body.contains("} | {"));
    match object {
        Some((name, body)) => format!(
            "interface {name} {{{}",
            body.strip_suffix("};")
                .map_or_else(|| body.to_owned(), |inner| format!("{inner}}}"))
        ),
        None => decl.to_owned(),
    }
}

/// Which model does each task, and what each tool says it offers.
fn model_declarations(cfg: &Config) -> [String; 6] {
    [
        Task::decl(cfg),
        Model::decl(cfg),
        TaskModel::decl(cfg),
        ModelSettings::decl(cfg),
        ListedModel::decl(cfg),
        ModelCatalogue::decl(cfg),
    ]
}

/// The declarations of the types of the story: its scenes, canon, character functions and setups, and the roots.
fn story_declarations(cfg: &Config) -> Vec<String> {
    scenes::declarations(cfg)
        .into_iter()
        .chain(canon::declarations(cfg))
        .chain(material::declarations(cfg))
        .chain(story_scenes::declarations(cfg))
        .chain(story::payload::declarations(cfg))
        .chain(functions::declarations(cfg))
        .chain(setups::declarations(cfg))
        .chain(additions::declarations(cfg))
        .chain(who_knows::declarations(cfg))
        .chain(discoveries::declarations(cfg))
        .chain(roots::declarations(cfg))
        .chain(crate::team::closing::declarations(cfg))
        .chain(point_of_view::declarations(cfg))
        .chain(crate::documents::views::declarations(cfg))
        .chain(outline::declarations(cfg))
        .chain(presence::declarations(cfg))
        .chain(crate::team::proposals::declarations(cfg))
        .chain(crate::team::memory::declarations(cfg))
        .chain(crate::cloud::api::declarations(cfg))
        .collect()
}

/// The TypeScript declarations of every payload type, as the file the UI imports.
#[must_use]
pub fn bindings() -> String {
    let cfg = Config::new();
    let body: Vec<String> = declarations(&cfg)
        .into_iter()
        .chain(migration_declarations(&cfg))
        .chain(library_declarations(&cfg))
        .chain(map_declarations(&cfg))
        .chain(timeline_declarations(&cfg))
        .chain(story_declarations(&cfg))
        .chain(model_declarations(&cfg))
        .chain(sync_declarations(&cfg))
        .chain([
            Appearance::decl(&cfg),
            Font::decl(&cfg),
            Width::decl(&cfg),
            TextSettings::decl(&cfg),
            LayoutSettings::decl(&cfg),
            SkillMode::decl(&cfg),
            SkillKind::decl(&cfg),
            SkillSource::decl(&cfg),
            SkillInfo::decl(&cfg),
            DictationSettings::decl(&cfg),
            SpellingSettings::decl(&cfg),
            SpellingEdit::decl(&cfg),
            SpellingParagraph::decl(&cfg),
            SpellingRange::decl(&cfg),
            SpellingResult::decl(&cfg),
            SpellingCheck::decl(&cfg),
            ListenSettings::decl(&cfg),
            SpeechVoice::decl(&cfg),
            ScreenTrouble::decl(&cfg),
            SpeechControl::decl(&cfg),
            SpeechPhase::decl(&cfg),
            SpeechEvent::decl(&cfg),
            DictationModel::decl(&cfg),
            DictationFailure::decl(&cfg),
            DictationEvent::decl(&cfg),
        ])
        .chain(chat_declarations(&cfg))
        .chain([
            DraftNote::decl(&cfg),
            DraftCursor::decl(&cfg),
            DraftVersion::decl(&cfg),
            DraftState::decl(&cfg),
            DraftAction::decl(&cfg),
            DraftUpdate::decl(&cfg),
        ])
        .map(|decl| format!("export {}\n", as_interface(&short_arrays(&decl))))
        .collect();
    without_trailing_spaces(&format!("{HEADER}\n{}", body.join("\n")))
}

/// The text with no space or tab at the end of a line, so that `git diff --check` finds nothing in it.
fn without_trailing_spaces(text: &str) -> String {
    text.split_inclusive('\n')
        .map(|line| match line.strip_suffix('\n') {
            Some(content) => format!("{}\n", content.trim_end_matches([' ', '\t'])),
            None => line.trim_end_matches([' ', '\t']).to_owned(),
        })
        .collect()
}
