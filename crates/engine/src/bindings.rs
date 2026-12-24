use crate::{
    DraftAction, DraftCursor, DraftNote, DraftState, DraftUpdate, DraftVersion, SameModelReason,
};
use ts_rs::{Config, TS};

use crate::comments::{
    Comment, CommentAction, CommentAuthor, CommentCard, CommentEditState, CommentLabel,
    CommentMessage, CommentPlacement, CommentRange, CommentReason, CommentReceipt, CommentStatus,
};
use crate::migration::{
    BibleKind, ConflictChoice, ConflictKind, ConflictTexts, DraftFrom, Duplicate, FileDecision,
    GroupDecision, GroupKind, HandFile, HandReason, Inventory, ItemField, ItemFieldKind, KitBy,
    KitOption, Migration, MigrationConflict, MigrationGroup, MigrationItem, MigrationOffer,
    MigrationProblem, MigrationReport, MigrationStage, NameSource, PlaceLevel, PlanHow, PlanKind,
    PlanRow, PlannedWork, SpaceName, SpacePlan, UnreadableFile, WorkHow,
};
use crate::payload::{
    AddOption, AddParent, AddedBranch, ApiError, ArchivedBranch, Block, BlockEdit, BranchMove,
    BranchNode, BranchStatus, BranchView, ClaudeStatus, CloseDecision, CloseKind, CloseProposal,
    CloseStatus, CodexStatus, CommentCreated, ConsistencyProvider, CopyReceipt, CycleClose,
    DeletedFile, DeletedKind, DiscussionRequest, DocumentKind, ErrorCode, Follow, GapFrequency,
    GapSince, Gender, MovedBranch, NamedOutcome, NodeStatus, NormKind, NormPiece, NormReport,
    NormSlip, NumberingMode, NumeralStyle, OutsideChange, PlannedReceipt, Preparation,
    PreparationRoot, PublishInfo, PublishOutcome, PublishReceipt, Resume, ReviewLens,
    ReviewProgress, ReviewSelection, ReviewStage, RichAlign, RichBlock, RichItem, RichList,
    RootCatalogue, RootCell, RootContext, RootEdits, RootField, RootFieldEdit, RootGroup,
    RootRecordEdit, RootReference, RootRelation, RootSummary, RootType, RootValue, RootView, Run,
    SaveReceipt, SpaceStatus, TreeEdit, TypeInfo, TypeOrigin, VersionInfo, VersionList,
    VersionText, VoiceChange, VoiceGap, VoiceKindView, VoiceLog, VoicePassage, VoicePending,
    VoiceSkillReceipt, VoiceToward, VoiceView, WhereWeAre, WorkDocument, WorkSummary, WorkType,
    WorkTypes, WorkView,
};
use crate::settings::{
    DictationSettings, Font, LayoutSettings, Model, ModelSettings, Task, TaskModel, TextSettings,
    Width,
};
use crate::skills::{SkillInfo, SkillKind, SkillMode, SkillSource};
use crate::space::{Appearance, PlannedDelivery, VersionsState};

use crate::payload::VoiceEvidence;
use crate::{
    MapStyle,
    index::{map_declarations, timeline_declarations},
};

use crate::language::{
    SpellingCheck, SpellingEdit, SpellingParagraph, SpellingRange, SpellingResult, SpellingSettings,
};
use crate::{
    CraftRow, HealthFinding, IndexedCraft, MentionDraft, MentionMark, MentionParagraph, MentionRow,
    MetricType, MetricsDraft, Presence, PreviewRoot, RelationScenes, RepeatedWord, RootMentions,
    RootMetrics, RootPair, TogetherMember, TogetherPart, TogetherReason, TogetherScene,
    TogetherWhy, WorkMetrics,
};

use crate::dictation::{DictationEvent, DictationFailure, DictationModel};
use crate::listen::{ListenSettings, SpeechControl, SpeechEvent, SpeechPhase, SpeechVoice};

