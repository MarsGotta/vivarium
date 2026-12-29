//! The Tono as its view draws it (DocTono): the four dials, a card per head that tells the work, and the two lists of
//! what the text does and never does. Whatever is none of these is a note.
//!
//! A dial is the paragraph whose bold lead is the dial's name. Its position is written inside that paragraph, after the
//! name, as «(3 de 10)»: a whole number from 0 to [`DIAL_SCALE`], «de» being the kit's word. With no such marker the
//! dial has no position, and the view never guesses one. Moving the dial rewrites only that marker's number, or adds
//! the marker after the name when the paragraph has none.
//!
//! A head is a paragraph whose bold lead is the name of a root that tells some of the work. Its example is the paragraph
//! right after it that opens with the kit's example word in bold («**Ejemplo.** …») or is all a quote («…»).

use std::collections::BTreeSet;
use std::ops::Range;

use super::edits::{self, ViewEditError};
use super::forms::{cut, fold, plain_of, same, sentence_end};
use super::{Shape, ToneWords, ViewBlock, ViewWords};
use crate::document::{BlockKind, Document};
use crate::inline::Run;
use crate::rich::Node;

/// The top of a dial's scale: a dial reads from 0 to this.
pub const DIAL_SCALE: u8 = 10;

/// A deterministic check of Revisar that a «nunca» rule names.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NeverRule {
    /// A dialogue line opened with a hyphen instead of an em dash.
    Dash,
    /// Straight double quotes instead of «».
    Quotes,
    /// A question or an exclamation that never opens.
    Opening,
    /// Three dots instead of an ellipsis.
    Dots,
    /// Two spaces between words.
    Space,
    /// Sentences longer on average than the author's cap.
    MeanSentence,
    /// More «como» than the author's cap.
    Comparison,
    /// More «y» in one sentence than the author's cap.
    Chained,
    /// A word or phrase the rule quotes, which the author forbade or capped.
    Term(String),
}

/// One dial of the Tono, in the order of the kit's dials.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToneDial {
    /// Which of the kit's dials it is.
    pub dial: usize,
    /// The paragraph that is the dial's, when the text has one.
    pub index: Option<usize>,
    /// Where the paragraph's marker puts it, from 0 to [`DIAL_SCALE`]; none without a marker.
    pub value: Option<u8>,
    /// The author's sentence under the dial: the paragraph after its lead, without the marker.
    pub text: Vec<Run>,
}

/// A head that tells some of the work, and how the text says it narrates.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToneHead {
    /// Its paragraph.
    pub index: usize,
    /// The root it is.
    pub root: String,
    /// Its name, as the lead writes it.
    pub name: String,
    /// Each sentence of the paragraph after the lead.
    pub lines: Vec<String>,
    /// The paragraph that is its example, when the text has one.
    pub example: Option<usize>,
    /// The example's words.
    pub example_text: Option<String>,
}

/// One of the two lists: what the text does, or what it never does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToneList {
    /// The list.
    pub index: usize,
    /// The heading or the paragraph in bold that names it.
    pub title: usize,
    /// Its items' words.
    pub items: Vec<String>,
}

/// A sentence of the work the author keeps as how it sounds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToneQuote {
    /// Its paragraph.
    pub index: usize,
    /// The sentence, without its quote marks.
    pub text: String,
    /// The text it comes from, as written in brackets after it.
    pub from: Option<String>,
}

/// What the Tono's view shows, read from its blocks.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ToneParts {
    /// One per dial of the kit, in its order.
    pub dials: Vec<ToneDial>,
    /// The heads, in the order the text has them.
    pub heads: Vec<ToneHead>,
    /// What the text does.
    pub yes: Option<ToneList>,
    /// What it never does.
    pub never: Option<ToneList>,
    /// The sentences kept as how the work sounds, in order.
    pub quotes: Vec<ToneQuote>,
    /// The blocks that are none of these, in order.
    pub notes: Vec<usize>,
}

/// Reads the Tono's parts from its blocks. `told` are the roots that tell some of the work: only their paragraphs are
/// heads.
#[must_use]
pub fn tone_parts(
    document: &Document,
    blocks: &[ViewBlock],
    words: &ViewWords,
    told: &[String],
) -> ToneParts {
    let tone = &words.tone;
    let mut used = BTreeSet::new();
    let dials = dials(blocks, words, &mut used);
    let heads = heads(blocks, tone, told, &mut used);
    let yes = list(document, blocks, &tone.yes, &used);
    used.extend(yes.iter().flat_map(|list| [list.index, list.title]));
    let never = list(document, blocks, &tone.never, &used);
    used.extend(never.iter().flat_map(|list| [list.index, list.title]));
    let quotes = quotes(blocks, &tone.quoted, &mut used);
    ToneParts {
        quotes,
        dials,
        heads,
        yes,
        never,
        notes: super::notes_of(blocks, &used),
    }
}

