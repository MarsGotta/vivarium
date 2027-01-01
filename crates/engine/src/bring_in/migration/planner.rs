//! The conversion as it is planned: what each file of the folder becomes, from the groups the author
//! accepted, in the order one source needs what another left.

mod bible;
mod bonds;
mod distribution;
mod folding;
mod graph;
mod knowledge;
mod leftovers;
mod manuscript;
mod notebook;
mod proposed;
pub(super) mod voice;

use std::collections::BTreeSet;
use std::path::Path;

use knowledge::KnowledgeCell;
use vivarium_core::{Kit, index_file, slug};

use super::links::{collect_markdown, relinks};
use super::record::Record;
use super::scan::{Role, Scan};
use super::units::{Built, Make, RootBody, Unit, Write, archive_index, assign_destinations};
use super::view::{GroupKind, HandFile, HandReason};
use super::{conflicts, plan};

struct Names(BTreeSet<String>);

impl Names {
    fn unique(&mut self, path: String) -> String {
        if self.0.insert(path.clone()) {
            return path;
        }
        let (stem, ext) = path.rsplit_once('.').unwrap_or((&path, "md"));
        (2..)
            .map(|n| format!("{stem}-{n}.{ext}"))
            .find(|candidate| self.0.insert(candidate.clone()))
            .unwrap_or(path)
    }
}

/// A character root already planned: the names it answers to and where it goes.
struct Named {
    names: Vec<String>,
    target: String,
    /// Where its write is among the units.
    at: Option<(usize, usize)>,
}

/// The conversion as it is planned, one kind of file at a time.
struct Planner<'a> {
    space: &'a Path,
    folder: &'a str,
    scan: &'a Scan,
    record: &'a Record,
    kit: &'a Kit,
    taken: Names,
    units: Vec<Unit>,
    by_hand: Vec<HandFile>,
    drafts: u32,
    characters: Vec<Named>,
    parts: Vec<(String, String)>,
    /// Relationships and secrets that say who they are about by name, to be linked once every
    /// character has its root.
    pending: Vec<Pending>,
    /// The relationships a rule of the names made, with the two roots each is between.
    guessed: Vec<(Pending, BTreeSet<String>)>,
    /// The relationships the AI proposed, with the two roots each is between and where its root goes.
    proposed_between: Vec<(BTreeSet<String>, String)>,
    /// The links the author declared to a name that no root answers to.
    unresolved: Vec<String>,
}

/// A root that names characters, and is linked to their roots once they are all planned.
struct Pending {
    /// Where its write is among the units.
    at: (usize, usize),
    /// `Relationship` or `Secret`.
    kind: &'static str,
    /// The two names a relationship is between.
    between: Vec<String>,
    /// Who knows a secret and who does not.
    know: Vec<String>,
    not_know: Vec<String>,
    /// What the cells of a table of «who knows what» say, for a secret made of one of its rows.
    cells: Vec<KnowledgeCell>,
    /// The root's name, for the root it falls back to when its characters are not found.
    name: String,
    /// Whether only a rule of the names, and no label, says it.
    guessed: bool,
}

