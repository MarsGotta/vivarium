//! The two changes a view makes to one paragraph of the author's text: «Decidir» rewrites the paragraph's marker,
//! «Descartar» takes the paragraph away. Every byte outside the paragraph stays as it was.

use std::ops::Range;

use super::forms::{Folded, fold};
use super::{Day, ViewWords};
use crate::document::{Block, BlockKind, Document};

/// Why a view's change to a paragraph cannot be made.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ViewEditError {
    /// The document has no block at that position.
    #[error("the document has no block {0}")]
    NoBlock(usize),
    /// The block is not a paragraph.
    #[error("block {0} is not a paragraph")]
    NotAParagraph(usize),
    /// The paragraph is not a proposal: it has nothing to decide.
    #[error("paragraph {0} holds no proposal")]
    NoProposal(usize),
    /// The paragraph does not open with a name in bold, so a marker has nowhere to go.
    #[error("paragraph {0} opens with no name in bold")]
    NoLead(usize),
    /// A dial's position past the top of its scale.
    #[error("{0} is past the top of the dial's scale")]
    OutOfScale(u8),
    /// The block is not a list, or its item has no task box.
    #[error("block {0} holds no such task")]
    NoTask(usize),
}

/// One piece of a document rebuilt from its blocks: a block as the file has it, or new text.
pub(super) enum Piece {
    /// The block at this place, with its bytes.
    Kept(usize),
    /// A block that was not there, or a block's new text.
    New(String),
}

/// The document's text made of `pieces`, in order. Two blocks that stood one after the other keep the bytes between
/// them; anything else is set apart by a blank line. What comes before the first block and after the last stays.
pub(super) fn rebuild(document: &Document, pieces: &[Piece]) -> String {
    let source = document.source();
    let blocks = document.blocks();
    let (Some(first), Some(last)) = (blocks.first(), blocks.last()) else {
        return source.to_owned();
    };
    let eol = document.eol();
    let mut out = source[..first.span.start].to_owned();
    let mut before: Option<usize> = None;
    for (at, piece) in pieces.iter().enumerate() {
        let now = match piece {
            Piece::Kept(index) => Some(*index),
            Piece::New(_) => None,
        };
        if at > 0 {
            match (before, now) {
                (Some(a), Some(b)) if b == a + 1 => {
                    out.push_str(&source[blocks[a].span.end..blocks[b].span.start])
                }
                _ => {
                    out.push_str(eol);
                    out.push_str(eol);
                }
            }
        }
        match piece {
            Piece::Kept(index) => out.push_str(&source[blocks[*index].span.clone()]),
            Piece::New(text) => out.push_str(text),
        }
        before = now;
    }
    out.push_str(&source[last.span.end..]);
    out
}

/// The marker «Decidir» writes: «(decidido el 19 de diciembre de 2026)».
#[must_use]
pub fn decided_marker(words: &ViewWords, today: Day) -> String {
    format!("({})", decided_words(words, today))
}

fn decided_words(words: &ViewWords, today: Day) -> String {
    let first = |list: &[String]| list.first().cloned().unwrap_or_default();
    let month = words
        .months
        .get(usize::from(today.month.saturating_sub(1)))
        .cloned()
        .unwrap_or_default();
    let of = &words.of;
    let year = today
        .year
        .map(|year| format!(" {of} {year}"))
        .unwrap_or_default();
    format!(
        "{} {} {} {of} {month}{year}",
        first(&words.decided),
        first(&words.on),
        today.day
    )
}

/// The document's text with the proposal of paragraph `index` decided today: its «(propuesta)» becomes «(decidido el
/// <día>)», and a lead that is only «Propuesta.» becomes «Decidido el <día>.».
///
/// # Errors
/// When there is no such paragraph, or it holds no proposal.
pub fn decide(
    document: &Document,
    index: usize,
    words: &ViewWords,
    today: Day,
) -> Result<String, ViewEditError> {
    let block = paragraph(document, index)?;
    let text = document.text_of(block);
    let start = document.start_of(block);
    let (range, replacement) = match proposal_in_brackets(text, words) {
        Some(range) => (range, decided_marker(words, today)),
        None => {
            let range = proposal_lead(text, words).ok_or(ViewEditError::NoProposal(index))?;
            (
                range,
                super::forms::capitalized(&decided_words(words, today)),
            )
        }
    };
    let source = document.source();
    Ok(format!(
        "{}{replacement}{}",
        &source[..start + range.start],
        &source[start + range.end..]
    ))
}

/// The document's text without paragraph `index` and the blank line that set it apart. When the paragraph
/// was written right under the block before it, the blank line that stays is the one after it: without it,
/// two quotes or a title and the line above it would be read as one block.
///
/// # Errors
/// When there is no such paragraph.
pub fn discard(document: &Document, index: usize) -> Result<String, ViewEditError> {
    let block = paragraph(document, index)?;
    let blocks = document.blocks();
    let source = document.source();
    let set_apart = |gap: Range<usize>| source[gap].matches('\n').count() > 1;
    let range = match (
        blocks.get(index + 1),
        index.checked_sub(1).and_then(|at| blocks.get(at)),
    ) {
        (Some(next), Some(previous))
            if !set_apart(previous.span.end..block.span.start)
                && set_apart(block.span.end..next.span.start) =>
        {
            previous.span.end..block.span.end
        }
        (Some(next), _) => block.span.start..next.span.start,
        (None, Some(previous)) => previous.span.end..block.span.end,
        (None, None) => block.span.clone(),
    };
    Ok(format!(
        "{}{}",
        &source[..range.start],
        &source[range.end..]
    ))
}

pub(super) fn paragraph(document: &Document, index: usize) -> Result<&Block, ViewEditError> {
    let block = document
        .blocks()
        .get(index)
        .ok_or(ViewEditError::NoBlock(index))?;
    if block.kind == BlockKind::Paragraph {
        Ok(block)
    } else {
        Err(ViewEditError::NotAParagraph(index))
    }
}

/// The bytes of the first «(propuesta)» of a paragraph's source.
fn proposal_in_brackets(text: &str, words: &ViewWords) -> Option<Range<usize>> {
    let mut from = 0;
    while let Some(open) = text[from..].find('(').map(|at| at + from) {
        let close = text[open..].find(')').map(|at| at + open)?;
        let inner = fold(text[open + 1..close].trim());
        if words.proposed.iter().any(|word| fold(word) == inner) {
            return Some(open..close + 1);
        }
        from = close + 1;
    }
    None
}

/// The bytes of the word «Propuesta» when the paragraph's bold lead is only that word.
fn proposal_lead(text: &str, words: &ViewWords) -> Option<Range<usize>> {
    let opener = ["**", "__"]
        .into_iter()
        .find(|mark| text.starts_with(mark))?;
    let inside = &text[opener.len()..];
    let end = inside.find(opener)?;
    let lead = inside[..end].trim_end_matches(['.', ':']);
    let folded = Folded::of(lead);
    let word = words
        .proposed
        .iter()
        .map(|word| fold(word))
        .find(|word| folded.text.trim() == word)?;
    let range = folded.source(0..word.len());
    Some(opener.len() + range.start..opener.len() + range.end)
}
