//! The changes to a station (an episode) and the ones that add several branches: a new one, its name, what it tells and
//! when it starts, a copy of its scheme, a pasted scheme, its removal and a thread placed along the work.

use std::path::{Path, PathBuf};

use vivarium_core::{
    Document, Shape, remove_bare_heading, remove_block, renumber_references, reword_block, split,
    write_thread,
};

use super::book::{Book, snapshot};
use super::units::{one_line, parse_day, says_when, when_said};
use super::{Desk, Done};
use crate::base::error::EngineError;
use crate::documents::outline::{self, OutlineReceipt, SchemeStation, Snapshot, ThreadAt};
use crate::engine::Engine;
use crate::kit;
use crate::kit::templates::root_types_of;
use crate::roots;
use crate::store::{Change, Moment};
use crate::tree;
use crate::tree::api::tree_actions::deletion;

fn add_node(desk: &mut Desk<'_>, parent: Option<&str>, kind: &str) -> Result<String, EngineError> {
    let nodes = tree::scan_open(desk.dir, desk.kit);
    let (planned, _) = tree::add_branch(desk.dir, &nodes, parent, Some(kind), desk.kit)?;
    desk.change_tree(&planned)?;
    Ok(planned.to)
}

fn name_node(desk: &mut Desk<'_>, id: &str, name: Option<&str>) -> Result<(), EngineError> {
    let planned = tree::rename(desk.dir, desk.kit, id, name, desk.open())?;
    desk.change_tree(&planned)
}

fn receipt(id: Option<String>) -> Done {
    Done {
        receipt: OutlineReceipt { id, undo: None },
        ..Done::default()
    }
}

/// A branch added inside `parent`: its identifier, and the parent's new one when it became a folder.
fn add_child(
    desk: &mut Desk<'_>,
    parent: &str,
    kind: &str,
) -> Result<(String, Option<String>), EngineError> {
    let nodes = tree::scan_open(desk.dir, desk.kit);
    let (planned, now) = tree::add_branch(desk.dir, &nodes, Some(parent), Some(kind), desk.kit)?;
    desk.change_tree(&planned)?;
    Ok((planned.to, now))
}

/// Adds the heading of a station's section at the end of the outline.
fn head_section(book: &mut Book, snap: &Snapshot, id: &str) {
    head_copy(book, snap, id, "");
}

/// The same under `mark`, the line that marked the heading it is a copy of.
fn head_copy(book: &mut Book, snap: &Snapshot, id: &str, mark: &str) {
    if let Some(at) = snap.at(id) {
        let heading = outline::heading(&snap.nodes()[at]);
        book.text = vivarium_core::insert_block(&book.text, None, &format!("{mark}## {heading}"));
    }
}

/// The mark over block `index` of the outline, as a copy of that block has to say it.
fn mark_of(document: &Document, index: Option<usize>) -> String {
    index
        .and_then(|index| document.blocks().get(index))
        .map_or_else(String::new, |block| document.mark_above(&block.id))
}

fn finish(desk: &mut Desk<'_>, book: Book, id: Option<String>) -> Result<Done, EngineError> {
    let mut done = receipt(id);
    book.save(desk, &mut done)?;
    done.undoable.clear();
    Ok(done)
}

pub(super) fn add(desk: &mut Desk<'_>) -> Result<Done, EngineError> {
    let kind = desk.config.stations.clone();
    let id = add_node(desk, None, &kind)?;
    let mut book = Book::load(desk)?;
    let snap = snapshot(desk, &book.text);
    head_section(&mut book, &snap, &id);
    finish(desk, book, Some(id))
}

pub(super) fn edit(
    desk: &mut Desk<'_>,
    station: &str,
    (name, summary): (Option<&str>, Option<&str>),
    day: Option<&str>,
) -> Result<Done, EngineError> {
    if let Some(name) = name {
        rename(desk, station, &one_line(name))?;
    }
    let mut book = Book::load(desk)?;
    let id = station.to_owned();
    if name.is_some() {
        write_heading(desk, &mut book, &id);
    } else {
        ensure_section(desk, &mut book, &id);
    }
    if let Some(summary) = summary {
        write_summary(desk, &mut book, &id, &one_line(summary));
    }
    if let Some(day) = day.filter(|day| !day.is_empty()) {
        write_day(desk, &mut book, &id, day)?;
    }
    finish(desk, book, Some(id))
}

