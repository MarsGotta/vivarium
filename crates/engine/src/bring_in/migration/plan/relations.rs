//! Which names are characters the folder knows, and so which files and sections that list them are about
//! those characters together and are not a person.

use std::collections::BTreeSet;

use vivarium_core::{Kit, Section, Span, sections};

use super::bible::{
    BibleItem, Said, character_name, is_document_section, is_knowledge_section, trimmed,
};
use super::graph::graph_notes;
use crate::bring_in::migration::record::Record;
use crate::bring_in::migration::scan::{Found, Scan};
use crate::bring_in::migration::view::BibleKind;

/// The names the characters of the folder answer to, each one lower case: what the bible and the notes of
/// its graph call them, and what their labels add.
pub(super) fn known_characters(
    scan: &Scan,
    record: &Record,
    kit: &Kit,
    items: &[BibleItem],
) -> Vec<Vec<String>> {
    let mut known: Vec<Vec<String>> = items
        .iter()
        .filter(|item| item.kind == BibleKind::Character && list_names(&item.title).len() < 2)
        .map(|item| {
            std::iter::once(character_name(item, record))
                .chain(item.aliases.iter().cloned())
                .map(|name| name.to_lowercase())
                .collect()
        })
        .collect();
    known.extend(
        graph_notes(scan, record, kit)
            .iter()
            .filter(|note| note.kind == BibleKind::Character)
            .map(|note| {
                std::iter::once(note.title.clone())
                    .chain(note.aliases.clone())
                    .map(|name| name.to_lowercase())
                    .collect()
            }),
    );
    // The same person in the bible and in a note of the graph is one character.
    let mut merged: Vec<Vec<String>> = Vec::new();
    for names in known {
        match merged
            .iter_mut()
            .find(|held| held.iter().any(|name| names.contains(name)))
        {
            Some(held) => held.extend(names),
            None => merged.push(names),
        }
    }
    merged
}

/// Whether a name stands for exactly one of the characters: it is one of the names of that character,
/// or the first name of it and of no other.
pub(crate) fn one_character(name: &str, known: &[Vec<String>]) -> Option<usize> {
    let name = name.trim().to_lowercase();
    let exact: Vec<usize> = (0..known.len())
        .filter(|&n| known[n].contains(&name))
        .collect();
    if let [one] = exact.as_slice() {
        return Some(*one);
    }
    if !exact.is_empty() {
        return None;
    }
    let first: Vec<usize> = (0..known.len())
        .filter(|&n| {
            known[n]
                .iter()
                .any(|full| full.split_whitespace().next() == Some(name.as_str()))
        })
        .collect();
    match first.as_slice() {
        [one] => Some(*one),
        _ => None,
    }
}

/// The names a text lists: separated by commas, semicolons, « y » or « e ». One name is a list of one.
pub(crate) fn list_names(text: &str) -> Vec<String> {
    text.split([',', ';'])
        .flat_map(|part| part.split(" y "))
        .flat_map(|part| part.split(" e "))
        .map(|name| name.split_whitespace().collect::<Vec<_>>().join(" "))
        .filter(|name| !name.is_empty())
        .collect()
}

/// What a name that lists characters stands for.
pub(crate) enum Listed {
    /// Exactly two known characters, each named as written.
    Pair(String, String),
    /// Several names, at least two of them known characters.
    Group,
}

/// What a list of names stands for when it names known characters: the relationship between two, or a
/// group. `None` when it is one name, or names fewer than two characters the folder knows.
pub(crate) fn listed_characters(name: &str, known: &[Vec<String>]) -> Option<Listed> {
    let parts = list_names(name);
    if parts.len() < 2 {
        return None;
    }
    let found: Vec<Option<usize>> = parts
        .iter()
        .map(|part| one_character(part, known))
        .collect();
    let people: BTreeSet<usize> = found.iter().flatten().copied().collect();
    if people.len() < 2 {
        return None;
    }
    match (parts.as_slice(), found.as_slice()) {
        ([first, second], [Some(a), Some(b)]) if a != b => {
            Some(Listed::Pair(first.clone(), second.clone()))
        }
        _ => Some(Listed::Group),
    }
}

