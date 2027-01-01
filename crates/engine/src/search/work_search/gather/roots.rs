//! The roots, by name, and the notebook, whose older decisions are roots too.

use std::path::Path;

use vivarium_core::{RootHeader, split};

use super::{Doc, Gathered, Parsed, Passage, Reading, block_passages, said_name};
use crate::kit::DecisionsConfig;
use crate::kit::payload::RootType;
use crate::notebook::{self, NotebookEntry};
use crate::roots::{self, OpenRoot, Said, Searched};
use crate::search::work_search::Unread;
use crate::search::work_search::types::{SearchArea, SearchGroup, SearchPlace, SearchSpot};

pub(super) fn read(reading: &Reading<'_>, gathered: &mut Gathered) {
    let (files, unread) = roots::search_files(&reading.work, reading.types);
    for id in unread {
        let name = said_name(&reading.work, Path::new(&id));
        gathered.missed(SearchArea::Roots, &id, name);
    }
    let mut found = Vec::new();
    let mut entries = entry_files(reading, gathered);
    for root in &files {
        match reading.notebook.as_ref() {
            Some(keys) if is_decision(root, keys) => {
                entries.extend(entry(keys, "decision", root.id(), root.source(), true))
            }
            _ => found.extend(doc(reading.types, root)),
        }
    }
    found.sort_by_cached_key(name_order);
    gathered.docs.extend(found);
    add_entries(reading, gathered, entries);
}

fn name_order(doc: &Doc) -> (String, String) {
    match &doc.place {
        SearchPlace::Roots { name, root_id, .. } => (name.to_lowercase(), root_id.clone()),
        _ => Default::default(),
    }
}

fn is_decision(root: &OpenRoot, keys: &DecisionsConfig) -> bool {
    RootHeader::read(&roots::seen(split(root.source()).front))
        .is_some_and(|header| header.text("type") == Some(keys.decision_type.as_str()))
}

/// A root, unless it is obsolete or of a type that is the notebook's.
fn doc(types: &[RootType], root: &OpenRoot) -> Option<Doc> {
    let searched = root.searched(types, None);
    let kind = types
        .iter()
        .find(|kind| kind.id == searched.summary.type_id);
    if searched.summary.deprecated || kind.is_some_and(|kind| kind.notebook) {
        return None;
    }
    let type_id = searched.summary.type_id.clone();
    let group = SearchGroup {
        id: type_id.clone(),
        label: kind.map_or_else(|| type_id.clone(), |kind| kind.plural.clone()),
        title: None,
        count: 0,
    };
    Some(Doc {
        passages: root_passages(&searched).into(),
        place: SearchPlace::Roots {
            root_id: searched.summary.id,
            name: searched.summary.name,
            type_label: kind.map_or_else(|| type_id.clone(), |kind| kind.label.clone()),
            type_id,
            status: searched.status,
        },
        group: Some(group),
    })
}

fn root_passages(searched: &Searched<'_>) -> Vec<Passage> {
    let summary = &searched.summary;
    let mut passages = vec![Passage::head(SearchSpot::Name, summary.name.clone())];
    passages.extend(
        summary
            .aliases
            .iter()
            .map(|alias| Passage::head(SearchSpot::Alias, alias.clone())),
    );
    passages.extend(searched.fields.iter().map(field_passage));
    let body = searched.document.source().to_owned();
    passages.extend(block_passages(body, false));
    passages
}

/// Words of the card, under its label and whom they are about.
fn field_passage(said: &Said) -> Passage {
    let labels = [said.label.as_deref(), said.about.as_deref()];
    let label: Vec<&str> = labels.into_iter().flatten().collect();
    let spot = SearchSpot::Field {
        key: said.key.clone(),
        label: (!label.is_empty()).then(|| label.join(" · ")),
    };
    Passage::new(spot, said.text.clone())
}

