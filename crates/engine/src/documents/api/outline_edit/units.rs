//! The changes to one unit: its line's sentence, who tells it, its day, a new one and a move.

use std::path::{Path, PathBuf};

use vivarium_core::{
    Day, move_block, renumber_references, replace_when, set_line_body, set_line_narrator, split,
    swap_sections, when_line, with_story_start,
};

use super::book::{Book, snapshot};
use super::{Desk, Done};
use crate::base::error::EngineError;
use crate::documents::outline::{self, OutlineReceipt, Snapshot};
use crate::documents::views;
use crate::kit;
use crate::store::Change;
use crate::tree;
use crate::tree::payload::BranchMove;

fn not_there(id: &str) -> EngineError {
    EngineError::NotFound(id.to_owned())
}

pub(super) fn heading_of(snap: &Snapshot, at: usize) -> String {
    let Some(station) = snap.station_of(at) else {
        return snap.code(at);
    };
    let node = &snap.nodes()[station];
    outline::heading(node)
}

/// Writes one line of the outline: the one there is, changed by `change`, or a new one saying `fresh`.
fn write_line(
    desk: &mut Desk<'_>,
    branch: &str,
    change: impl FnOnce(&str, usize, &str) -> Option<String>,
    fresh: impl FnOnce(&str) -> String,
) -> Result<Done, EngineError> {
    let mut book = Book::load(desk)?;
    let snap = snapshot(desk, &book.text);
    let at = snap.at(branch).ok_or_else(|| not_there(branch))?;
    match snap.line(at) {
        Some((index, lead)) => {
            book.text = change(&book.text, index, lead).ok_or_else(|| {
                EngineError::Invalid("that line cannot be rewritten from here".to_owned())
            })?;
        }
        None => {
            let paragraph = fresh(&snap.code(at));
            book.put(snap.anchor(at), &heading_of(&snap, at), &paragraph);
        }
    }
    let mut done = Done::default();
    book.save(desk, &mut done)?;
    done.undoable.clear();
    done.receipt.id = Some(branch.to_owned());
    Ok(done)
}

