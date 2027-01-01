//! Where the passages of a question stand in the text of a branch, block by block and with each version in them, so that the
//! screens draw the two where the passage is without looking for its words.

use std::ops::Range;

use vivarium_core::{Document, Placed};

use crate::text::blocks::markdown_blocks;
use crate::text::payload::Block;

/// The blocks a passage or a few that share them take, and their lines.
pub(crate) struct Span {
    pub(crate) blocks: Range<usize>,
    pub(crate) bytes: Range<usize>,
    /// The passages in them, by their order in the text.
    passages: Vec<usize>,
    pub(crate) written: bool,
}

/// The span each passage takes, one for those that share a block.
pub(crate) fn spans(document: &Document, placed: &[Placed]) -> Vec<Span> {
    let blocks: Vec<Range<usize>> = document
        .blocks()
        .iter()
        .map(|block| {
            let start = document.start_of(block);
            start..start + document.text_of(block).len()
        })
        .collect();
    let mut out: Vec<Span> = Vec::new();
    for (at, passage) in placed.iter().enumerate() {
        let from = blocks.partition_point(|block| block.end <= passage.range.start);
        let to = blocks
            .partition_point(|block| block.start < passage.range.end)
            .max(from);
        let held = blocks.get(from..to).unwrap_or_default();
        let start = held.first().map_or(passage.range.start, |first| {
            first.start.min(passage.range.start)
        });
        let end = held
            .last()
            .map_or(passage.range.end, |last| last.end.max(passage.range.end));
        match out.last_mut() {
            Some(last) if from < last.blocks.end || start < last.bytes.end => {
                last.blocks.end = last.blocks.end.max(to);
                last.bytes.end = last.bytes.end.max(end);
                last.passages.push(at);
                last.written |= passage.written;
            }
            _ => out.push(Span {
                blocks: from..to,
                bytes: start..end,
                passages: vec![at],
                written: passage.written,
            }),
        }
    }
    out
}

/// The text of a span with what the version the file does not hold says in its passages.
pub(crate) fn other_text(current: &str, span: &Span, placed: &[Placed], says: &[String]) -> String {
    let mut text = String::new();
    let mut at = span.bytes.start;
    for &passage in &span.passages {
        let range = &placed[passage].range;
        text.push_str(current.get(at..range.start).unwrap_or_default());
        text.push_str(&says[passage]);
        at = range.end;
    }
    text.push_str(current.get(at..span.bytes.end).unwrap_or_default());
    text
}

/// The blocks of a stretch of the body. A line of its own comes first, so that a break at its start is never read as data.
pub(crate) fn blocks_in(text: &str, verse: bool) -> Vec<Block> {
    markdown_blocks(format!("\n{text}"), verse)
}
