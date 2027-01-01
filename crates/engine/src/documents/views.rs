//! The views of the work's documents (P19): what a document's Vista shows, read from its text by the core's
//! recognizer. The document stays the author's text; the view only draws it, and what it does not recognise is
//! a note, drawn as the author wrote it.

mod guide;
mod history;
mod tone;

pub use guide::{
    GuideChecklistView, GuideExampleView, GuideItemView, GuideMarkView, GuideQuoteView,
    GuideSettledView, GuideToDo, GuideView, GuideViewAction,
};
pub(crate) use guide::{guide, guide_parts};
pub(crate) use history::decided_since;
pub use tone::{ToneDialView, ToneHeadView, ToneListView, ToneRuleView, ToneView};
pub(crate) use tone::{ToneFacts, tone};

use std::path::Path;
use std::sync::Arc;

use serde::{Deserialize, Serialize};
use ts_rs::TS;
use vivarium_core::{
    Day, DecisionState, Document, Mark, MentionNames, Saying, Shape, ViewBlock, ViewWords,
    ZeedParts, decide_paragraph, discard_paragraph, is_iso_date, set_dial,
};

use crate::base::error::EngineError;
use crate::documents::outline::OutlineView;
use crate::kit;
use crate::roots::RootNames;
use crate::roots::payload::RootCatalogue;
use crate::store::Directory;
use crate::store::layout::DocumentKind;
use crate::text::payload::{Block, Run};
use crate::text::{blocks, rich};
use crate::tree;
use crate::writing::point_of_view::Narrators;

/// A day as the text writes it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ViewDay {
    /// The year, when the text says it.
    pub year: Option<u16>,
    /// The month, 1 to 12.
    pub month: u8,
    /// The day of the month.
    pub day: u8,
}

/// What a paragraph's status marker says.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum ViewMark {
    /// «(decidido)», with who and when when it says so.
    Decided {
        /// Who decided.
        by: Option<String>,
        /// When.
        on: Option<ViewDay>,
    },
    /// «(propuesta)».
    Proposed,
}

/// A paragraph a view draws as a card: it opens with a name in bold, or it carries a marker.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ViewCard {
    /// The block the card is, as the editor names it: a press writes in it where it is.
    pub block_id: String,
    /// Its name: the bold lead, or the heading it stands under.
    pub title: String,
    /// What follows the name, without the marker.
    pub body: Vec<Run>,
    /// Its marker.
    pub mark: Option<ViewMark>,
    /// The days it names.
    pub dates: Vec<ViewDay>,
    /// The parts it names, as written («8 (II)»).
    pub parts: Vec<String>,
    /// The roots it names.
    pub mentions: Vec<String>,
}

/// What every view starts from: its cards, then the notes.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct GenericView {
    /// The paragraphs drawn as cards, in order.
    pub cards: Vec<ViewCard>,
    /// What the view does not recognise, as the author wrote it, in order.
    pub notes: Vec<Block>,
}

/// A stretch of a sentence, and the root it names when it is a name.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ViewSegment {
    /// The words.
    pub text: String,
    /// The root they name.
    pub root: Option<String>,
}

/// A sentence that opens with a word of the kit («Quiere», «Teme»).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ViewSaying {
    /// The words it opens with, as written.
    pub label: String,
    /// What follows them.
    pub text: String,
}

/// The question the work asks, and where it is answered.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ZeedQuestionView {
    /// The paragraph that asks it.
    pub block_id: String,
    /// The question.
    pub text: String,
    /// Where it is answered.
    pub answered: Option<String>,
}

/// One of the people the work follows.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ZeedPersonView {
    /// The paragraph about them.
    pub block_id: String,
    /// The root they are.
    pub root: Option<String>,
    /// Their name.
    pub name: String,
    /// What they are in the story.
    pub role: Option<String>,
    /// What they want.
    pub wants: Option<ViewSaying>,
    /// What they fear.
    pub fears: Option<ViewSaying>,
    /// The thread tone (1 to 4) of their point of view, when they tell some of the work.
    pub thread: Option<u8>,
}

/// Where a decision stands.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum ZeedDecisionState {
    /// Decided, on a day when the text says it.
    Decided {
        /// The day.
        on: Option<ViewDay>,
    },
    /// Proposed: the author decides or discards it.
    Proposed,
    /// Kept for the end: the AI does not bring it forward.
    KeptForEnd,
}