/// The entries the notebook keeps as files of its own.
fn entry_files(reading: &Reading<'_>, gathered: &mut Gathered) -> Vec<(NotebookEntry, Parsed)> {
    let Some(keys) = reading.notebook.as_ref() else {
        return Vec::new();
    };
    let mut found = Vec::new();
    for (kind, path) in notebook::listed(&reading.work, keys) {
        let id = path.to_string_lossy().into_owned();
        let mut read = None;
        let parsed = reading.memory.parsed(&reading.work, &path, |source| {
            let (entry, parsed) = entry(keys, &kind, &id, source, false)?;
            read = Some(entry);
            Some(parsed)
        });
        match parsed {
            // What was kept from an earlier reading says the place, but the order needs the entry.
            Ok(parsed) => found.extend(
                read.or_else(|| reread(reading, keys, &kind, &id))
                    .map(|entry| (entry, parsed)),
            ),
            Err(Unread::Unreadable) => {
                gathered.missed(SearchArea::Notebook, &id, said_name(&reading.work, &path));
            }
            Err(Unread::Absent) => {}
        }
    }
    found
}

fn reread(
    reading: &Reading<'_>,
    keys: &DecisionsConfig,
    kind: &str,
    id: &str,
) -> Option<NotebookEntry> {
    let source = String::from_utf8(reading.work.read(Path::new(id)).ok()?).ok()?;
    notebook::entry_of(keys, kind, id, &source, false)
}

/// An entry and the passages it says: its title, what its header holds and its text.
fn entry(
    keys: &DecisionsConfig,
    kind: &str,
    id: &str,
    source: &str,
    legacy: bool,
) -> Option<(NotebookEntry, Parsed)> {
    let entry = notebook::entry_of(keys, kind, id, source, legacy)?;
    // The first sentence of a note with no title is found where it is written, once.
    let title = (!entry.untitled).then(|| Passage::head(SearchSpot::Title, entry.title.clone()));
    let mut passages: Vec<Passage> = title.into_iter().collect();
    let fields = [
        ("decision", &entry.decision),
        ("replaces", &entry.replaces),
        ("before", &entry.before),
        ("after", &entry.after),
    ];
    passages.extend(fields.into_iter().filter_map(|(key, value)| {
        let spot = SearchSpot::Field {
            key: key.to_owned(),
            label: None,
        };
        Some(Passage::new(spot, value.clone()?))
    }));
    let talk = entry.conversation.is_some();
    let written = block_passages(source.to_owned(), false).into_iter();
    passages.extend(written.filter(|one| !(talk && vivarium_core::opens_message(one.text.text()))));
    Some((entry, Parsed::of(None, passages)))
}

/// The entries in the order the notebook lists them: by kind, then newest first.
fn add_entries(
    reading: &Reading<'_>,
    gathered: &mut Gathered,
    mut entries: Vec<(NotebookEntry, Parsed)>,
) {
    let Some(keys) = reading.notebook.as_ref() else {
        return;
    };
    for kind in keys.kinds() {
        let (mut of_kind, rest): (Vec<_>, Vec<_>) = entries
            .into_iter()
            .partition(|(entry, _)| entry.kind == kind.id);
        entries = rest;
        let mut sorted: Vec<NotebookEntry> =
            of_kind.iter().map(|(entry, _)| entry.clone()).collect();
        notebook::newest_first(&mut sorted);
        for entry in sorted {
            let Some(at) = of_kind.iter().position(|(one, _)| one.id == entry.id) else {
                continue;
            };
            let (_, parsed) = of_kind.swap_remove(at);
            gathered.add(place(entry, &kind), parsed);
        }
    }
}

fn place(entry: NotebookEntry, kind: &notebook::KindDef) -> SearchPlace {
    SearchPlace::Notebook {
        entry_id: entry.id,
        entry_kind: entry.kind,
        kind_label: kind.label.clone(),
        title: entry.title,
        date: entry.date,
        state: entry.state,
        retired: entry.retired,
        in_roots: kind.in_roots,
    }
}
