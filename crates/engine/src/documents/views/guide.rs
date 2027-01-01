//! The practice guide as its view draws it (DocGuia): what the author practises now with its examples and how often the
//! log says it was worked on, a reader's words, the list to look at before publishing, and what is settled.

use serde::{Deserialize, Serialize};
use ts_rs::TS;
use vivarium_core::{Document, GuideExample, GuideItem, GuideParts};

use super::{ViewContext, ViewDay, day, notes};
use crate::text::payload::Block;

/// How many of the last parts the trace of a thing practised looks at.
const TRACE_PARTS: usize = 9;

/// One of the last parts the practice log has.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct GuideMarkView {
    /// What heads its entry: its day, or the first cell of its row.
    pub title: String,
    /// What the entry says.
    pub note: String,
    /// Whether it names what is practised.
    pub worked: bool,
}

/// One thing the author practises now.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct GuideItemView {
    /// Its paragraph.
    pub block_id: String,
    /// Its name.
    pub title: String,
    /// Its sentence.
    pub text: String,
    /// The day it is practised from.
    pub since: Option<ViewDay>,
    /// How it is not done.
    pub not: Option<GuideExampleView>,
    /// How it is done.
    pub so: Option<GuideExampleView>,
    /// Each of the last parts the practice log has, oldest first; none when the log names this in none of them.
    pub trace: Option<Vec<GuideMarkView>>,
}

/// One example of a thing practised.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct GuideExampleView {
    /// Its paragraph.
    pub block_id: String,
    /// What it says after the words that lead it.
    pub text: String,
}

/// What a reader said.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct GuideQuoteView {
    /// Its paragraph.
    pub block_id: String,
    /// The words, with their quotes.
    pub quote: String,
    /// Who said it, and about what.
    pub who: String,
    /// When.
    pub day: Option<ViewDay>,
}

/// One thing to look at before publishing.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct GuideToDo {
    /// What to look at.
    pub text: String,
    /// What the item says after it.
    pub note: Option<String>,
    /// Whether it is ticked; none when the list has no task boxes.
    pub checked: Option<bool>,
}

/// The list to look at before publishing.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct GuideChecklistView {
    /// The list.
    pub block_id: String,
    /// Its items.
    pub items: Vec<GuideToDo>,
}

/// Something practised that stayed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct GuideSettledView {
    /// Its paragraph.
    pub block_id: String,
    /// Its name.
    pub title: String,
    /// What the text says of it.
    pub text: String,
    /// The first day it was practised.
    pub from: Option<ViewDay>,
    /// The day it was settled.
    pub to: Option<ViewDay>,
}

/// The practice guide as its view draws it.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct GuideView {
    /// What the author practises now: the first is the main one.
    pub now: Vec<GuideItemView>,
    /// What a reader said, the last the text has.
    pub quote: Option<GuideQuoteView>,
    /// The block a new reader's words go after.
    pub quote_after: Option<String>,
    /// The list before publishing.
    pub checklist: Option<GuideChecklistView>,
    /// What is settled.
    pub settled: Vec<GuideSettledView>,
    /// What the view does not recognise, as the author wrote it.
    pub notes: Vec<Block>,
}

/// What the author does to one paragraph of the guide from its view.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, TS)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum GuideViewAction {
    /// «Dar por asentado»: the thing practised goes, with its days, to what is settled.
    Settle {
        /// Its paragraph.
        block_id: String,
    },
    /// Ticks or unticks one item of the list before publishing.
    Check {
        /// The list.
        block_id: String,
        /// The item, from 0.
        item: u32,
        /// Whether it is ticked.
        checked: bool,
    },
}

impl GuideViewAction {
    pub(crate) fn block_id(&self) -> &str {
        match self {
            Self::Settle { block_id } | Self::Check { block_id, .. } => block_id,
        }
    }
}

pub(super) fn declarations(config: &ts_rs::Config) -> [String; 9] {
    [
        GuideMarkView::decl(config),
        GuideItemView::decl(config),
        GuideExampleView::decl(config),
        GuideQuoteView::decl(config),
        GuideToDo::decl(config),
        GuideChecklistView::decl(config),
        GuideSettledView::decl(config),
        GuideView::decl(config),
        GuideViewAction::decl(config),
    ]
}

/// The guide's parts, read from its text.
pub(crate) fn guide_parts(document: &Document, context: &ViewContext<'_>) -> GuideParts {
    let blocks = vivarium_core::view_blocks(document, context.words, context.names);
    vivarium_core::guide_parts(document, &blocks, context.words)
}

/// The guide's view. `log` is the practice log's entries, newest first.
pub(crate) fn guide(document: &Document, context: &ViewContext<'_>, log: &[String]) -> GuideView {
    let parts = guide_parts(document, context);
    let id = |index: usize| document.blocks().get(index).map(|block| block.id.clone());
    let now: Vec<GuideItemView> = parts
        .now
        .iter()
        .filter_map(|item| item_view(item, &id, log))
        .collect();
    GuideView {
        quote_after: quote_after(&parts).and_then(id),
        quote: parts.quote.as_ref().and_then(|quote| {
            Some(GuideQuoteView {
                block_id: id(quote.index)?,
                quote: quote.quote.clone(),
                who: quote.who.clone(),
                day: quote.day.map(day),
            })
        }),
        checklist: parts.checklist.as_ref().and_then(|list| {
            Some(GuideChecklistView {
                block_id: id(list.index)?,
                items: list
                    .items
                    .iter()
                    .map(|item| GuideToDo {
                        text: item.text.clone(),
                        note: item.note.clone(),
                        checked: item.checked,
                    })
                    .collect(),
            })
        }),
        settled: parts
            .settled
            .iter()
            .filter_map(|item| {
                Some(GuideSettledView {
                    block_id: id(item.index)?,
                    title: item.title.clone(),
                    text: item.text.clone(),
                    from: item.from.map(day),
                    to: item.to.map(day),
                })
            })
            .collect(),
        now,
        notes: notes(document, &parts.notes),
    }
}

fn item_view(
    item: &GuideItem,
    id: &impl Fn(usize) -> Option<String>,
    log: &[String],
) -> Option<GuideItemView> {
    Some(GuideItemView {
        block_id: id(item.index)?,
        title: item.title.clone(),
        text: item.text.clone(),
        since: item.since.map(day),
        not: item.not.as_ref().and_then(|found| example_view(found, id)),
        so: item.so.as_ref().and_then(|found| example_view(found, id)),
        trace: vivarium_core::practice_trace(log, &item.title, TRACE_PARTS).map(|trace| {
            trace
                .marks
                .into_iter()
                .map(|mark| GuideMarkView {
                    title: mark.title,
                    note: mark.note,
                    worked: mark.worked,
                })
                .collect()
        }),
    })
}

fn example_view(
    example: &GuideExample,
    id: &impl Fn(usize) -> Option<String>,
) -> Option<GuideExampleView> {
    Some(GuideExampleView {
        block_id: id(example.index)?,
        text: example.text.clone(),
    })
}

/// Where a new reader's words go: after the last ones, or after what is practised now, or under its heading.
fn quote_after(parts: &GuideParts) -> Option<usize> {
    parts
        .quote
        .as_ref()
        .map(|quote| quote.index)
        .or_else(|| {
            parts
                .now
                .iter()
                .flat_map(|item| item.blocks.iter().copied())
                .max()
        })
        .or(parts.now_heading)
}