/// The station's own name in its file, when it says another one; an empty name takes it away.
fn rename(desk: &mut Desk<'_>, station: &str, name: &str) -> Result<(), EngineError> {
    let before = snapshot(desk, &Book::load(desk)?.text);
    let at = before
        .at(station)
        .ok_or_else(|| EngineError::NotFound(station.to_owned()))?;
    if before.nodes()[at].title.as_deref().unwrap_or_default() == name {
        return Ok(());
    }
    name_node(desk, station, Some(name).filter(|name| !name.is_empty()))
}

/// A section for the station, when the outline has none to write in.
fn ensure_section(desk: &Desk<'_>, book: &mut Book, id: &str) {
    let snap = snapshot(desk, &book.text);
    if snap.at(id).is_some_and(|at| snap.heading(at).is_none()) {
        head_section(book, &snap, id);
    }
}

/// The heading of the station's section saying its name, at the level it has.
fn write_heading(desk: &Desk<'_>, book: &mut Book, id: &str) {
    let snap = snapshot(desk, &book.text);
    let Some(at) = snap.at(id) else {
        return;
    };
    match snap.heading(at) {
        Some(index) => {
            let heading = outline::heading(&snap.nodes()[at]);
            if let Some(text) = reword_block(&book.text, index, &heading) {
                book.text = text;
            }
        }
        None => head_section(book, &snap, id),
    }
}

fn write_summary(desk: &Desk<'_>, book: &mut Book, id: &str, summary: &str) {
    let snap = snapshot(desk, &book.text);
    let Some(at) = snap.at(id) else {
        return;
    };
    let changed = match (snap.summary(at), summary.is_empty()) {
        (Some(index), true) => remove_block(&book.text, index),
        (Some(index), false) => reword_block(&book.text, index, summary),
        (None, false) => {
            let after = snap.when(at).or_else(|| snap.heading(at));
            Some(vivarium_core::insert_block(&book.text, after, summary))
        }
        (None, true) => None,
    };
    if let Some(text) = changed {
        book.text = text;
    }
}

/// The day a station starts: written where it is said already (the station's own file or the outline), else in the
/// outline's section.
fn write_day(desk: &mut Desk<'_>, book: &mut Book, id: &str, day: &str) -> Result<(), EngineError> {
    let said = parse_day(day)?;
    let bytes = desk.dir.read(Path::new(id))?;
    let source = String::from_utf8_lossy(&bytes).into_owned();
    if says_when(desk, split(&source).body) {
        return write_own_day(desk, id, (bytes, source), said);
    }
    let snap = snapshot(desk, &book.text);
    let Some(at) = snap.at(id) else {
        return Ok(());
    };
    let changed = match snap.when(at) {
        Some(index) => vivarium_core::replace_when(&book.text, index, desk.words, said)
            .ok_or_else(unsayable)?,
        None => {
            let word = desk.words.outline.when_word();
            let line = format!(
                "**{word}.** El {}.",
                vivarium_core::day_words(desk.words, said)
            );
            vivarium_core::insert_block(&book.text, snap.heading(at), &line)
        }
    };
    book.text = changed;
    Ok(())
}

/// A day that the «Cuándo.» there is cannot be rewritten to say: the author changes it in the Texto.
fn unsayable() -> EngineError {
    EngineError::Invalid("that day cannot be written where the date is said".to_owned())
}

fn write_own_day(
    desk: &mut Desk<'_>,
    id: &str,
    (bytes, source): (Vec<u8>, String),
    day: vivarium_core::Day,
) -> Result<(), EngineError> {
    let next = when_said(desk, &source, day).ok_or_else(unsayable)?;
    if next == source {
        return Ok(());
    }
    let change = Change {
        path: PathBuf::from(id),
        before: Some(bytes),
        after: Some(next.into_bytes()),
        permissions: None,
    };
    desk.write(&[change])?;
    Ok(())
}