/// A decision of the work, as a card.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ZeedDecisionView {
    /// The paragraph it comes from.
    pub block_id: String,
    /// Its name; empty for what is kept for the end.
    pub title: String,
    /// What it says.
    pub body: Vec<Run>,
    /// Where it stands.
    pub state: ZeedDecisionState,
    /// For a decision decided with no day in its marker: when the file's versions first have it decided, in seconds
    /// since 1970 (the view says «14 nov, del historial»).
    pub decided_in_history: Option<u32>,
}

/// Where the Semilla leads: the other documents and how many people the work has.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ViewLinks {
    /// The Escaleta's document id, when the work has one.
    pub outline: Option<String>,
    /// The Tono's document id, when the work has one.
    pub tone: Option<String>,
    /// How many roots the work has of the kit's people types.
    pub people: u32,
    /// The plural of the kit's first people type («Personajes»), when it has one.
    pub people_label: Option<String>,
    /// That type's icon.
    pub people_icon: Option<String>,
    /// The first of those roots, which the people chip opens.
    pub people_root: Option<String>,
    /// Whether the work's kit watches its decisions: when one changes, Vivarium looks in the work for what it replaced.
    pub watches_decisions: bool,
}

/// The sign between the two people: how they stood in an earlier season.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ZeedSwapView {
    /// The paragraph that says it.
    pub block_id: String,
    /// Its first sentence.
    pub text: String,
}

/// The Semilla as its view draws it (DocSemilla).
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ZeedView {
    /// The line above the title («Temporada 2»).
    pub label: Option<String>,
    /// The work's title.
    pub title: Option<String>,
    /// The work in one sentence, with the roots it names.
    pub premise: Vec<ViewSegment>,
    /// The paragraph the title and the premise come from.
    pub premise_block: Option<String>,
    /// The question the work asks.
    pub question: Option<ZeedQuestionView>,
    /// The heading the people stand under, when the text gives one.
    pub people_heading: Option<String>,
    /// The people the work follows.
    pub people: Vec<ZeedPersonView>,
    /// The sign between the two people, when the text says how they stood before.
    pub swap: Option<ZeedSwapView>,
    /// The decisions, in the order of the text.
    pub decisions: Vec<ZeedDecisionView>,
    /// The marker «Añadir» starts a new decision with: «(decidido el <hoy>)».
    pub new_decision: String,
    /// The block a new decision goes after: the last decision's, or the text's last.
    pub decisions_end: Option<String>,
    /// The block a new question or person goes after: the title's, or the first.
    pub opening: Option<String>,
    /// Where the Semilla leads.
    pub links: ViewLinks,
    /// What the view does not recognise, as the author wrote it.
    pub notes: Vec<Block>,
}

/// What a document's Vista shows, by the kind of document.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum DocumentView {
    /// The Semilla.
    Zeed {
        /// What it shows.
        zeed: Box<ZeedView>,
    },
    /// The Tono.
    Tone {
        /// What it shows.
        tone: Box<ToneView>,
    },
    /// The Escaleta.
    Outline {
        /// What it leaves as notes; with no outline in its kit, its recognised blocks as cards.
        view: GenericView,
        /// Its Recorrido and its Tablero, when the work's kit has an outline (P19).
        outline: Option<Box<OutlineView>>,
    },
    /// Dónde estamos.
    WhereWeAre {
        /// What it shows, for now its recognised blocks.
        view: GenericView,
    },
    /// The practice guide of the author space.
    Guide {
        /// What it shows.
        guide: Box<GuideView>,
    },
}

/// A document's view with the revision it was read from.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct DocumentViewData {
    /// A token for the bytes the view was read from: the editor's when the document is the open one.
    pub revision: String,
    /// When the file's last saved version was made, in seconds since 1970, or when the file last changed.
    pub updated_at: u32,
    /// What the view shows.
    pub view: DocumentView,
}

/// What the author does to one paragraph from a view.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, TS)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum DocumentViewAction {
    /// «Decidir»: the paragraph's proposal becomes a decision made today.
    Decide {
        /// The paragraph, as the editor names it.
        block_id: String,
    },
    /// «Descartar»: the paragraph leaves the file.
    Discard {
        /// The paragraph, as the editor names it.
        block_id: String,
    },
    /// A dial of the Tono moved: only the number of its paragraph's marker changes, or the marker goes in after the
    /// name when the paragraph has none.
    Dial {
        /// The dial's paragraph, as the editor names it.
        block_id: String,
        /// Where the dial stands now, from 0 to the top of its scale.
        value: u8,
    },
}