impl Planner<'_> {
    /// A path inside the folder, relative to the space.
    fn sp(&self, rel: &str) -> String {
        format!("{}/{rel}", self.folder)
    }

    /// The folder a type of root is kept in, under `roots/`.
    fn root_folder(&self, kind: &str) -> String {
        self.kit
            .bring_in
            .root_folder(kind)
            .map_or_else(|| slug(kind), str::to_owned)
    }

    fn root_write(
        &mut self,
        kind: &str,
        name: &str,
        source: &str,
        body: RootBody,
    ) -> (String, Write) {
        let folder = self.root_folder(kind);
        let target = self
            .taken
            .unique(format!("roots/{folder}/{}.md", slug(name)));
        let write = Write {
            target: self.sp(&target),
            make: Make::Root {
                kind: kind.to_owned(),
                folder,
                title: name.to_owned(),
                source: self.sp(source),
                aliases: Vec::new(),
                lines: Vec::new(),
                body,
                more: Vec::new(),
                bonds: Vec::new(),
                kit: self.kit.id.clone(),
            },
        };
        (target, write)
    }

    /// A note whose root is already made, or that is only a map to one: its original is archived and nothing
    /// takes its place.
    fn archived_only(&mut self, label: String, moves: Vec<String>) {
        self.units.push(Unit {
            to: Vec::new(),
            label,
            moves,
            writes: Vec::new(),
        });
    }

    /// The roots of the characters some names stand for; a name nobody answers to is left out.
    fn roots_named(&self, names: &[String]) -> BTreeSet<String> {
        names
            .iter()
            .filter_map(|name| self.character_named(name).map(str::to_owned))
            .collect()
    }

    /// The root a name stands for among the characters planned so far: the one whose full name or
    /// another name it is, or else the only one whose first name it is.
    fn character_named(&self, name: &str) -> Option<&str> {
        let name = name.trim().to_lowercase();
        let by = |same: &dyn Fn(&str) -> bool| -> Vec<&str> {
            let found: BTreeSet<&str> = self
                .characters
                .iter()
                .filter(|named| named.names.iter().any(|full| same(full)))
                .map(|named| named.target.as_str())
                .collect();
            found.into_iter().collect()
        };
        let exact = by(&|full| full == name);
        if let [one] = exact.as_slice() {
            return Some(one);
        }
        if !exact.is_empty() {
            return None;
        }
        match by(&|full| full.split_whitespace().next() == Some(name.as_str()))[..] {
            [one] => Some(one),
            _ => None,
        }
    }

    /// The file goes to the archive as it is, and the report says so.
    fn archive_as_it_is(&mut self, rel: &str) {
        self.units.push(Unit {
            to: Vec::new(),
            label: "Sin reconocer".to_owned(),
            moves: vec![self.sp(rel)],
            writes: Vec::new(),
        });
        self.by_hand.push(HandFile {
            path: rel.to_owned(),
            reason: HandReason::Archived,
        });
    }

    /// The files of hers that stay where they are and point at something the conversion moves: their links
    /// follow it, and nothing else of them changes.
    fn relink_beside(&mut self) {
        let mut files = Vec::new();
        collect_markdown(self.space, "", self.folder, &mut files);
        let made = relinks(self.space, self.folder, &files, &self.units);
        self.units.extend(made);
    }
}

impl<'a> Planner<'a> {
    fn new(
        space: &'a Path,
        folder: &'a str,
        scan: &'a Scan,
        record: &'a Record,
        kit: &'a Kit,
    ) -> Self {
        Planner {
            space,
            folder,
            scan,
            record,
            kit,
            taken: Names(BTreeSet::new()),
            units: Vec::new(),
            by_hand: Vec::new(),
            drafts: 0,
            characters: Vec::new(),
            parts: Vec::new(),
            pending: Vec::new(),
            guessed: Vec::new(),
            proposed_between: Vec::new(),
            unresolved: Vec::new(),
        }
    }
}

/// Plans the conversion of the folder from the groups the author accepted.
pub(crate) fn build(space: &Path, folder: &str, scan: &Scan, record: &Record, kit: &Kit) -> Built {
    let mut planner = Planner::new(space, folder, scan, record, kit);
    planner.bible();
    planner.graph();
    planner.link_pending();
    let manuscript = plan::manuscript(scan, record, kit);
    planner.branches(&manuscript);
    planner.proposed(
        Role::Relationships,
        GroupKind::Relationships,
        "Relationship",
    );
    planner.proposed(Role::Secrets, GroupKind::Secrets, "Secret");
    planner.link_to_proposed();
    planner.distribute_per_character();
    planner.merge_same_roots();
    planner.resolve_bonds();
    planner.decided_rules();
    planner.tone();
    planner.skills();
    planner.space_documents();
    planner.unrecognized();
    planner.relink_beside();
    let Planner {
        mut units,
        by_hand,
        drafts,
        unresolved,
        ..
    } = planner;
    // Archiving moves first, so that a file the conversion makes never meets an original of its own name.
    units.sort_by_key(|unit| !unit.writes.is_empty());
    let conflicts = conflicts::find(space, folder, &units, record);
    conflicts::settle(&mut units, &conflicts);
    assign_destinations(space, folder, &mut units);
    units.push(archive_index(folder, &units));
    let serial = manuscript
        .branches
        .iter()
        .any(|branch| branch.level == "episode");
    let title = plan::title_of(scan, record, folder);
    units.push(index_unit(folder, &kit.id, serial, &title));
    Built {
        units,
        conflicts,
        by_hand,
        drafts,
        unresolved,
    }
}

/// The index of the converted work, made last.
fn index_unit(folder: &str, kit_id: &str, serial: bool, title: &str) -> Unit {
    let form = if serial { "serial" } else { "novel" };
    Unit {
        to: Vec::new(),
        label: "Índice".to_owned(),
        moves: Vec::new(),
        writes: vec![Write {
            target: format!("{folder}/index.md"),
            make: Make::Text {
                text: index_file(title, kit_id, form),
            },
        }],
    }
}

fn left(rel: &str) -> HandFile {
    HandFile {
        path: rel.to_owned(),
        reason: HandReason::Left,
    }
}
