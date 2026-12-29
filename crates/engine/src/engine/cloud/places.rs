//! Where the passages of a question stand in the text of a branch, block by block and with each version in them, so that the
//! screens draw the two where the passage is without looking for its words.

use std::ops::Range;
use std::path::Path;

use vivarium_core::{Document, Joined, Placed};

use super::CloudPlace;
use super::naming::branch_of;
use super::questions::{Seen, blob};
use crate::engine::markdown_blocks;
use crate::store::cloud::{self, QuestionKind};
use crate::store::{self, Directory};
use crate::tree;

/// The blocks a passage or a few that share them take, and their lines.
struct Span {
    blocks: Range<usize>,
    bytes: Range<usize>,
    /// The passages in them, by their order in the text.
    passages: Vec<usize>,
    written: bool,
}

/// The span each passage takes, one for those that share a block.
fn spans(document: &Document, placed: &[Placed]) -> Vec<Span> {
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
fn other_text(current: &str, span: &Span, placed: &[Placed], says: &[String]) -> String {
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
fn blocks_in(text: &str, verse: bool) -> Vec<crate::payload::Block> {
    markdown_blocks(format!("\n{text}"), verse)
}

fn place(seen: &Seen, current: &str, span: &Span, other: &str, verse: bool) -> Option<CloudPlace> {
    let held = blocks_in(current.get(span.bytes.clone())?, verse);
    let other = blocks_in(other, verse);
    let (first, second) = match seen.turned {
        true => (other, held),
        false => (held, other),
    };
    Some(CloudPlace {
        from: u32::try_from(span.blocks.start).ok()?,
        to: u32::try_from(span.blocks.end).ok()?,
        first,
        second,
        written: span.written,
    })
}

fn joined_of(root: &Path, seen: &Seen) -> Option<Joined> {
    let question = &seen.question;
    let ours = blob(root, question.ours.as_ref())?;
    let theirs = blob(root, question.theirs.as_ref())?;
    let base = blob(root, question.base.as_ref());
    cloud::texts(&question.path, base.as_deref(), &ours, &theirs)
}

/// Where the passages of the question stand. Nothing when one of them cannot be shown in the text: the file is no branch, the
/// question is no passage of it, or a passage is in its data.
pub(super) fn of(root: &Path, seen: &Seen) -> Vec<CloudPlace> {
    if seen.question.kind != QuestionKind::Passages {
        return Vec::new();
    }
    found(root, seen).unwrap_or_default()
}

fn found(root: &Path, seen: &Seen) -> Option<Vec<CloudPlace>> {
    let (work, branch) = branch_of(&seen.path)?;
    let bytes = Directory::open(root)
        .ok()?
        .read(Path::new(&seen.path))
        .ok()?;
    let current = String::from_utf8(bytes).ok()?;
    let joined = joined_of(root, seen)?;
    let verse = tree::is_verse(&root.join(work), branch);
    let document = Document::parse_as(current.clone(), verse);
    let placed = joined.places_in(&current);
    let body = current.len() - document.body().len();
    if placed.iter().any(|passage| passage.range.start < body) {
        return None;
    }
    // The file holds what the device that asked had: the other version is the one to put in its place.
    let says: Vec<String> = joined
        .passages()
        .iter()
        .map(|passage| passage.theirs.clone())
        .collect();
    spans(&document, &placed)
        .iter()
        .map(|span| {
            place(
                seen,
                &current,
                span,
                &other_text(&current, span, &placed, &says),
                verse,
            )
        })
        .collect()
}

/// When the version of this device was made: the first one of the history that holds the file as it is. The history is this
/// space's own, so a version that came from elsewhere says when it was made there.
pub(super) fn made_at(root: &Path, seen: &Seen) -> Option<u32> {
    if seen.question.kind != QuestionKind::Passages {
        return None;
    }
    let id = seen.versions()[0]?;
    let log = [
        "log",
        "--raw",
        "--no-abbrev",
        "--format=%ct",
        "--no-show-signature",
        "-n",
        "200",
        "HEAD",
    ];
    let told = store::cloud_git(root).read(&log, &[seen.question.path.as_str()])?;
    made_in(&String::from_utf8_lossy(&told), id)
}

/// The oldest time of a raw log whose change left the file as `id`.
fn made_in(log: &str, id: &str) -> Option<u32> {
    let (mut at, mut found) = (None, None);
    for line in log.lines().filter(|line| !line.is_empty()) {
        match line.strip_prefix(':') {
            None => at = line.trim().parse::<u32>().ok(),
            Some(change) if change.split_whitespace().nth(3) == Some(id) => found = at,
            Some(_) => {}
        }
    }
    found
}