/// A station's groups and units copied into a new one, empty, with the outline's words about them.
pub(super) fn duplicate(desk: &mut Desk<'_>, station: &str) -> Result<Done, EngineError> {
    let old = snapshot(desk, &Book::load(desk)?.text);
    let at = old
        .at(station)
        .ok_or_else(|| EngineError::NotFound(station.to_owned()))?;
    let kind = desk.config.stations.clone();
    let new = add_node(desk, None, &kind)?;
    name_node(desk, &new, old.nodes()[at].title.as_deref())?;
    let (new, copies) = copy_children(desk, &old, at, new)?;
    let mut book = Book::load(desk)?;
    let fresh = snapshot(desk, &book.text);
    let document = Document::parse(book.text.clone());
    head_copy(
        &mut book,
        &fresh,
        &new,
        &mark_of(&document, old.heading(at)),
    );
    // The words of the file: what the views show has no italics, links or line breaks.
    if let Some(index) = old.summary(at)
        && let Some(summary) = document.blocks().get(index)
    {
        let mark = mark_of(&document, Some(index));
        let told = format!("{mark}{}", document.text_of(summary));
        book.text = vivarium_core::insert_block(&book.text, None, &told);
    }
    copy_lines(&mut book, &old, &fresh, &copies);
    finish(desk, book, Some(new))
}

/// Each branch inside station `at` added inside `new`: which new one stands for which old one.
fn copy_children(
    desk: &mut Desk<'_>,
    old: &Snapshot,
    at: usize,
    mut station: String,
) -> Result<(String, Vec<(usize, String)>), EngineError> {
    let mut copies: Vec<(usize, String)> = Vec::new();
    for child in at + 1..old.nodes().len() {
        if old.station_of(child) != Some(at) {
            break;
        }
        let node = &old.nodes()[child];
        let slot = node
            .parent
            .and_then(|parent| copies.iter().position(|(from, _)| *from == parent));
        let parent = slot.map_or_else(|| station.clone(), |slot| copies[slot].1.clone());
        let (id, moved) = add_child(desk, &parent, &node.level.id)?;
        // The first branch inside a file turns it into a folder, so its identifier changes.
        if let Some(moved) = moved {
            match slot {
                Some(slot) => copies[slot].1 = moved,
                None => station = moved,
            }
        }
        if node.name.is_some() {
            name_node(desk, &id, node.name.as_deref())?;
        }
        copies.push((child, id));
    }
    Ok((station, copies))
}

fn copy_lines(book: &mut Book, old: &Snapshot, fresh: &Snapshot, copies: &[(usize, String)]) {
    let document = Document::parse(book.text.clone());
    for (from, id) in copies {
        let (Some((index, _)), Some(now)) = (old.line(*from), fresh.at(id)) else {
            continue;
        };
        let Some(block) = document.blocks().get(index) else {
            continue;
        };
        let line = document.text_of(block);
        let names = [(*from, fresh.code(now))].into_iter().collect();
        let written = renumber_references(line, &[0], &old.known, &names);
        let marked = format!("{}{written}", mark_of(&document, Some(index)));
        book.text = vivarium_core::insert_block(&book.text, None, &marked);
    }
}

/// The stations and units of a pasted scheme, with what each unit says in the outline.
pub(super) fn scheme(desk: &mut Desk<'_>, stations: &[SchemeStation]) -> Result<Done, EngineError> {
    let (station_kind, unit_kind) = (desk.config.stations.clone(), desk.config.unit.clone());
    let mut made = Vec::new();
    for station in stations {
        let id = add_node(desk, None, &station_kind)?;
        let name = one_line(&station.name);
        if !name.is_empty() {
            name_node(desk, &id, Some(&name))?;
        }
        // The first unit turns the station's file into a folder, so its identifier is read again.
        let mut parent = id;
        let mut units = Vec::new();
        for text in &station.units {
            let (unit, now) = add_child(desk, &parent, &unit_kind)?;
            parent = now.unwrap_or(parent);
            units.push((unit, one_line(text)));
        }
        made.push((parent, units));
    }
    write_scheme(desk, &made)
}

fn write_scheme(
    desk: &mut Desk<'_>,
    made: &[(String, Vec<(String, String)>)],
) -> Result<Done, EngineError> {
    let mut book = Book::load(desk)?;
    let snap = snapshot(desk, &book.text);
    for (station, units) in made {
        head_section(&mut book, &snap, station);
        for (unit, text) in units.iter().filter(|(_, text)| !text.is_empty()) {
            if let Some(at) = snap.at(unit) {
                let line = format!("**{}.** {text}", snap.code(at));
                book.text = vivarium_core::insert_block(&book.text, None, &line);
            }
        }
    }
    finish(desk, book, made.first().map(|(id, _)| id.clone()))
}

