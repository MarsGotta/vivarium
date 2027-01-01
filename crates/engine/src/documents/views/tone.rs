//! The Tono as its view draws it (DocTono): the four dials with the author's sentence under each, a card per head that
//! tells the work with its example, and the lists of what the text does and never does, with what Revisar finds of
//! each «nunca» rule that names a check.

use serde::Serialize;
use ts_rs::TS;
use vivarium_core::{DIAL_SCALE, Document, NeverRule, ToneList, ViewBlock};

use super::{ViewContext, notes, runs};
use crate::text::payload::{Block, Run};

/// One dial of the Tono.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ToneDialView {
    /// Its name, in the kit's words.
    pub name: String,
    /// The end at 0.
    pub low: String,
    /// The end at the top of the scale.
    pub high: String,
    /// Its paragraph, when the text has one: a press writes in it, and moving the dial rewrites its marker.
    pub block_id: Option<String>,
    /// Where the paragraph's marker puts it, from 0 to `scale`; none when the text says no position.
    pub value: Option<u8>,
    /// The author's sentence under it.
    pub text: Vec<Run>,
}

/// A head that tells some of the work.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ToneHeadView {
    /// Its paragraph.
    pub block_id: String,
    /// Its paragraph's place in the document, from 0: what a proposed example names.
    pub place: u32,
    /// The root it is.
    pub root: String,
    /// Its name, as the lead writes it.
    pub name: String,
    /// The root's whole name, for its initials.
    pub full_name: String,
    /// The thread tone (1 to 4) of its point of view.
    pub thread: Option<u8>,
    /// The sentences of its paragraph.
    pub lines: Vec<String>,
    /// Its example, as the text writes it.
    pub example: Option<String>,
    /// The example's paragraph.
    pub example_block: Option<String>,
}

/// One rule of a list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ToneRuleView {
    /// Its words.
    pub text: String,
    /// How many findings Revisar reports for it across the work's parts, when the rule names a check it makes.
    pub count: Option<u32>,
}

/// The list of what the text does, or of what it never does.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ToneListView {
    /// The list.
    pub block_id: String,
    /// Its rules.
    pub items: Vec<ToneRuleView>,
}

/// A sentence of the work kept as how it sounds.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ToneQuoteView {
    /// Its paragraph.
    pub block_id: String,
    /// The sentence.
    pub text: String,
    /// The text it comes from.
    pub from: Option<String>,
}

/// The Tono as its view draws it.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ToneView {
    /// One per dial of the kit, in its order.
    pub dials: Vec<ToneDialView>,
    /// The top of a dial's scale.
    pub scale: u8,
    /// The paragraph a new dial's paragraph goes after.
    pub dials_end: Option<String>,
    /// The heads, in the order of the text.
    pub heads: Vec<ToneHeadView>,
    /// What the text does.
    pub yes: Option<ToneListView>,
    /// What it never does, each with what Revisar finds of it.
    pub never: Option<ToneListView>,
    /// The sentences of the work kept as how it sounds.
    pub quotes: Vec<ToneQuoteView>,
    /// What the view does not recognise, as the author wrote it.
    pub notes: Vec<Block>,
}

pub(super) fn declarations(config: &ts_rs::Config) -> [String; 6] {
    [
        ToneDialView::decl(config),
        ToneHeadView::decl(config),
        ToneRuleView::decl(config),
        ToneListView::decl(config),
        ToneQuoteView::decl(config),
        ToneView::decl(config),
    ]
}

/// What the Tono's view needs beyond its text: the whole names of the roots, and what Revisar finds of a rule.
pub(crate) struct ToneFacts<'a> {
    /// The roots' ids and whole names.
    pub(crate) names: &'a [(String, String)],
    /// How many findings Revisar reports for a rule across the work, when it makes that check.
    pub(crate) found: &'a dyn Fn(&NeverRule) -> Option<u32>,
}

/// The Tono's view.
pub(crate) fn tone(
    document: &Document,
    context: &ViewContext<'_>,
    facts: &ToneFacts<'_>,
) -> ToneView {
    let words = context.words;
    let blocks = vivarium_core::view_blocks(document, words, context.names);
    let parts = vivarium_core::tone_parts(document, &blocks, words, context.threads);
    let id = |index: usize| blocks.get(index).map(|block| block.id.clone());
    let dials = parts
        .dials
        .iter()
        .filter_map(|dial| {
            let named = words.tone.dials.get(dial.dial)?;
            Some(ToneDialView {
                name: named.name.clone(),
                low: named.low.clone(),
                high: named.high.clone(),
                block_id: dial.index.and_then(id),
                value: dial.value,
                text: runs(&dial.text),
            })
        })
        .collect();
    ToneView {
        dials,
        scale: DIAL_SCALE,
        dials_end: vivarium_core::dials_end(&parts, &blocks).and_then(id),
        heads: heads(&parts.heads, &blocks, context, facts),
        yes: parts
            .yes
            .as_ref()
            .and_then(|list| list_view(list, &id, &|_| None)),
        never: parts.never.as_ref().and_then(|list| {
            list_view(list, &id, &|rule| {
                vivarium_core::never_rule(rule, words).and_then(|rule| (facts.found)(&rule))
            })
        }),
        quotes: parts
            .quotes
            .iter()
            .filter_map(|quote| {
                Some(ToneQuoteView {
                    block_id: id(quote.index)?,
                    text: quote.text.clone(),
                    from: quote.from.clone(),
                })
            })
            .collect(),
        notes: notes(document, &parts.notes),
    }
}

fn heads(
    heads: &[vivarium_core::ToneHead],
    blocks: &[ViewBlock],
    context: &ViewContext<'_>,
    facts: &ToneFacts<'_>,
) -> Vec<ToneHeadView> {
    let id = |index: usize| blocks.get(index).map(|block| block.id.clone());
    heads
        .iter()
        .filter_map(|head| {
            let thread = context
                .threads
                .iter()
                .position(|told| *told == head.root)
                .and_then(|at| u8::try_from(at % 4 + 1).ok());
            let full_name = facts
                .names
                .iter()
                .find(|(root, _)| *root == head.root)
                .map_or_else(|| head.name.clone(), |(_, name)| name.clone());
            Some(ToneHeadView {
                block_id: id(head.index)?,
                place: u32::try_from(head.index).ok()?,
                root: head.root.clone(),
                name: head.name.clone(),
                full_name,
                thread,
                lines: head.lines.clone(),
                example: head.example_text.clone(),
                example_block: head.example.and_then(id),
            })
        })
        .collect()
}

fn list_view(
    list: &ToneList,
    id: &impl Fn(usize) -> Option<String>,
    count: &dyn Fn(&str) -> Option<u32>,
) -> Option<ToneListView> {
    Some(ToneListView {
        block_id: id(list.index)?,
        items: list
            .items
            .iter()
            .map(|text| ToneRuleView {
                text: text.clone(),
                count: count(text),
            })
            .collect(),
    })
}