fn dials(blocks: &[ViewBlock], words: &ViewWords, used: &mut BTreeSet<usize>) -> Vec<ToneDial> {
    let mut found = Vec::with_capacity(words.tone.dials.len());
    for (dial, named) in words.tone.dials.iter().enumerate() {
        let block = blocks.iter().find(|block| {
            !used.contains(&block.index)
                && block.shape == Shape::Paragraph
                && block
                    .lead
                    .as_deref()
                    .is_some_and(|lead| same(&without_marker(lead, &words.of), &named.name))
        });
        let mut read = ToneDial {
            dial,
            index: None,
            value: None,
            text: Vec::new(),
        };
        if let Some(block) = block {
            used.insert(block.index);
            read.index = Some(block.index);
            let lead = block.lead.as_deref().unwrap_or_default();
            let (text, value) = match dial_marker(lead, &words.of) {
                Some((_, value)) => (block.body.clone(), Some(value)),
                None => body_without_marker(&block.body, &words.of),
            };
            read.value = value;
            read.text = text;
        }
        found.push(read);
    }
    found
}

/// The quotes under a heading that holds one of `headings`. The heading is taken with them.
fn quotes(blocks: &[ViewBlock], headings: &[String], used: &mut BTreeSet<usize>) -> Vec<ToneQuote> {
    let over: BTreeSet<usize> = blocks
        .iter()
        .filter(|block| matches!(block.shape, Shape::Heading(_)))
        .filter(|block| headings.iter().any(|word| same(block.text.trim(), word)))
        .map(|block| block.index)
        .collect();
    let found: Vec<ToneQuote> = blocks
        .iter()
        .filter(|block| !used.contains(&block.index) && block.shape == Shape::Paragraph)
        .filter(|block| block.section.is_some_and(|at| over.contains(&at)))
        .filter_map(quote_of)
        .collect();
    used.extend(found.iter().map(|quote| quote.index));
    if !found.is_empty() {
        used.extend(over);
    }
    found
}

/// A paragraph that opens with a quote, with what stands in brackets after it.
fn quote_of(block: &ViewBlock) -> Option<ToneQuote> {
    let rest = block.text.trim().strip_prefix('«')?;
    let (text, after) = rest.rsplit_once('»')?;
    let from = after
        .trim_matches(['.', ' '])
        .strip_prefix('(')
        .and_then(|inner| inner.strip_suffix(')'))
        .map(str::to_owned);
    Some(ToneQuote {
        index: block.index,
        text: text.to_owned(),
        from,
    })
}

/// The body without its dial marker, and the marker's value.
fn body_without_marker(body: &[Run], of: &str) -> (Vec<Run>, Option<u8>) {
    let text = plain_of(body);
    let Some((mut range, value)) = dial_marker(&text, of) else {
        return (body.to_vec(), None);
    };
    if text[..range.start].ends_with(' ') {
        range.start -= 1;
    } else if text[range.end..].starts_with(' ') {
        range.end += 1;
    }
    (cut(body, &range), Some(value))
}

fn without_marker(lead: &str, of: &str) -> String {
    match dial_marker(lead, of) {
        Some((range, _)) => format!("{}{}", &lead[..range.start], &lead[range.end..])
            .trim()
            .to_owned(),
        None => lead.to_owned(),
    }
}

/// The first dial marker a text holds, «(3 de 10)», with the bytes it takes and its value.
fn dial_marker(text: &str, of: &str) -> Option<(Range<usize>, u8)> {
    marker_number(text, of).map(|(whole, _, value)| (whole, value))
}

/// The first dial marker a text holds: the bytes of the whole marker, the bytes of its number, and the number.
fn marker_number(text: &str, of: &str) -> Option<(Range<usize>, Range<usize>, u8)> {
    let mut from = 0;
    while let Some(open) = text[from..].find('(').map(|at| at + from) {
        let close = text[open..].find(')').map(|at| at + open)?;
        let inner = &text[open + 1..close];
        let tokens: Vec<&str> = inner.split_whitespace().collect();
        let scale = DIAL_SCALE.to_string();
        if let [number, word, top] = tokens.as_slice()
            && same(word, of)
            && *top == scale
            && let Ok(value) = number.parse::<u8>()
            && value <= DIAL_SCALE
        {
            let at = open + 1 + inner.find(number).unwrap_or(0);
            return Some((open..close + 1, at..at + number.len(), value));
        }
        from = close + 1;
    }
    None
}