/// One line of text, with its spaces tidied: what a field of the views gives.
pub(super) fn one_line(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

pub(super) fn summary(desk: &mut Desk<'_>, branch: &str, text: &str) -> Result<Done, EngineError> {
    let sentence = one_line(text);
    write_line(
        desk,
        branch,
        |source, index, lead| set_line_body(source, index, lead, &sentence),
        |code| format!("**{code}.** {sentence}").trim_end().to_owned(),
    )
}

pub(super) fn narrator(desk: &mut Desk<'_>, branch: &str, name: &str) -> Result<Done, EngineError> {
    let name = one_line(name).replace(['(', ')', '*'], "");
    if name.is_empty() {
        return Err(EngineError::Invalid("who tells it has no name".to_owned()));
    }
    write_line(
        desk,
        branch,
        |source, index, _| set_line_narrator(source, index, &name),
        |code| format!("**{code} ({name}).**"),
    )
}

pub(super) fn add(
    desk: &mut Desk<'_>,
    parent: &str,
    before: Option<&str>,
) -> Result<Done, EngineError> {
    let nodes = tree::scan_open(desk.dir, desk.kit);
    let unit = desk.config.unit.clone();
    let (planned, _) = tree::add_branch(desk.dir, &nodes, Some(parent), Some(&unit), desk.kit)?;
    desk.change_tree(&planned)?;
    let mut done = match before {
        Some(before) => move_to(
            desk,
            &planned.to,
            &BranchMove::Before {
                target: before.to_owned(),
            },
        )?,
        None => Done {
            receipt: OutlineReceipt {
                id: Some(planned.to),
                undo: None,
            },
            ..Done::default()
        },
    };
    done.undoable.clear();
    Ok(done)
}

/// Moves a branch through the tree's own move, then says the new numbers in the outline's lines, headings and threads,
/// and takes the line of the branch to where it now stands.
pub(super) fn move_to(
    desk: &mut Desk<'_>,
    branch: &str,
    action: &BranchMove,
) -> Result<Done, EngineError> {
    let book = Book::load(desk)?;
    let before = snapshot(desk, &book.text);
    let planned = tree::move_branch(desk.dir, before.nodes(), branch, action, desk.open())?;
    let mut done = Done::default();
    done.receipt.id = Some(planned.to.clone());
    if planned.changes.is_empty() {
        return Ok(done);
    }
    desk.change_tree(&planned)?;
    done.undoable = planned.changes;
    let after = snapshot(desk, &book.text);
    let names = before.renamed(&after, &planned.moves);
    let mut next = book;
    next.text = renumber_references(&next.text, &before.referring(), &before.known, &names);
    if let Some(swapped) = sections_swapped(&next.text, &before, branch, action) {
        next.text = swapped;
    }
    if let Some(moved) = relocate(&next.text, &before, &after, (branch, &planned.to)) {
        next.text = moved;
    }
    next.save(desk, &mut done)?;
    done.receipt.undo = None;
    Ok(done)
}

/// A station moved one place up or down takes its section with it: its heading and its neighbour's change places.
fn sections_swapped(
    text: &str,
    before: &Snapshot,
    branch: &str,
    action: &BranchMove,
) -> Option<String> {
    let at = before.at(branch)?;
    let level = &before.nodes()[at].level.id;
    let same = |node: &usize| &before.nodes()[*node].level.id == level;
    let neighbour = match action {
        BranchMove::Up => (0..at).rev().find(same)?,
        BranchMove::Down => (at + 1..before.nodes().len()).find(same)?,
        _ => return None,
    };
    swap_sections(text, before.heading(at)?, before.heading(neighbour)?)
}

/// The moved branch's line taken after the line of the unit now before it.
fn relocate(
    text: &str,
    before: &Snapshot,
    after: &Snapshot,
    (from, to): (&str, &str),
) -> Option<String> {
    let (index, _) = before.line(before.at(from)?)?;
    if !matches!(
        before.blocks.get(index)?.shape,
        vivarium_core::Shape::Paragraph
    ) {
        return None;
    }
    move_block(text, index, new_anchor(before, after, after.at(to)?)?)
}

/// The block of the outline, as it was before the move, that the line of the branch now at `now` goes after.
fn new_anchor(before: &Snapshot, after: &Snapshot, now: usize) -> Option<usize> {
    let station = after.station_of(now)?;
    let previous = (station..now)
        .rev()
        .filter(|&unit| after.is_unit(unit))
        .find_map(|unit| before.line(before.at(&after.nodes()[unit].id)?));
    if let Some((line, _)) = previous {
        return Some(line);
    }
    let old = before.at(&after.nodes()[station].id)?;
    before
        .summary(old)
        .into_iter()
        .chain(before.when(old))
        .max()
        .or_else(|| before.heading(old))
}

/// The day the author gave, or why it cannot be written.
pub(super) fn parse_day(day: &str) -> Result<Day, EngineError> {
    views::day_of(day)
        .ok_or_else(|| EngineError::Invalid("the day is not written as YYYY-MM-DD".to_owned()))
}

/// Whether the text has the line that says when, under the kit's word for it.
pub(super) fn says_when(desk: &Desk<'_>, text: &str) -> bool {
    when_line(text, desk.words.outline.when_word()).is_some()
}

/// The file of a branch with the day written in its «Cuándo.» line, when it has one that names a day.
pub(super) fn when_said(desk: &Desk<'_>, source: &str, day: Day) -> Option<String> {
    let document = vivarium_core::Document::parse(source.to_owned());
    let index = document
        .blocks()
        .iter()
        .position(|block| says_when(desk, document.text_of(block)))?;
    replace_when(source, index, desk.words, day)
}

pub(super) fn day(
    desk: &mut Desk<'_>,
    branch: &str,
    day: &str,
    after: Option<String>,
) -> Result<Done, EngineError> {
    let said = parse_day(day)?;
    let bytes = desk.dir.read(Path::new(branch))?;
    let source = String::from_utf8(bytes.clone())
        .map_err(|_| EngineError::Invalid("the file is not UTF-8 text".to_owned()))?;
    let next = if says_when(desk, split(&source).body) {
        when_said(desk, &source, said)
    } else {
        let key = kit::scenes(desk.kit).timeline.starts_key;
        with_story_start(&source, &key, Some(day))
    }
    .ok_or_else(|| EngineError::Invalid("the day cannot be written in that file".to_owned()))?;
    let mut done = Done::default();
    done.receipt.id = Some(branch.to_owned());
    done.receipt.undo = after;
    if next == source {
        return Ok(done);
    }
    let changes = vec![Change {
        path: PathBuf::from(branch),
        before: Some(bytes),
        after: Some(next.into_bytes()),
        permissions: None,
    }];
    desk.write(&changes)?;
    if done.receipt.undo.is_some() {
        done.undoable = changes;
    }
    Ok(done)
}