const HEADER: &str = "// Generated from the Rust payload types by `cargo run -p vivarium-app --example export_bindings`.\n\
// Do not edit by hand: change the Rust type and generate this file again.\n";

/// The hub's: the paired devices and the pairing window Ajustes › Conexiones shows.
fn hub_declarations(cfg: &Config) -> [String; 4] {
    [
        crate::PairingConfirm::decl(cfg),
        crate::PairedDevice::decl(cfg),
        crate::PairingOffer::decl(cfg),
        crate::HubView::decl(cfg),
    ]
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
        crate::Followed::decl(cfg),
        SpaceStatus::decl(cfg),
        BranchNode::decl(cfg),
        DocumentKind::decl(cfg),
        WorkDocument::decl(cfg),
        WorkView::decl(cfg),
        Run::decl(cfg),
        Block::decl(cfg),
        crate::payload::MediaBlockKind::decl(cfg),
        crate::engine::PartCoverView::decl(cfg),
        crate::engine::PartCoverReceipt::decl(cfg),
        crate::engine::MapPin::decl(cfg),
        crate::ArchivedNote::decl(cfg),
        crate::ArchivedRoots::decl(cfg),
        crate::ArchivedRefusal::decl(cfg),
        crate::ArchivedReceipt::decl(cfg),
        crate::ArchivedRefused::decl(cfg),
    ]
    .into_iter()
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
    .chain(crate::engine::where_we_are_declarations(cfg))
    .chain(hub_declarations(cfg))
    .collect()
}

/// The language and craft types: ignored words, suggestions' companions and the unknown-name card.
fn language_declarations(cfg: &Config) -> [String; 27] {
    [
        crate::UnknownNameCard::decl(cfg),
        crate::PlotDecision::decl(cfg),
        crate::Notebook::decl(cfg),
        crate::NotebookSection::decl(cfg),
        crate::NotebookEntry::decl(cfg),
        crate::notebook::EntryMedia::decl(cfg),
        crate::NotebookEdit::decl(cfg),
        crate::LedgerRow::decl(cfg),
        crate::KnowledgeView::decl(cfg),
        crate::LedgerKnows::decl(cfg),
        crate::OutlineStructure::decl(cfg),
        crate::OutlineSection::decl(cfg),
        crate::OutlineRow::decl(cfg),
        crate::OutlineReference::decl(cfg),
        crate::OutlinePerson::decl(cfg),
        crate::PlaceKind::decl(cfg),
        crate::LinkProblemKind::decl(cfg),
        crate::BrokenLink::decl(cfg),
        crate::LinkFile::decl(cfg),
        crate::LinkRepairText::decl(cfg),
        crate::RetiredHit::decl(cfg),
        crate::RetiredPlace::decl(cfg),
        crate::DecisionReport::decl(cfg),
        crate::RetiredFinding::decl(cfg),
        crate::FlatStretch::decl(cfg),
        crate::IgnoredWords::decl(cfg),
        crate::IgnoreEdit::decl(cfg),
    ]
}