/// What a dial's position is, read from its paragraph's text: «**Distancia (3 de 10).** …» is 3.
#[must_use]
pub fn dial_value(text: &str, words: &ViewWords) -> Option<u8> {
    dial_marker(text, &words.of).map(|(_, value)| value)
}

/// The document's text with paragraph `index`'s dial at `value`: only the marker's number changes, or, with no marker,
/// «(value de 10)» goes in after the name in bold. Every other byte stays.
///
/// # Errors
/// When there is no such paragraph, the value is past the scale, or the paragraph has no marker and no name in bold.
pub fn set_dial(
    document: &Document,
    index: usize,
    value: u8,
    words: &ViewWords,
) -> Result<String, ViewEditError> {
    if value > DIAL_SCALE {
        return Err(ViewEditError::OutOfScale(value));
    }
    let block = edits::paragraph(document, index)?;
    let text = document.text_of(block);
    let start = document.start_of(block);
    let (range, replacement) = match marker_number(text, &words.of) {
        Some((_, number, _)) => (number, value.to_string()),
        None => {
            let at = name_end(text).ok_or(ViewEditError::NoLead(index))?;
            (at..at, format!(" ({value} {} {DIAL_SCALE})", words.of))
        }
    };
    let source = document.source();
    Ok(format!(
        "{}{replacement}{}",
        &source[..start + range.start],
        &source[start + range.end..]
    ))
}

/// Where the name in bold a paragraph's source opens with ends, before its point or colon.
pub(super) fn name_end(text: &str) -> Option<usize> {
    let opener = ["**", "__"]
        .into_iter()
        .find(|mark| text.starts_with(mark))?;
    let inside = &text[opener.len()..];
    let end = inside.find(opener)?;
    let name = inside[..end].trim_end_matches(['.', ':', ' ']);
    (!name.is_empty()).then_some(opener.len() + name.len())
}

fn heads(
    blocks: &[ViewBlock],
    tone: &ToneWords,
    told: &[String],
    used: &mut BTreeSet<usize>,
) -> Vec<ToneHead> {
    let mut found = Vec::new();
    for block in blocks {
        let head = block.shape == Shape::Paragraph
            && !used.contains(&block.index)
            && block
                .lead_root
                .as_ref()
                .is_some_and(|root| told.contains(root));
        if !head {
            continue;
        }
        used.insert(block.index);
        let example = blocks
            .get(block.index + 1)
            .filter(|next| !used.contains(&next.index))
            .and_then(|next| example_of(next, tone).map(|text| (next.index, text)));
        if let Some((at, _)) = &example {
            used.insert(*at);
        }
        found.push(ToneHead {
            index: block.index,
            root: block.lead_root.clone().unwrap_or_default(),
            name: block.lead.clone().unwrap_or_default(),
            lines: sentences(plain_of(&block.body).trim()),
            example: example.as_ref().map(|(at, _)| *at),
            example_text: example.map(|(_, text)| text),
        });
    }
    found
}

/// The words of an example paragraph: its body after the example word in bold, or the whole quote.
fn example_of(block: &ViewBlock, tone: &ToneWords) -> Option<String> {
    if block.shape != Shape::Paragraph {
        return None;
    }
    if let Some(lead) = block.lead.as_deref() {
        let named = tone.example.iter().any(|word| same(word, lead));
        let body = plain_of(&block.body).trim().to_owned();
        return (named && !body.is_empty()).then_some(body);
    }
    let text = block.text.trim();
    quoted(text).then(|| text.to_owned())
}

/// Whether a text is all one quote: «…», “…” or "…", with a point after it at most.
fn quoted(text: &str) -> bool {
    let text = text.trim_end_matches(['.', ' ']);
    [('«', '»'), ('“', '”'), ('"', '"')]
        .iter()
        .any(|(open, close)| {
            text.starts_with(*open) && text.ends_with(*close) && text.chars().count() > 2
        })
}

/// Whether `text` is one paragraph the Tono reads as a head's example: what an AI's proposed example must be.
#[must_use]
pub fn is_example(text: &str, words: &ViewWords) -> bool {
    let document = Document::parse(text.to_owned());
    let [block] = document.blocks() else {
        return false;
    };
    if block.kind != BlockKind::Paragraph {
        return false;
    }
    let names = crate::mentions::MentionNames::default();
    let read = super::view_blocks(&document, words, &names);
    read.first()
        .and_then(|block| example_of(block, &words.tone))
        .is_some()
}