impl DocumentViewAction {
    pub(crate) fn block_id(&self) -> &str {
        match self {
            Self::Decide { block_id }
            | Self::Discard { block_id }
            | Self::Dial { block_id, .. } => block_id,
        }
    }
}

/// What a view's change to a paragraph returns.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct DocumentViewReceipt {
    /// A token for the bytes now on disk.
    pub revision: String,
}

pub(crate) fn declarations(config: &ts_rs::Config) -> Vec<String> {
    shared_declarations(config)
        .into_iter()
        .chain(tone::declarations(config))
        .chain(guide::declarations(config))
        .collect()
}

fn shared_declarations(config: &ts_rs::Config) -> [String; 17] {
    [
        ViewDay::decl(config),
        ViewMark::decl(config),
        ViewCard::decl(config),
        GenericView::decl(config),
        ViewSegment::decl(config),
        ViewSaying::decl(config),
        ZeedQuestionView::decl(config),
        ZeedPersonView::decl(config),
        ZeedDecisionState::decl(config),
        ZeedDecisionView::decl(config),
        ViewLinks::decl(config),
        ZeedSwapView::decl(config),
        ZeedView::decl(config),
        DocumentView::decl(config),
        DocumentViewData::decl(config),
        DocumentViewAction::decl(config),
        DocumentViewReceipt::decl(config),
    ]
}

/// What a view needs beyond the document: the kit's words, the roots' names and the threads of the work.
pub(crate) struct ViewContext<'a> {
    pub(crate) words: &'a ViewWords,
    pub(crate) names: &'a MentionNames,
    /// The roots that tell some of the work, in the order they first do: their thread tones, 1 to 4.
    pub(crate) threads: &'a [String],
    pub(crate) links: ViewLinks,
    /// Today, for the marker a new decision starts with.
    pub(crate) today: Option<Day>,
}

fn day(day: Day) -> ViewDay {
    ViewDay {
        year: day.year,
        month: day.month,
        day: day.day,
    }
}

fn runs(runs: &[vivarium_core::Run]) -> Vec<Run> {
    runs.iter().cloned().map(rich::run).collect()
}

fn mark(mark: &Mark) -> ViewMark {
    match mark {
        Mark::Decided { by, on } => ViewMark::Decided {
            by: by.clone(),
            on: on.map(day),
        },
        Mark::Proposed => ViewMark::Proposed,
    }
}

/// The notes of a view: the blocks at `indices`, as the editor shows them.
fn notes(document: &Document, indices: &[usize]) -> Vec<Block> {
    let shown = blocks::blocks_of(document);
    indices
        .iter()
        .filter_map(|&index| shown.get(index).cloned())
        .collect()
}

fn heading_text(blocks: &[ViewBlock], block: &ViewBlock) -> Option<String> {
    block
        .section
        .and_then(|at| blocks.get(at))
        .map(|heading| heading.text.clone())
}

/// A view that draws its own cards: only the blocks at `notes` are left, as notes.
pub(crate) fn generic_with_notes(document: &Document, notes_at: &[usize]) -> GenericView {
    GenericView {
        cards: Vec::new(),
        notes: notes(document, notes_at),
    }
}

/// The view every document starts from: a paragraph with a name in bold or a marker is a card; the rest are notes.
pub(crate) fn generic(document: &Document, context: &ViewContext<'_>) -> GenericView {
    let blocks = vivarium_core::view_blocks(document, context.words, context.names);
    let is_card = |block: &ViewBlock| {
        block.shape == Shape::Paragraph && (block.lead.is_some() || block.mark.is_some())
    };
    let cards: Vec<ViewCard> = blocks
        .iter()
        .filter(|block| is_card(block))
        .map(|block| ViewCard {
            block_id: block.id.clone(),
            title: block
                .lead
                .clone()
                .or_else(|| heading_text(&blocks, block))
                .unwrap_or_default(),
            body: runs(&block.body),
            mark: block.mark.as_ref().map(mark),
            dates: block.dates.iter().copied().map(day).collect(),
            parts: block.parts.clone(),
            mentions: block.mentions.clone(),
        })
        .collect();
    let used: std::collections::BTreeSet<usize> = blocks
        .iter()
        .filter(|block| is_card(block))
        .map(|block| block.index)
        .collect();
    GenericView {
        cards,
        notes: notes(document, &vivarium_core::notes_of(&blocks, &used)),
    }
}