/// The style and preference types: the caps, what a part says against them and the author's rules.
fn style_declarations(cfg: &Config) -> [String; 12] {
    use crate::{
        DialectCard, ExampleCard, PreferenceCard, PreferenceEdit, PreferencesView, ResourceCard,
        ResourceHolder, ResourcePart, StyleCapsView, StyleCard, StyleReport, StyleWork,
    };
    [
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

fn branch_declarations(cfg: &Config) -> [String; 30] {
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
        AddParent::decl(cfg),
        AddOption::decl(cfg),
        AddedBranch::decl(cfg),
        BranchMove::decl(cfg),
        MovedBranch::decl(cfg),
        Preparation::decl(cfg),
        PreparationRoot::decl(cfg),
        OutsideChange::decl(cfg),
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
    use crate::engine::{PracticeGuide, SpaceDocument, SpaceDocumentView};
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

fn close_declarations(cfg: &Config) -> [String; 5] {
    [
        CloseStatus::decl(cfg),
        CloseKind::decl(cfg),
        CloseDecision::decl(cfg),
        CloseProposal::decl(cfg),
        CycleClose::decl(cfg),
    ]
}

fn voice_declarations(cfg: &Config) -> [String; 12] {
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
    ]
}

fn metrics_declarations(cfg: &Config) -> [String; 12] {
    [
        HealthFinding::decl(cfg),
        crate::ConnectionProblem::decl(cfg),
        Presence::decl(cfg),
        RepeatedWord::decl(cfg),
        IndexedCraft::decl(cfg),
        CraftRow::decl(cfg),
        RootMetrics::decl(cfg),
        RootPair::decl(cfg),
        MetricType::decl(cfg),
        crate::GroupSpan::decl(cfg),
        WorkMetrics::decl(cfg),
        MetricsDraft::decl(cfg),
    ]
}

fn space_declarations(cfg: &Config) -> [String; 18] {
    use crate::{
        CreatedTree, FolderEntry, FolderEntryKind, FolderPreview, KitChoice, NewTreeOptions,
        RevealTarget, RootDecision, RootIdea, RootIdeaCard, SpaceChoice, SystemPane, TreeDetails,
        TreeDraft, TreeReply, TreeTurn, WorkForm, Zeed,
    };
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
        crate::RootMedia::decl(cfg),
        crate::RootMediaItem::decl(cfg),
        crate::RootMediaKind::decl(cfg),
        crate::RootMediaEdit::decl(cfg),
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

fn review_declarations(cfg: &Config) -> [String; 14] {
    [
        ClaudeStatus::decl(cfg),
        CodexStatus::decl(cfg),
        ConsistencyProvider::decl(cfg),
        SameModelReason::decl(cfg),
        ReviewLens::decl(cfg),
        ReviewStage::decl(cfg),
        ReviewSelection::decl(cfg),
        ReviewProgress::decl(cfg),
        DiscussionRequest::decl(cfg),
        crate::SecondReadingTrigger::decl(cfg),
        crate::SecondReadingSkip::decl(cfg),
        crate::SecondReadingOutcome::decl(cfg),
        crate::SecondReadingRecord::decl(cfg),
        crate::SecondReadingState::decl(cfg),
    ]
}

fn chat_declarations(cfg: &Config) -> [String; 16] {
    use crate::ai::chat::*;
    [
        ChatBranch::decl(cfg),
        ChatStage::decl(cfg),
        ChatDecision::decl(cfg),
        ChatPending::decl(cfg),
        ChatProposalKind::decl(cfg),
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
    ]
}

/// The library's own types: versions, planned deliveries
fn library_declarations(cfg: &Config) -> Vec<String> {
    vec![
        crate::ZeedField::decl(cfg),
        PlannedDelivery::decl(cfg),
        VersionsState::decl(cfg),
        crate::PublicationChange::decl(cfg),
        crate::StateReceipt::decl(cfg),
        crate::UnlockReceipt::decl(cfg),
        crate::CalendarEntry::decl(cfg),
        crate::Calendar::decl(cfg),
        crate::OutputsReceipt::decl(cfg),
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

/// The declarations of the types of the story: its scenes, canon, character functions and setups, and the roots.
fn story_declarations(cfg: &Config) -> Vec<String> {
    crate::scenes::declarations(cfg)
        .into_iter()
        .chain(crate::canon::declarations(cfg))
        .chain(crate::story_scenes::declarations(cfg))
        .chain(crate::functions::declarations(cfg))
        .chain(crate::setups::declarations(cfg))
        .chain(crate::roots::declarations(cfg))
        .chain(crate::point_of_view::declarations(cfg))
        .chain(crate::document_views::declarations(cfg))
        .chain(crate::outline_view::declarations(cfg))
        .chain(crate::presence::declarations(cfg))
        .chain(crate::paragraph_proposals::declarations(cfg))
        .chain(crate::agent::declarations(cfg))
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
        .chain([
            Appearance::decl(&cfg),
            Task::decl(&cfg),
            Model::decl(&cfg),
            TaskModel::decl(&cfg),
            ModelSettings::decl(&cfg),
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
