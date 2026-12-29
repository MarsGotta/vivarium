//! The changes to a station (an episode) and the ones that add several branches: a new one, its name, what it tells and
//! when it starts, a copy of its scheme, a pasted scheme, its removal and a thread placed along the work.

use std::path::{Path, PathBuf};

use vivarium_core::{
    remove_block, renumber_references, set_paragraph, split, when_line, write_thread,
};

use super::book::{Book, snapshot};
use super::units::{one_line, parse_day, when_said};
use super::{Desk, Done};
use crate::Engine;
use crate::error::EngineError;
use crate::outline_view::{OutlineReceipt, SchemeStation, Snapshot, ThreadAt};
use crate::store::Change;

/// The word the engine reads a station's day after.
const WHEN: &str = "**Cuándo.** El";

fn add_node(desk: &mut Desk<'_>, parent: Option<&str>, kind: &str) -> Result<String, EngineError> {
    let nodes = crate::tree::scan_open(desk.dir, desk.kit);
    let (id, _) =
        crate::tree::add_branch(desk.store, desk.work, &nodes, parent, Some(kind), desk.kit)?;
    Ok(id)
}

fn name_node(desk: &mut Desk<'_>, id: &str, name: Option<&str>) -> Result<(), EngineError> {
    let open = desk
        .open
        .as_ref()
        .map(|(id, hash)| (id.as_str(), hash.as_str()));
    crate::tree::rename(desk.store, desk.dir, desk.kit, id, name, open)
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
    let nodes = crate::tree::scan_open(desk.dir, desk.kit);
    crate::tree::add_branch(
        desk.store,
        desk.work,
        &nodes,
        Some(parent),
        Some(kind),
        desk.kit,
    )
}

/// Adds the heading of a station's section at the end of the outline.
fn head_section(book: &mut Book, snap: &Snapshot, id: &str) {
    if let Some(at) = snap.at(id) {
        let heading = crate::outline_view::heading(&snap.nodes()[at]);
        book.text = vivarium_core::insert_block(&book.text, None, &format!("## {heading}"));
    }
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
    let mut done = receipt(Some(id.clone()));
    if let Some(day) = day.filter(|day| !day.is_empty()) {
        write_day(desk, &mut book, &id, day, &mut done)?;
    }
    book.save(desk, &mut done)?;
    done.undoable.clear();
    done.wrote.push(id);
    Ok(done)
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
    let heading = crate::outline_view::heading(&snap.nodes()[at]);
    match snap.heading(at) {
        Some(index) => {
            let level = snap.blocks.get(index).map_or(2, |block| match block.shape {
                vivarium_core::Shape::Heading(level) => level,
                _ => 2,
            });
            let line = format!("{} {heading}", "#".repeat(usize::from(level)));
            if let Some(text) = set_paragraph(&book.text, index, &line) {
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
        (Some(index), false) => {
            let said = snap
                .blocks
                .get(index)
                .map_or("", |block| block.text.as_str());
            (said != summary)
                .then(|| set_paragraph(&book.text, index, summary))
                .flatten()
        }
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
fn write_day(
    desk: &mut Desk<'_>,
    book: &mut Book,
    id: &str,
    day: &str,
    done: &mut Done,
) -> Result<(), EngineError> {
    let said = parse_day(day)?;
    let bytes = desk.dir.read(Path::new(id))?;
    let source = String::from_utf8_lossy(&bytes).into_owned();
    if when_line(split(&source).body).is_some() {
        return write_own_day(desk, id, (bytes, source), said, done);
    }
    let snap = snapshot(desk, &book.text);
    let Some(at) = snap.at(id) else {
        return Ok(());
    };
    let changed = match snap.when(at) {
        Some(index) => vivarium_core::replace_when(&book.text, index, desk.words, said)
            .ok_or_else(unsayable)?,
        None => {
            let line = format!("{WHEN} {}.", vivarium_core::day_words(desk.words, said));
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
    done: &mut Done,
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
    desk.store
        .reorder(desk.dir, &[change])
        .map_err(crate::engine::refused)?;
    done.wrote.push(id.to_owned());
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
    head_section(&mut book, &fresh, &new);
    if let Some(summary) = old.summary(at).and_then(|index| old.blocks.get(index)) {
        book.text = vivarium_core::insert_block(&book.text, None, &summary.text);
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
    let source = book.text.clone();
    let document = vivarium_core::Document::parse(source.clone());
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
        book.text = vivarium_core::insert_block(&book.text, None, &written);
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

/// What the outline says about the branches a removal took is taken out, and what is left says its new numbers.
pub(super) fn forget(
    desk: &mut Desk<'_>,
    old: &Snapshot,
    station: &str,
) -> Result<Done, EngineError> {
    let mut book = Book::load(desk)?;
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
    for index in blocks.into_iter().rev() {
        if let Some(text) = remove_block(&book.text, index) {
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
        let mut old = None;
        self.at_desk(work_id, |desk| {
            old = Some(snapshot(desk, &Book::load(desk)?.text));
            Ok(Done::default())
        })?;
        self.delete_branch(work_id, station)?;
        let old = old.ok_or_else(|| EngineError::NotFound(station.to_owned()))?;
        self.at_desk(work_id, |desk| forget(desk, &old, station))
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
        let config = crate::kit::outline(&kit, crate::kit::work_form(&work).as_deref());
        let kind = config
            .and_then(|config| config.line_types.first().cloned())
            .ok_or_else(|| EngineError::Invalid("the work's kit has no threads".to_owned()))?;
        let catalogue = crate::roots::catalogue(&work, &self.root_types_for(&work))?;
        if catalogue.roots.iter().any(|root| root.name == name) {
            return Ok(());
        }
        self.create_root(work_id, &kind, name, &self.today(), None)
            .map(drop)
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