/// The Semilla's view.
pub(crate) fn zeed(document: &Document, context: ViewContext<'_>) -> ZeedView {
    let blocks = vivarium_core::view_blocks(document, context.words, context.names);
    let parts = vivarium_core::zeed_parts(&blocks, context.words);
    let id = |index: usize| blocks.get(index).map(|block| block.id.clone());
    let premise = parts
        .premise
        .as_deref()
        .map(|premise| segments(premise, context.names))
        .unwrap_or_default();
    let decisions_end = parts
        .decisions
        .last()
        .map(|decision| decision.index)
        .or_else(|| blocks.len().checked_sub(1))
        .and_then(id);
    let opening = parts
        .premise_block
        .or_else(|| (!blocks.is_empty()).then_some(0))
        .and_then(id);
    ZeedView {
        label: parts.label.clone(),
        title: parts.title.clone(),
        premise,
        premise_block: parts.premise_block.and_then(id),
        question: question(&parts, &id),
        people_heading: parts.people_heading.clone(),
        people: people(&parts, &id, context.threads),
        swap: parts.swap.as_ref().and_then(|swap| {
            Some(ZeedSwapView {
                block_id: id(swap.index)?,
                text: swap.text.clone(),
            })
        }),
        decisions: decisions(&parts, &id),
        new_decision: context
            .today
            .map(|today| vivarium_core::decided_marker(context.words, today))
            .unwrap_or_default(),
        decisions_end,
        opening,
        notes: notes(document, &parts.notes),
        links: context.links,
    }
}

fn question(parts: &ZeedParts, id: &impl Fn(usize) -> Option<String>) -> Option<ZeedQuestionView> {
    let question = parts.question.as_ref()?;
    Some(ZeedQuestionView {
        block_id: id(question.index)?,
        text: question.text.clone(),
        answered: question.answered.clone(),
    })
}

fn saying(said: &Saying) -> ViewSaying {
    ViewSaying {
        label: said.label.clone(),
        text: said.text.clone(),
    }
}

fn people(
    parts: &ZeedParts,
    id: &impl Fn(usize) -> Option<String>,
    threads: &[String],
) -> Vec<ZeedPersonView> {
    parts
        .people
        .iter()
        .filter_map(|person| {
            let thread = person.root.as_ref().and_then(|root| {
                let at = threads.iter().position(|told| told == root)?;
                u8::try_from(at % 4 + 1).ok()
            });
            Some(ZeedPersonView {
                block_id: id(person.index)?,
                root: person.root.clone(),
                name: person.name.clone(),
                role: person.role.clone(),
                wants: person.wants.as_ref().map(saying),
                fears: person.fears.as_ref().map(saying),
                thread,
            })
        })
        .collect()
}

fn decisions(parts: &ZeedParts, id: &impl Fn(usize) -> Option<String>) -> Vec<ZeedDecisionView> {
    parts
        .decisions
        .iter()
        .filter_map(|decision| {
            Some(ZeedDecisionView {
                block_id: id(decision.index)?,
                title: decision.title.clone(),
                body: runs(&decision.body),
                state: match decision.state {
                    DecisionState::Decided { on } => ZeedDecisionState::Decided { on: on.map(day) },
                    DecisionState::Proposed => ZeedDecisionState::Proposed,
                    DecisionState::KeptForEnd => ZeedDecisionState::KeptForEnd,
                },
                decided_in_history: None,
            })
        })
        .collect()
}

/// A sentence cut where it names a root, so the view can draw each name as a mention.
fn segments(text: &str, names: &MentionNames) -> Vec<ViewSegment> {
    let mut found = Vec::new();
    let mut at = 0;
    for hit in names.appearances(text) {
        if hit.range.start < at {
            continue;
        }
        if hit.range.start > at {
            found.push(ViewSegment {
                text: text[at..hit.range.start].to_owned(),
                root: None,
            });
        }
        found.push(ViewSegment {
            text: text[hit.range.clone()].to_owned(),
            root: Some(hit.root.to_owned()),
        });
        at = hit.range.end;
    }
    if at < text.len() {
        found.push(ViewSegment {
            text: text[at..].to_owned(),
            root: None,
        });
    }
    found
}

