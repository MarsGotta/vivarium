//! What the typed notes of a generated graph become: a root for each, or another name of one already
//! planned.

use std::collections::{BTreeMap, BTreeSet};

use vivarium_core::relative;

use super::{Named, Planner, left};
use crate::bring_in::migration::plan::{self, accepted};
use crate::bring_in::migration::units::{Make, RootBody, Unit, Write};
use crate::bring_in::migration::view::{BibleKind, GroupKind};
use crate::kit;

/// What a note of the graph says: its line of description and the whole of its text.
fn graph_body(note: &plan::GraphNote) -> RootBody {
    if note.description.trim().is_empty() {
        RootBody::AfterHeading
    } else {
        RootBody::Described {
            description: note.description.clone(),
        }
    }
}

/// The root type a note of a graph becomes, by the kind the author chose for it.
fn root_of(kind: BibleKind) -> &'static str {
    match kind {
        BibleKind::Character => "Character",
        BibleKind::Place => "Place",
        BibleKind::Object => "Object",
        BibleKind::Relationship => "Relationship",
        _ => "Reference",
    }
}

impl Planner<'_> {
    /// The notes of a generated graph, each one a root of the type the author chose for its kind.
    pub(super) fn graph(&mut self) {
        let notes = plan::graph_notes(self.scan, self.record, self.kit);
        let accepted_all = accepted(self.record, GroupKind::Graph);
        let mut by_note: BTreeMap<String, String> = BTreeMap::new();
        let ordered = notes
            .iter()
            .filter(|note| note.kind == BibleKind::Character)
            .chain(
                notes
                    .iter()
                    .filter(|note| note.kind != BibleKind::Character),
            );
        for note in ordered {
            if !accepted_all {
                self.by_hand.push(left(&note.rel));
            } else if note.kind == BibleKind::Archive {
                self.archive_as_it_is(&note.rel);
            } else {
                self.graph_note(note, &mut by_note);
            }
        }
    }

    /// One note of a graph: a root, or another name of a root already made.
    fn graph_note(&mut self, note: &plan::GraphNote, by_note: &mut BTreeMap<String, String>) {
        let moves = vec![self.sp(&note.rel)];
        let label = format!("Notas · {}", note.title);
        if note.kind == BibleKind::Character {
            let names: Vec<String> = std::iter::once(note.title.clone())
                .chain(note.aliases.iter().cloned())
                .collect();
            if let Some(known) = self.same_character(&names) {
                let write = self.character_part(note);
                self.fold_into(known, write, &names);
                by_note.insert(note.rel.clone(), self.characters[known].target.clone());
                return self.archived_only(label, moves);
            }
        }
        let write = self.note_root(note, by_note);
        self.units.push(Unit {
            to: Vec::new(),
            label,
            moves,
            writes: vec![write],
        });
    }

    /// What a note of the graph says of a character, as a root that is folded into another one.
    fn character_part(&self, note: &plan::GraphNote) -> Write {
        Write {
            target: String::new(),
            make: Make::Root {
                kind: "Character".to_owned(),
                folder: String::new(),
                title: note.title.clone(),
                source: self.sp(&note.rel),
                aliases: note.aliases.clone(),
                lines: Vec::new(),
                body: graph_body(note),
                more: Vec::new(),
                bonds: note.bonds.clone(),
                kit: self.kit.id.clone(),
            },
        }
    }

    /// Whether a note of the graph is the arc of one character: the kit has an Arc type, the note is typed
    /// as an arc or sits among the arcs, and its title names exactly one character. An overview that names
    /// nobody, or several, stays a reference.
    fn is_arc(&self, note: &plan::GraphNote) -> bool {
        let declared = kit::kit_data(&self.kit.id)
            .is_some_and(|data| data.root_types.iter().any(|kind| kind.id == "Arc"));
        if !declared || !note.arc || note.kind != BibleKind::Reference {
            return false;
        }
        let named: BTreeSet<&str> = note
            .title
            .split(|c: char| !c.is_alphanumeric())
            .filter(|word| !word.is_empty())
            .filter_map(|word| self.character_named(word))
            .collect();
        named.len() == 1
    }

    /// The root a note of a graph becomes, with the names it answers to; a character is remembered.
    fn note_root(
        &mut self,
        note: &plan::GraphNote,
        by_note: &mut BTreeMap<String, String>,
    ) -> Write {
        let wanted = if self.is_arc(note) {
            "Arc"
        } else {
            root_of(note.kind)
        };
        let (kind, lines) = self.graph_lines(wanted, note, by_note);
        let (target, mut write) = self.root_write(&kind, &note.title, &note.rel, graph_body(note));
        if let Make::Root {
            aliases,
            lines: made,
            bonds,
            ..
        } = &mut write.make
        {
            aliases.extend(note.aliases.clone());
            made.extend(lines);
            bonds.extend(note.bonds.clone());
        }
        if kind == "Character" {
            by_note.insert(note.rel.clone(), target.clone());
            self.characters.push(Named {
                names: std::iter::once(note.title.to_lowercase())
                    .chain(note.aliases.iter().map(|alias| alias.to_lowercase()))
                    .collect(),
                target,
                at: Some((self.units.len(), 0)),
            });
        }
        write
    }

    /// A relationship of a graph is between the two characters its note links to; a note that does not
    /// link to exactly two becomes a reference.
    fn graph_lines(
        &self,
        kind: &str,
        note: &plan::GraphNote,
        by_note: &BTreeMap<String, String>,
    ) -> (String, Vec<String>) {
        if kind != "Relationship" {
            return (kind.to_owned(), Vec::new());
        }
        let mut members: Vec<&String> = note
            .links
            .iter()
            .filter_map(|link| by_note.get(link))
            .collect();
        members.dedup();
        let distinct: BTreeSet<&String> = members.iter().copied().collect();
        if distinct.len() != 2 {
            return ("Reference".to_owned(), Vec::new());
        }
        let folder = format!("roots/{}", self.root_folder("Relationship"));
        let lines = distinct
            .iter()
            .map(|target| format!("  - {}", relative(&folder, target)))
            .collect::<Vec<_>>()
            .join("\n");
        (
            kind.to_owned(),
            vec![format!("x-vivarium-between:\n{lines}")],
        )
    }
}