/// A profile or a section named «A y B» whose two names are known characters is the relationship between
/// them, unless the author or a label said otherwise.
pub(super) fn guess_pair(item: &mut BibleItem, record: &Record, known: &[Vec<String>]) {
    if item.kind != BibleKind::Character
        || item.said != Said::Default
        || item.row.is_some()
        || record.kind(&item.id).is_some()
    {
        return;
    }
    if let Some(Listed::Pair(a, b)) = listed_characters(&item.title, known) {
        item.kind = BibleKind::Relationship;
        item.between = vec![a, b];
        item.said = Said::Guess;
    }
}

/// A row of a table the author marked as characters, or a section, that lists known characters is not a
/// person: two of them are the relationship between them (linked to the one that is already there), more
/// are not a person either, and the text stays in the file that is archived whole.
pub(super) fn name_listed(item: &mut BibleItem, record: &Record, known: &[Vec<String>]) {
    if item.kind != BibleKind::Character || record.kind(&item.id).is_some() {
        return;
    }
    match listed_characters(&item.title, known) {
        Some(Listed::Pair(a, b)) => {
            item.kind = BibleKind::Relationship;
            item.between = vec![a, b];
            item.said = Said::Listed;
        }
        Some(Listed::Group) => {
            item.kind = if item.row.is_some() {
                BibleKind::Archive
            } else {
                BibleKind::Reference
            };
            item.said = Said::Listed;
        }
        None => {}
    }
}

/// The sections, below its level-two headings, of a file of relationships that name known characters, each one the relationship between
/// two of them, or a reference when there are more. A file with such sections is a cast from now on: its
/// sections become roots and the file is archived whole.
pub(super) fn relation_sections(
    scan: &Scan,
    record: &Record,
    kit: &Kit,
    items: &mut [BibleItem],
    known: &[Vec<String>],
) -> Vec<BibleItem> {
    let mut made = Vec::new();
    for item in items.iter_mut() {
        let Some(found) = scan.find(&item.file) else {
            continue;
        };
        if item.section || item.kind != BibleKind::Relationship || item.makes_its_own() {
            continue;
        }
        let text = found.text.as_deref().unwrap_or_default();
        let all = sections(text, 0);
        // A file that keeps a relationship under each of its own level-two headings is the kind the author's
        // list of relationships is proposed from. One with pairs below its level-two headings is structured:
        // every section of it that says something becomes a root.
        let structured = all.iter().any(|section| {
            section.depth >= 3 && listed_characters(&section.title, known).is_some()
        });
        if !structured {
            continue;
        }
        let made_here: Vec<BibleItem> = all
            .iter()
            .enumerate()
            .filter(|(_, section)| section.depth >= 2)
            .filter(|(_, section)| !is_knowledge_section(&section.title, kit))
            .filter(|(_, section)| !is_document_section(&section.title, kit))
            .filter_map(|(n, section)| listed_section(found, n, &all, section, record, known))
            .collect();
        if !made_here.is_empty() {
            item.kind = BibleKind::Cast;
            made.extend(made_here);
        }
    }
    made
}

/// What a section is: the relationship between two known characters, or else a reference. A section whose own
/// text says nothing, because it only holds other sections, makes nothing.
fn listed_section(
    found: &Found,
    n: usize,
    all: &[Section],
    section: &Section,
    record: &Record,
    known: &[Vec<String>],
) -> Option<BibleItem> {
    let text = found.text.as_deref().unwrap_or_default();
    let own = own_body(section, all);
    if text[own.0..own.1].trim().is_empty() {
        return None;
    }
    let id = format!("bible:{}#{n}", found.rel);
    let (kind, between) = match listed_characters(&section.title, known) {
        Some(Listed::Pair(first, second)) => (BibleKind::Relationship, vec![first, second]),
        _ => (BibleKind::Reference, Vec::new()),
    };
    Some(BibleItem {
        kind: record.kind(&id).unwrap_or(kind),
        id,
        file: found.rel.clone(),
        title: section.title.clone(),
        body: Some(trimmed(text, own)),
        section: true,
        between,
        know: Vec::new(),
        not_know: Vec::new(),
        aliases: Vec::new(),
        bonds: Vec::new(),
        row: None,
        said: Said::Listed,
        root: None,
        fallback: None,
    })
}

/// What a section says itself: its text up to the first section inside it.
fn own_body(section: &Section, all: &[Section]) -> Span {
    let end = all
        .iter()
        .filter(|inner| inner.depth > section.depth && inner.heading.0 >= section.body.0)
        .filter(|inner| inner.heading.1 <= section.body.1)
        .map(|inner| inner.heading.0)
        .min()
        .unwrap_or(section.body.1);
    (section.body.0, end)
}