/// The names and counted aliases of the work's roots.
pub(crate) fn names_of(catalogue: &RootCatalogue) -> MentionNames {
    let names = RootNames::from_roots(catalogue.roots.clone());
    MentionNames::new(
        names
            .entries()
            .iter()
            .map(|(id, name)| (id.as_str(), name.as_str())),
    )
}

/// A document as a view reads it: its blocks with the ids the editor holds, the revision and the file.
pub(crate) struct Source {
    pub(crate) document: Arc<Document>,
    pub(crate) revision: String,
    pub(crate) path: std::path::PathBuf,
}

/// The document's text after the change a view asks of one of its paragraphs, found by the id the editor gave it.
pub(crate) fn changed_text(
    document: &Document,
    action: &DocumentViewAction,
    words: &vivarium_core::ViewWords,
    today: &str,
) -> Result<String, EngineError> {
    // A paragraph the editor no longer names was changed since the view read it: the author sees it again first.
    let index = document
        .blocks()
        .iter()
        .position(|block| block.id == action.block_id())
        .ok_or(EngineError::ExternalEditConflict)?;
    let changed = match action {
        DocumentViewAction::Decide { .. } => {
            let today = day_of(today).ok_or_else(|| EngineError::Invalid("today".to_owned()))?;
            decide_paragraph(document, index, words, today)
        }
        DocumentViewAction::Discard { .. } => discard_paragraph(document, index),
        DocumentViewAction::Dial { value, .. } => set_dial(document, index, *value, words),
    };
    changed.map_err(|error| EngineError::Invalid(error.to_string()))
}

/// The roots that tell some of the work, in the order of the tree: their place gives them their thread tone.
pub(crate) fn threads(work: &Path, kit: &vivarium_core::Kit) -> Vec<String> {
    let Ok(directory) = Directory::open(work) else {
        return Vec::new();
    };
    let nodes = tree::scan_open(&directory, kit);
    let narrators = Narrators::read(&directory, &nodes);
    let mut told: Vec<String> = Vec::new();
    for index in 0..nodes.len() {
        if let Some(root) = narrators.own(index)
            && !told.iter().any(|known| known == root)
        {
            told.push(root.to_owned());
        }
    }
    told
}

/// Where the Semilla leads: the Escaleta and the Tono when the work has them, and how many people it has.
pub(crate) fn links(work: &Path, catalogue: &RootCatalogue, kit: &vivarium_core::Kit) -> ViewLinks {
    let documents = tree::documents(work);
    let find = |kind: DocumentKind| {
        documents
            .iter()
            .find(|document| document.kind == kind)
            .map(|document| document.id.clone())
    };
    let people: Vec<_> = catalogue
        .types
        .iter()
        .filter(|kind| kind.scene_role.as_deref() == Some("present"))
        .collect();
    let count = catalogue
        .roots
        .iter()
        .filter(|root| !root.malformed && !root.deprecated)
        .filter(|root| people.iter().any(|kind| kind.id == root.type_id))
        .count();
    ViewLinks {
        outline: find(DocumentKind::Outline),
        tone: find(DocumentKind::Tone),
        people: u32::try_from(count).unwrap_or(u32::MAX),
        people_label: people.first().map(|kind| kind.plural.clone()),
        people_icon: people.first().map(|kind| kind.icon.clone()),
        people_root: catalogue
            .roots
            .iter()
            .filter(|root| !root.malformed && !root.deprecated)
            .find(|root| people.iter().any(|kind| kind.id == root.type_id))
            .map(|root| root.id.clone()),
        watches_decisions: kit::decisions(kit).is_some(),
    }
}

/// The day a text writes as `YYYY-MM-DD`, when it is one of the calendar.
pub(crate) fn day_of(text: &str) -> Option<Day> {
    if !is_iso_date(text) {
        return None;
    }
    let mut parts = text.splitn(3, '-');
    let year = parts.next()?.parse().ok()?;
    let month = parts.next()?.parse().ok()?;
    let day = parts.next()?.parse().ok()?;
    Some(Day {
        year: Some(year),
        month,
        day,
    })
}