fn sentences(text: &str) -> Vec<String> {
    let mut found = Vec::new();
    let mut at = 0;
    while at < text.len() {
        let end = sentence_end(text, at);
        let sentence = text[at..end].trim();
        if !sentence.is_empty() {
            found.push(sentence.to_owned());
        }
        at = end;
    }
    found
}

/// The list a heading or a paragraph all in bold names with one of `names`, right under it.
fn list(
    document: &Document,
    blocks: &[ViewBlock],
    names: &[String],
    used: &BTreeSet<usize>,
) -> Option<ToneList> {
    blocks.iter().find_map(|title| {
        if used.contains(&title.index) || !names_list(title, names) {
            return None;
        }
        let next = blocks.get(title.index + 1)?;
        let items = list_items(document, next.index)?;
        Some(ToneList {
            index: next.index,
            title: title.index,
            items: items.into_iter().map(|(text, _)| text).collect(),
        })
    })
}

fn names_list(block: &ViewBlock, names: &[String]) -> bool {
    let name = match block.shape {
        Shape::Heading(_) => block.text.trim().trim_end_matches(['.', ':']),
        Shape::Paragraph if plain_of(&block.body).trim().is_empty() => {
            block.lead.as_deref().unwrap_or_default()
        }
        _ => return false,
    };
    !name.is_empty() && names.iter().any(|word| same(word, name))
}

/// The words of each item of the list at `index` (each item's first paragraph) and its tick, for a list of tasks. A
/// list of one line the editor keeps as it is (a single «- …» reads like a line of dialogue) is read from its source.
pub(super) fn list_items(document: &Document, index: usize) -> Option<Vec<(String, Option<bool>)>> {
    let block = document.blocks().get(index)?;
    let Some(Node::List(list)) = document.rich_of(block) else {
        return line_items(document.text_of(block));
    };
    Some(
        list.items
            .iter()
            .map(|item| {
                let text = match item.content.first() {
                    Some(Node::Paragraph(text)) => plain_of(&text.runs).trim().to_owned(),
                    _ => String::new(),
                };
                (text, item.checked)
            })
            .collect(),
    )
}

/// The items of a block whose every line opens a list item: «- », «* », «+ » or «1. », with its box when it has one.
fn line_items(source: &str) -> Option<Vec<(String, Option<bool>)>> {
    let mut items = Vec::new();
    for line in source.lines() {
        let line = line.trim_start();
        let rest = ["- ", "* ", "+ "]
            .iter()
            .find_map(|marker| line.strip_prefix(marker))?;
        let (checked, rest) = match rest.get(..3) {
            Some("[ ]") => (Some(false), &rest[3..]),
            Some("[x]" | "[X]") => (Some(true), &rest[3..]),
            _ => (None, rest),
        };
        let runs = crate::inline::parse_runs(rest.trim());
        items.push((plain_of(&runs).trim().to_owned(), checked));
    }
    (!items.is_empty()).then_some(items)
}

/// The check of Revisar a «nunca» rule names: one the kit's words for the checks name, or else the word in «» it
/// quotes. None when it names no check.
#[must_use]
pub fn never_rule(rule: &str, words: &ViewWords) -> Option<NeverRule> {
    let folded = fold(rule);
    let named = words
        .tone
        .checks
        .iter()
        .flat_map(|(check, phrases)| phrases.iter().map(move |phrase| (check, fold(phrase))))
        .filter(|(_, phrase)| !phrase.is_empty() && folded.contains(phrase.as_str()))
        .max_by_key(|(_, phrase)| phrase.len())
        .map(|(check, _)| check.clone());
    named.or_else(|| quoted_term(rule).map(NeverRule::Term))
}

/// The first words a text quotes in «».
fn quoted_term(text: &str) -> Option<String> {
    let open = text.find('«')?;
    let rest = &text[open + '«'.len_utf8()..];
    let close = rest.find('»')?;
    let term = rest[..close].trim();
    (!term.is_empty()).then(|| term.to_owned())
}

/// The paragraph that a new dial paragraph goes after: the last dial's, or the text's last block.
#[must_use]
pub fn dials_end(parts: &ToneParts, blocks: &[ViewBlock]) -> Option<usize> {
    parts
        .dials
        .iter()
        .filter_map(|dial| dial.index)
        .max()
        .or_else(|| blocks.len().checked_sub(1))
}