/// Deletes a station and takes out what the outline says about it, from one reading of the outline.
fn remove(desk: &mut Desk<'_>, station: &str) -> Result<Done, EngineError> {
    let book = Book::load(desk)?;
    let old = snapshot(desk, &book.text);
    let planned = deletion(desk.dir, desk.kit, station, desk.open())?;
    desk.change_tree(&planned)?;
    forget(desk, &old, station, book)
}

/// What the outline says about the branches a removal took is taken out, and what is left says its new numbers.
fn forget(
    desk: &mut Desk<'_>,
    old: &Snapshot,
    station: &str,
    mut book: Book,
) -> Result<Done, EngineError> {
    let after = snapshot(desk, &book.text);
    let Some(at) = old.at(station) else {
        return Ok(Done::default());
    };
    let gone: Vec<usize> = (at..old.nodes().len())
        .take_while(|&branch| old.station_of(branch) == Some(at))
        .collect();
    let mut blocks: Vec<usize> = gone
        .iter()
        .filter_map(|&branch| old.line(branch).map(|line| line.0))
        .collect();
    blocks.extend(
        [old.heading(at), old.summary(at), old.when(at)]
            .into_iter()
            .flatten(),
    );
    blocks.sort_unstable();
    blocks.dedup();
    let names = old.renamed(&after, &[]);
    let kept: Vec<usize> = old
        .referring()
        .into_iter()
        .filter(|index| !blocks.contains(index))
        .collect();
    book.text = renumber_references(&book.text, &kept, &old.known, &names);
    // From the end, so that a heading is looked at when what stood under it has gone. A list stays: it holds
    // what is said of others too.
    for index in blocks.into_iter().rev() {
        let left = match old.blocks.get(index).map(|block| &block.shape) {
            Some(Shape::Heading(_)) => remove_bare_heading(&book.text, index),
            Some(Shape::Paragraph) => remove_block(&book.text, index),
            _ => None,
        };
        if let Some(text) = left {
            book.text = text;
        }
    }
    finish(desk, book, None)
}

impl Engine {
    pub(super) fn outline_remove(
        &self,
        work_id: &str,
        station: &str,
    ) -> Result<OutlineReceipt, EngineError> {
        // A branch is only deleted once a version holds what it held.
        self.keep_copies_of(work_id, station)?;
        let receipt = self.at_desk(work_id, |desk| remove(desk, station))?;
        self.version(Moment::Now);
        Ok(receipt)
    }

    /// A thread of the kit's first line type, made when no root has its name, placed at its stations.
    pub(super) fn outline_thread(
        &self,
        work_id: &str,
        name: &str,
        marks: &[ThreadAt],
    ) -> Result<OutlineReceipt, EngineError> {
        let name = one_line(name).replace('*', "");
        self.thread_root(work_id, &name)?;
        self.at_desk(work_id, |desk| place_thread(desk, &name, marks))
    }

    fn thread_root(&self, work_id: &str, name: &str) -> Result<(), EngineError> {
        let work = self.work(work_id)?;
        let kit = self.work_kit(&work).into_owned();
        let config = kit::outline(&kit, kit::work_form(&work).as_deref());
        let kind = config
            .and_then(|config| config.line_types.first().cloned())
            .ok_or_else(|| EngineError::Invalid("the work's kit has no threads".to_owned()))?;
        let catalogue = roots::catalogue(&work, &root_types_of(&work))?;
        if catalogue.roots.iter().any(|root| root.name == name) {
            return Ok(());
        }
        self.create_root(work_id, &kind, name, None).map(drop)
    }
}

fn place_thread(desk: &mut Desk<'_>, name: &str, marks: &[ThreadAt]) -> Result<Done, EngineError> {
    let mut book = Book::load(desk)?;
    let snap = snapshot(desk, &book.text);
    let said: Vec<(String, u8)> = marks
        .iter()
        .filter_map(|mark| Some((snap.code(snap.at(&mark.station)?), mark.strength)))
        .collect();
    book.text = write_thread(&book.text, &snap.blocks, desk.words, name, &said)
        .ok_or_else(|| EngineError::Invalid("the work's kit has no threads".to_owned()))?;
    finish(desk, book, None)
}
