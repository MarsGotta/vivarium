use ts_rs::{Config, TS};

use crate::comments::{
    Comment, CommentAction, CommentAuthor, CommentCard, CommentEditState, CommentLabel,
    CommentMessage, CommentPlacement, CommentRange, CommentReason, CommentReceipt, CommentStatus,
};
use crate::payload::{
    AddOption, AddParent, AddedBranch, ApiError, Block, BlockEdit, BranchNode, BranchStatus,
    BranchView, ClaudeStatus, CloseDecision, CloseProposal, CloseStatus, CommentCreated,
    CopyReceipt, CycleClose, DiscussionRequest, ErrorCode, Follow, Gender, LevelInfo, NodeStatus,
    NormKind, NormPiece, NormReport, NormSlip, OutsideChange, PlannedReceipt, PublishInfo,
    PublishOutcome, PublishReceipt, Resume, ReviewLens, ReviewProgress, ReviewSelection,
    ReviewStage, RootCatalogue, RootCell, RootEdits, RootField, RootFieldEdit, RootGroup,
    RootRecordEdit, RootReference, RootSummary, RootType, RootValue, RootView, Run, SaveReceipt,
    SpaceStatus, VersionInfo, VersionList, VersionText, WhereWeAre, WorkSummary, WorkView,
};
use crate::space::Appearance;

use crate::{MapStyle, index::map_declarations};

use crate::language::{
    SpellingCheck, SpellingEdit, SpellingParagraph, SpellingRange, SpellingResult, SpellingSettings,
};
use crate::{
    CraftRow, HealthFinding, IndexedCraft, MentionDraft, MentionMark, MentionParagraph, MentionRow,
    MetricType, MetricsDraft, Presence, PreviewRoot, RepeatedWord, RootMentions, RootMetrics,
    WorkMetrics,
};

use crate::listen::{ListenSettings, SpeechControl, SpeechEvent, SpeechPhase, SpeechVoice};

const HEADER: &str = "// Generated from the Rust payload types by `cargo run -p vivarium-app --example export_bindings`.\n\
// Do not edit by hand: change the Rust type and generate this file again.\n";

fn declarations(cfg: &Config) -> Vec<String> {
    [
        ErrorCode::decl(cfg),
        ApiError::decl(cfg),
        Gender::decl(cfg),
        LevelInfo::decl(cfg),
        NodeStatus::decl(cfg),
        BranchStatus::decl(cfg),
        WorkSummary::decl(cfg),
        SpaceStatus::decl(cfg),
        BranchNode::decl(cfg),
        WorkView::decl(cfg),
        Run::decl(cfg),
        Block::decl(cfg),
    ]
    .into_iter()
    .chain(comment_declarations(cfg))
    .chain([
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
        CloseStatus::decl(cfg),
        CloseDecision::decl(cfg),
        CloseProposal::decl(cfg),
        CycleClose::decl(cfg),
    ])
    .chain(root_declarations(cfg))
    .chain(mention_declarations(cfg))
    .chain(review_declarations(cfg))
    .chain(metrics_declarations(cfg))
    .collect()
}

fn metrics_declarations(cfg: &Config) -> [String; 9] {
    [
        HealthFinding::decl(cfg),
        Presence::decl(cfg),
        RepeatedWord::decl(cfg),
        IndexedCraft::decl(cfg),
        CraftRow::decl(cfg),
        RootMetrics::decl(cfg),
        MetricType::decl(cfg),
        WorkMetrics::decl(cfg),
        MetricsDraft::decl(cfg),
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
    ]
}

fn mention_declarations(cfg: &Config) -> [String; 6] {
    [
        MentionDraft::decl(cfg),
        MentionMark::decl(cfg),
        MentionParagraph::decl(cfg),
        MentionRow::decl(cfg),
        PreviewRoot::decl(cfg),
        RootMentions::decl(cfg),
    ]
}

fn review_declarations(cfg: &Config) -> [String; 6] {
    [
        ClaudeStatus::decl(cfg),
        ReviewLens::decl(cfg),
        ReviewStage::decl(cfg),
        ReviewSelection::decl(cfg),
        ReviewProgress::decl(cfg),
        DiscussionRequest::decl(cfg),
    ]
}

fn chat_declarations(cfg: &Config) -> [String; 10] {
    use crate::ai::chat::*;
    [
        ChatBranch::decl(cfg),
        ChatStage::decl(cfg),
        ChatDecision::decl(cfg),
        ChatPending::decl(cfg),
        ChatProposal::decl(cfg),
        ChatTurn::decl(cfg),
        Conversation::decl(cfg),
        ChatRequest::decl(cfg),
        ChatAction::decl(cfg),
        ChatUpdate::decl(cfg),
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

/// The TypeScript declarations of every payload type, as the file the UI imports.
#[must_use]
pub fn bindings() -> String {
    let cfg = Config::new();
    let body: Vec<String> = declarations(&cfg)
        .into_iter()
        .chain(map_declarations(&cfg))
        .chain([
            Appearance::decl(&cfg),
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
        ])
        .chain(chat_declarations(&cfg))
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
