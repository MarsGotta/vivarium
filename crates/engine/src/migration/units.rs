//! The conversion as a list of units, each one a file of the author's current folder and what it becomes.
//! A unit can be done again after being done in part: what it already did is found and left as it is.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io;
use std::path::Path;

use serde::{Deserialize, Serialize};
use vivarium_core::{
    BranchSpec, Kit, PartState, RootSpec, Span, adopt_front, after_heading, branch_file,
    document_file, extra_front, index_file, new_file, new_index, new_log, numbered, quote,
    read_part, relative, root_file, section_named, slug, split, with_point_of_view,
};

use super::conflicts::{self, Found};
use super::links;
use super::per_character;
use super::plan::{self, BranchMade, accepted};
use super::record::{AiItem, Record};
use super::scan::{ExtraKind, Role, Scan};
use super::view::{BibleKind, FileDecision, GroupKind, HandFile, HandReason, MigrationProblem};
use crate::store::{self, Store};

/// What a root's text is made of.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "from", rename_all = "camelCase")]
pub(crate) enum RootBody {
    /// What follows the heading of the file the root comes from.
    AfterHeading,
    /// A range of the file the root comes from.
    Span {
        start: usize,
        end: usize,
        hash: String,
    },
    /// Text that was written when the conversion was planned.
    Text { text: String },
    /// What follows the heading of the file the root comes from, after a line the file says of itself.
    Described { description: String },
}

/// What another source says of a thing a root is already made of.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct RootMore {
    /// The original it comes from, relative to the space.
    pub(crate) source: String,
    /// What it says.
    pub(crate) body: RootBody,
    /// What it is called where the root puts it, after a rule.
    pub(crate) label: String,
}

/// A piece of a file made of ranges of another one.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "piece", rename_all = "camelCase")]
pub(crate) enum Piece {
    /// Text that was written when the conversion was planned.
    Text { text: String },
    /// A range of the source file, byte for byte.
    Source { start: usize, end: usize },
    /// A range of the source file that is a comment, as the paragraph it says: without the comment's marks
    /// and the word «nota:» that opens it.
    Plain { start: usize, end: usize },
}

/// How a file the conversion makes gets its bytes.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "make", rename_all = "camelCase")]
pub(crate) enum Make {
    /// Text that was written when the conversion was planned.
    Text { text: String },
    /// A root made of a file of the bible, of a section of one or of a note of a graph.
    Root {
        kind: String,
        folder: String,
        title: String,
        source: String,
        aliases: Vec<String>,
        lines: Vec<String>,
        body: RootBody,
        /// What other sources say of the same thing, in the order they are put after the first.
        #[serde(default)]
        more: Vec<RootMore>,
        /// The links the author declared from it to other roots, each one «Name: label», until they are
        /// resolved to the roots they name.
        #[serde(default)]
        bonds: Vec<String>,
        /// The kit the work is brought in with: its fields take the rows of a data sheet in the root's text.
        #[serde(default)]
        kit: String,
    },
    /// A part made of a part of the manuscript.
    Part {
        source: String,
        title: String,
        order: u32,
        published: Option<String>,
        /// The label of its own, when a word of its own opened it.
        #[serde(default)]
        label: Option<String>,
        /// The type it has: a part, or an eve. A journal from before types says none: a part.
        #[serde(default = "part_type")]
        level: String,
        /// Whether its title is the author's own words and goes also as her name for it.
        #[serde(default)]
        named: bool,
        /// Whether the author approved it.
        #[serde(default)]
        approved: bool,
        /// The day it is scheduled for.
        #[serde(default)]
        planned: Option<String>,
    },
    /// A file made of ranges of one file, with text written when the conversion was planned: the branches
    /// of a file that holds many, and the editorial notes it gave up.
    Compose {
        source: String,
        /// The hash of the source as it was when the ranges were taken.
        hash: String,
        pieces: Vec<Piece>,
        /// Whether the links of the text go where their targets are now: the notes and the plans of the
        /// episodes and chapters, never the prose of a part.
        #[serde(default)]
        links: bool,
    },
    /// Text written when the conversion was planned, out of a file whose links it keeps: they go where their
    /// targets are now.
    Moved {
        text: String,
        source: String,
        /// Whether it is the whole of what the source says, so that a link to a place in the source finds it.
        #[serde(default)]
        whole: bool,
        /// The headings of the source whose text this file holds, as a link names them.
        #[serde(default)]
        claims: Vec<String>,
    },
    /// A document of the work made of a whole file: the tone, the Zeed, the outline.
    Document { kind: String, source: String },
    /// A copy of a file, byte for byte.
    Raw { source: String },
    /// A file of hers that stays where it is, with its relative links pointing where their targets are now.
    /// Nothing else of it changes; the version from before holds it as it was.
    Rewrite {
        /// The file with its links as they will be.
        text: String,
        /// The hash of the file as it was when this was planned: a file she changed since is left as it is.
        base: String,
    },
    /// A file that was already there and that the author kept: nothing is made.
    Existing,
}

/// A file the conversion makes, with its path relative to the space.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct Write {
    pub(crate) target: String,
    pub(crate) make: Make,
}

/// One step of the conversion.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct Unit {
    pub(crate) label: String,
    /// Originals that go to the archive, relative to the space.
    pub(crate) moves: Vec<String>,
    /// Where each original goes, relative to the space: chosen before anything moves, so that no
    /// destination is taken. Empty in a journal that predates it: the usual path under `archive/`.
    #[serde(default)]
    pub(crate) to: Vec<String>,
    pub(crate) writes: Vec<Write>,
}

fn part_type() -> String {
    "part".to_owned()
}

impl Make {
    /// Whether the conversion has a file to make: a file the author kept is left as it is.
    fn makes_a_file(&self) -> bool {
        !matches!(self, Make::Existing)
    }
}

impl Unit {
    /// Whether the unit counts as one of the files converted.
    pub(crate) fn counted(&self) -> bool {
        !self.moves.is_empty()
    }
}

/// Where an original goes: the same path under the folder's `archive/`. The folder's own `index.md` is the
/// one name the conversion's archive index needs, so it is kept as `legacy-index.md`.
pub(crate) fn archive_of(folder: &str, original: &str) -> String {
    let rest = original
        .strip_prefix(&format!("{folder}/"))
        .unwrap_or(original);
    if rest == "index.md" {
        return format!("{folder}/archive/legacy-index.md");
    }
    format!("{folder}/archive/{rest}")
}

/// Where the original of a unit was, or will be, archived.
pub(crate) fn destination(units: &[Unit], folder: &str, original: &str) -> String {
    units
        .iter()
        .find_map(|unit| {
            let at = unit.moves.iter().position(|moved| moved == original)?;
            unit.to.get(at).filter(|to| !to.is_empty()).cloned()
        })
        .unwrap_or_else(|| archive_of(folder, original))
}

/// A name for each archived original that nothing holds yet, in the space or among the other originals:
/// a clash gets a number before its extension, so the conversion cannot stop in the middle for it.
fn assign_destinations(space: &Path, folder: &str, units: &mut [Unit]) {
    let mut taken: BTreeSet<String> = BTreeSet::new();
    for unit in units.iter_mut() {
        let mut to = Vec::new();
        for (at, original) in unit.moves.iter().enumerate() {
            // What was named for it when it was planned stands: the originals of the whole space are kept in
            // the space's own archive, not a work's.
            let wanted = unit
                .to
                .get(at)
                .filter(|to| !to.is_empty())
                .cloned()
                .unwrap_or_else(|| archive_of(folder, original));
            let free = |path: &str| {
                !taken.contains(&super::scan::nfc(path).to_lowercase())
                    && fs::symlink_metadata(space.join(path)).is_err()
            };
            let chosen = if free(&wanted) {
                wanted
            } else {
                let (stem, ext) = wanted.rsplit_once('.').unwrap_or((&wanted, "md"));
                (2..)
                    .map(|n| format!("{stem}-{n}.{ext}"))
                    .find(|candidate| free(candidate))
                    .unwrap_or(wanted)
            };
            taken.insert(super::scan::nfc(&chosen).to_lowercase());
            to.push(chosen);
        }
        unit.to = to;
    }
}

/// What the conversion is made of, and what it leaves for the author.
pub(crate) struct Built {
    pub(crate) units: Vec<Unit>,
    /// The files that are already there and that the author has to decide about.
    pub(crate) conflicts: Vec<Found>,
    pub(crate) by_hand: Vec<HandFile>,
    pub(crate) drafts: u32,
    /// The links the author declared to a name that no root answers to, as «Root: name».
    pub(crate) unresolved: Vec<String>,
}

struct Names(BTreeSet<String>);

/// The front matter lines of a notebook entry made of retired phrases: the day when the list says it, what
/// holds now, the phrases and, for a decision, its state.
fn entry_lines(
    config: &crate::kit::DecisionsConfig,
    kind: &crate::notebook::KindDef,
    since: &Option<String>,
    now: Option<&str>,
    members: &[vivarium_core::RetiredEntry],
    state: &str,
) -> Vec<String> {
    let decision = kind.id == crate::notebook::DECISION;
    let mut lines = Vec::new();
    if let Some(day) = since {
        let key = if decision {
            &config.decided_on
        } else {
            &config.notebook.date
        };
        lines.push(format!("{key}: {}", quote(day)));
    }
    if let Some(now) = now {
        lines.push(format!("{}: {}", config.decision, quote(now)));
    }
    lines.push(format!("{}:", config.retired_phrases));
    lines.extend(
        members
            .iter()
            .map(|entry| format!("  - {}", quote(&entry.phrase))),
    );
    if decision {
        lines.push(format!("{}: {state}", config.state));
    }
    lines
}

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

/// The text of the voice without its «Registro» section, and what that section says.
fn apart_register(body: &str) -> (String, Option<String>) {
    let register = vivarium_core::section_named(body, &["Registro".to_owned()]);
    let Some(section) = register else {
        return (body.to_owned(), None);
    };
    let mut voice = body[..section.heading.0].to_owned();
    voice.push_str(body[section.body.1..].trim_start_matches('\n'));
    (
        voice.trim_end().to_owned(),
        Some(body[section.body.0..section.body.1].trim().to_owned()),
    )
}

/// The log of the voice: new, or holding what the voice's own register said.
fn log_with(register: Option<String>) -> String {
    match register {
        Some(text) if !text.is_empty() => format!("{}\n{text}\n", new_log().trim_end()),
        _ => new_log(),
    }
}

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

/// The id of the document an extra source makes in the proposal, and the label of its step.
fn extra_words(kind: ExtraKind) -> (&'static str, &'static str) {
    match kind {
        ExtraKind::Voice => ("documents:voice", "Voz"),
        ExtraKind::Practice => ("documents:practice", "Guía de práctica"),
        ExtraKind::Learnings => ("documents:learnings", "Preferencias"),
        ExtraKind::Retired => ("documents:decisions", "Decisiones de la trama"),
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

/// A cell of a table of «who knows what»: the names it gives when it is only a list of them, or words about who knows.
struct KnowledgeCell {
    /// Whether its column says who knows, and not who does not.
    knows: bool,
    names: Vec<String>,
    /// The column and the cell as text, for a cell that says more than names.
    said: String,
}

/// The names a list gives: «Lena, Marta y Saúl».
fn names_in(cell: &str) -> Vec<String> {
    cell.split([',', ';', '/'])
        .flat_map(|part| part.split(" y "))
        .flat_map(|part| part.split(" e "))
        .map(|name| name.trim().trim_matches(['*', '_']).trim().to_owned())
        .filter(|name| !name.is_empty())
        .collect()
}

/// Whether a piece of a list is written as a name: every word of it opens with a capital.
fn is_name(piece: &str) -> bool {
    piece
        .split_whitespace()
        .all(|word| word.starts_with(char::is_uppercase))
}

/// The fields of a root's card that the data sheet its text opens with already answers («Edad: 18 años»):
/// one header line for each, so the card shows them. The text itself is kept as it is.
fn sheet_lines(kit_id: &str, kind: &str, text: &str) -> Vec<String> {
    let Some(root_type) = crate::kit::kit_data(kit_id).and_then(|data| {
        data.root_types
            .iter()
            .find(|root_type| root_type.id == kind)
    }) else {
        return Vec::new();
    };
    let sheet = vivarium_core::leading_pairs(text);
    root_type
        .fields
        .iter()
        .filter(|field| !field.structured)
        .filter_map(|field| {
            let pair = sheet.iter().find(|pair| named_as(field, &pair.key))?;
            Some(format!("{}: {}", field.key, quote(&pair.value)))
        })
        .collect()
}

/// Whether a field of the kit bears the very name a key of a data sheet gives: the author's own words for a field are kept
/// as hers («Lo que quiere» stays «Lo que quiere»), and only the kit's own name fills the kit's field.
fn named_as(field: &crate::payload::RootField, key: &str) -> bool {
    vivarium_core::normalize_name(&field.label) == vivarium_core::normalize_name(key)
}

/// A root type as a kit defines it: the kit the work was brought in with, else the first kit that knows the type.
fn kind_type(kit: &str, kind: &str) -> Option<&'static crate::payload::RootType> {
    let of = |data: &'static crate::kit::KitData| {
        data.root_types
            .iter()
            .find(|root_type| root_type.id == kind)
    };
    crate::kit::kit_data(kit)
        .and_then(of)
        .or_else(|| crate::kit::registry().iter().find_map(of))
}

/// The front matter a data sheet in a root's text gives it, and the text without the sheet: a row a field of
/// the kit answers to goes to that field (unless the plan already gave it), and the rest are the author's own
/// fields, each with her words for it. No data sheet stays in the text, but an analysis table («| Clave | En Nora |»)
/// is text and stays (the author's decision of 20 December 2026: one source for each fact).
fn sheet_front(kit: &str, kind: &str, planned: &[String], prose: &str) -> (Vec<String>, String) {
    let root_type = kind_type(kit, kind);
    let Some(taken) = vivarium_core::take_sheet(prose) else {
        return (Vec::new(), prose.to_owned());
    };
    let fields = root_type.map_or(&[][..], |root_type| root_type.fields.as_slice());
    let mut front: Vec<String> = Vec::new();
    let mut own = Vec::new();
    for pair in taken.pairs {
        match fields
            .iter()
            .find(|field| !field.structured && named_as(field, &pair.key))
        {
            Some(field) => {
                let key = format!("{}:", field.key);
                if !planned
                    .iter()
                    .chain(&front)
                    .any(|line| line.starts_with(&key))
                {
                    front.push(format!("{key} {}", quote(&pair.value)));
                }
            }
            None => own.push(format!(
                "  - label: {}\n    value: {}",
                quote(&pair.key),
                quote(&pair.value)
            )),
        }
    }
    if !own.is_empty() {
        front.push(format!("{}:\n{}", crate::roots::OWN_FIELDS, own.join("\n")));
    }
    (front, taken.body)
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

/// A list of links to roots in a front matter: `x-vivarium-between:` and its two links, or the people who
/// know a secret, each one known since the beginning.
fn links(key: &str, targets: &BTreeSet<String>, folder: &str, known: bool) -> String {
    let items: Vec<String> = targets
        .iter()
        .map(|target| {
            let link = relative(folder, target);
            if known {
                format!("  - who: {link}\n    since: always")
            } else {
                format!("  - {link}")
            }
        })
        .collect();
    format!("{key}:\n{}", items.join("\n"))
}

fn hash_of(text: &str) -> String {
    store::hash(text.as_bytes())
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

    /// Whether the author accepted what a file of the bible becomes: the group of that kind and, for a cast
    /// with characters, the group of characters too.
    fn bible_accepted(&self, file: &plan::BibleItem, items: &[plan::BibleItem]) -> bool {
        let group = match file.kind {
            BibleKind::Character => GroupKind::Characters,
            BibleKind::Relationship => GroupKind::Relationships,
            BibleKind::Secret => GroupKind::Secrets,
            _ => GroupKind::Bible,
        };
        let characters = file.kind == BibleKind::Cast
            && items.iter().any(|item| {
                item.section && item.file == file.file && item.kind == BibleKind::Character
            });
        accepted(self.record, group)
            && (!characters || accepted(self.record, GroupKind::Characters))
    }

    /// The bible: a root, a cast of roots, the Zeed or the outline for each file, as the author chose.
    fn bible(&mut self) {
        let items = plan::bible_items(self.scan, self.record, self.kit);
        for file in items.iter().filter(|item| !item.section) {
            match file.kind {
                BibleKind::Relationship | BibleKind::Secret if !file.makes_its_own() => {}
                _ if !self.bible_accepted(file, &items) => self.by_hand.push(left(&file.file)),
                BibleKind::Seed | BibleKind::Outline | BibleKind::Archive => {
                    self.bible_document(file);
                }
                _ => self.bible_roots(file, &items),
            }
        }
    }

    /// A file of the bible that is a root, or a cast of them.
    fn bible_roots(&mut self, file: &plan::BibleItem, items: &[plan::BibleItem]) {
        match file.kind {
            BibleKind::Character => self.profile(file),
            BibleKind::Cast => self.cast(file, items),
            BibleKind::Place => self.single(file, "Place"),
            BibleKind::Object => self.single(file, "Object"),
            BibleKind::Relationship => self.own_root(file, "Relationship"),
            BibleKind::Secret => self.own_root(file, "Secret"),
            _ => self.single(file, file.root.as_deref().unwrap_or("Reference")),
        }
    }

    /// A relationship or a secret a file is, by its label or by the names in its title: a root that is
    /// linked to the characters it names once they are all planned.
    fn own_root(&mut self, item: &plan::BibleItem, kind: &'static str) {
        let name = self.record.name_of(&item.id, &item.title);
        let (_, mut write) = self.root_write(kind, &name, &item.file, RootBody::AfterHeading);
        if let Make::Root { aliases, bonds, .. } = &mut write.make {
            aliases.extend(item.aliases.clone());
            bonds.extend(item.bonds.clone());
        }
        self.pending.push(Pending {
            at: (self.units.len(), 0),
            kind,
            between: item.between.clone(),
            know: item.know.clone(),
            not_know: item.not_know.clone(),
            cells: Vec::new(),
            name: name.clone(),
            guessed: item.said == plan::Said::Guess,
        });
        self.units.push(Unit {
            to: Vec::new(),
            label: format!("Biblia · {name}"),
            moves: vec![self.sp(&item.file)],
            writes: vec![write],
        });
    }

    /// A file of the bible that is the Zeed or the outline of the work, or is left out.
    fn bible_document(&mut self, file: &plan::BibleItem) {
        let source = file.file.as_str();
        match file.kind {
            BibleKind::Seed => self.document(source, "Zeed", "zeed.md", "Zeed"),
            BibleKind::Outline => self.document(source, "Outline", "outline.md", "Escaleta"),
            _ => self.archive_as_it_is(source),
        }
    }

    fn profile(&mut self, item: &plan::BibleItem) {
        let name = plan::character_name(item, self.record);
        let (target, mut write) =
            self.root_write("Character", &name, &item.file, RootBody::AfterHeading);
        let said = self
            .scan
            .find(&item.file)
            .and_then(|found| found.text.as_deref())
            .map(after_heading)
            .map(|text| sheet_lines(&self.kit.id, "Character", text))
            .unwrap_or_default();
        if let Make::Root {
            aliases,
            bonds,
            lines,
            ..
        } = &mut write.make
        {
            aliases.extend(item.aliases.clone());
            bonds.extend(item.bonds.clone());
            lines.extend(said);
        }
        let names: Vec<String> = std::iter::once(name.clone())
            .chain(item.aliases.iter().cloned())
            .collect();
        if let Some(known) = self.same_character(&names) {
            self.fold_into(known, write, &names);
            return self.archived_only(format!("Personajes · {name}"), vec![self.sp(&item.file)]);
        }
        self.characters.push(Named {
            names: names.iter().map(|name| name.to_lowercase()).collect(),
            target,
            at: Some((self.units.len(), 0)),
        });
        self.units.push(Unit {
            to: Vec::new(),
            label: format!("Personajes · {name}"),
            moves: vec![self.sp(&item.file)],
            writes: vec![write],
        });
    }

    fn single(&mut self, item: &plan::BibleItem, kind: &str) {
        let name = self.record.name_of(&item.id, &item.title);
        let (_, mut write) = self.root_write(kind, &name, &item.file, RootBody::AfterHeading);
        if let Make::Root { aliases, bonds, .. } = &mut write.make {
            aliases.extend(item.aliases.clone());
            bonds.extend(item.bonds.clone());
        }
        self.units.push(Unit {
            to: Vec::new(),
            label: format!("Biblia · {name}"),
            moves: vec![self.sp(&item.file)],
            writes: vec![write],
        });
    }

    /// The root a section of a cast, or a row of a table in one, becomes, when the author kept it and
    /// accepted its group.
    fn section_root(
        &mut self,
        section: &plan::BibleItem,
        hash: &str,
    ) -> Option<(&'static str, String, String, Write)> {
        let (kind, group) = match section.kind {
            BibleKind::Character => ("Character", GroupKind::Characters),
            BibleKind::Relationship => ("Relationship", GroupKind::Relationships),
            BibleKind::Place => ("Place", GroupKind::Bible),
            BibleKind::Reference => ("Reference", GroupKind::Bible),
            _ => return None,
        };
        if !accepted(self.record, group) {
            return None;
        }
        let body = match &section.row {
            Some(row) => RootBody::Text {
                text: plan::row_text(row),
            },
            None => {
                let (start, end) = section.body?;
                RootBody::Span {
                    start,
                    end,
                    hash: hash.to_owned(),
                }
            }
        };
        let name = if kind == "Character" {
            plan::character_name(section, self.record)
        } else {
            self.record.name_of(&section.id, &section.title)
        };
        let said = self.sheet_of(kind, &section.file, &body);
        let (target, mut write) = self.root_write(kind, &name, &section.file, body);
        if let Make::Root { lines, .. } = &mut write.make {
            lines.extend(said);
        }
        Some((kind, name, target, write))
    }

    /// The header lines the data sheet a section's text opens with gives its root.
    fn sheet_of(&self, kind: &str, file: &str, body: &RootBody) -> Vec<String> {
        let text = match body {
            RootBody::Text { text } => Some(text.as_str()),
            RootBody::Span { start, end, .. } => self
                .scan
                .find(file)
                .and_then(|found| found.text.as_deref())
                .and_then(|text| text.get(*start..*end)),
            _ => None,
        };
        text.map_or_else(Vec::new, |text| sheet_lines(&self.kit.id, kind, text))
    }

    /// A cast: the file is archived once and each of its sections becomes the root the author chose.
    fn cast(&mut self, file: &plan::BibleItem, items: &[plan::BibleItem]) {
        let text = self
            .scan
            .find(&file.file)
            .and_then(|found| found.text.clone())
            .unwrap_or_default();
        let hash = hash_of(&text);
        let mut writes = Vec::new();
        let first = self.units.len();
        for section in items
            .iter()
            .filter(|item| item.section && item.file == file.file)
        {
            let Some((kind, name, target, write)) = self.section_root(section, &hash) else {
                continue;
            };
            if kind == "Character" {
                let names = vec![name.clone()];
                if let Some(known) = self.same_character(&names) {
                    self.fold_into(known, write, &names);
                    continue;
                }
                self.characters.push(Named {
                    names: vec![name.to_lowercase()],
                    target,
                    at: Some((first, writes.len())),
                });
            } else if kind == "Relationship" {
                self.pending.push(Pending {
                    at: (first, writes.len()),
                    kind: "Relationship",
                    between: section.between.clone(),
                    know: Vec::new(),
                    not_know: Vec::new(),
                    cells: Vec::new(),
                    name,
                    guessed: section.said == plan::Said::Guess,
                });
            }
            writes.push(write);
        }
        self.units.push(Unit {
            to: Vec::new(),
            label: format!("Reparto · {}", file.title),
            moves: vec![self.sp(&file.file)],
            writes,
        });
        self.knowledge_entries(&file.file, &text);
    }

    /// A whole file that becomes a document of the work.
    fn document(&mut self, source: &str, kind: &str, target: &str, label: &str) {
        let target = self.taken.unique(target.to_owned());
        self.units.push(Unit {
            to: Vec::new(),
            label: label.to_owned(),
            moves: vec![self.sp(source)],
            writes: vec![Write {
                target: self.sp(&target),
                make: Make::Document {
                    kind: kind.to_owned(),
                    source: self.sp(source),
                },
            }],
        });
    }

    /// The notes of a generated graph, each one a root of the type the author chose for its kind.
    fn graph(&mut self) {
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

    /// Whether a note of the graph is the arc of one character: the kit has an Arc type, the note is typed
    /// as an arc or sits among the arcs, and its title names exactly one character. An overview that names
    /// nobody, or several, stays a reference.
    fn is_arc(&self, note: &plan::GraphNote) -> bool {
        let declared = crate::kit::kit_data(&self.kit.id)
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

    /// The roots of the characters some names stand for; a name nobody answers to is left out.
    fn roots_named(&self, names: &[String]) -> BTreeSet<String> {
        names
            .iter()
            .filter_map(|name| self.character_named(name).map(str::to_owned))
            .collect()
    }

    /// Links the relationships and the secrets that name characters to the roots of those characters. A
    /// relationship that is not between two characters the folder knows is a reference.
    fn link_pending(&mut self) {
        for mut pending in std::mem::take(&mut self.pending) {
            let (unit, at) = pending.at;
            let said = self.read_cells(&mut pending);
            let folder = format!("roots/{}", self.root_folder(pending.kind));
            let lines = if pending.kind == "Relationship" {
                self.relation_lines(pending, &folder)
            } else {
                Some(self.secret_lines(&pending, &folder))
            };
            let Some(lines) = lines else { continue };
            if let Some(Make::Root {
                lines: made, body, ..
            }) = self
                .units
                .get_mut(unit)
                .and_then(|unit| unit.writes.get_mut(at))
                .map(|write| &mut write.make)
            {
                made.extend(lines);
                if let RootBody::Text { text } = body
                    && !said.is_empty()
                {
                    *text = format!("{said}\n\n{text}").trim_end().to_owned();
                }
            }
        }
    }

    /// The line that says what a relationship is between, or none when it is not between two characters
    /// of the folder: it is then a reference, kept with its text.
    fn relation_lines(&mut self, pending: Pending, folder: &str) -> Option<Vec<String>> {
        let members = self.roots_named(&pending.between);
        if members.len() != 2 {
            self.demote(&pending, None);
            return None;
        }
        let lines = vec![links("x-vivarium-between", &members, folder, false)];
        if pending.guessed {
            self.guessed.push((pending, members));
        }
        Some(lines)
    }

    /// The lines that say who knows a secret and who does not.
    fn secret_lines(&self, pending: &Pending, folder: &str) -> Vec<String> {
        let know = self.roots_named(&pending.know);
        let not_know: BTreeSet<String> = self
            .roots_named(&pending.not_know)
            .difference(&know)
            .cloned()
            .collect();
        // The fields the knowledge ledger and the scene checks read: the kit names them.
        let keys = crate::kit::preparation(self.kit);
        let key = |wanted: fn(&crate::kit::PreparationConfig) -> &str, fallback: &str| {
            keys.as_ref()
                .map(|keys| wanted(keys).to_owned())
                .filter(|key| !key.is_empty())
                .unwrap_or_else(|| fallback.to_owned())
        };
        let mut lines = Vec::new();
        if !know.is_empty() {
            let known = key(|keys| &keys.knowledge, "x-vivarium-known-by");
            lines.push(links(&known, &know, folder, true));
        }
        if !not_know.is_empty() {
            let unknown = key(|keys| &keys.unaware, "x-vivarium-unknown-by");
            lines.push(links(&unknown, &not_know, folder, false));
        }
        lines
    }

    /// A relationship the AI proposed for the same two characters as a file whose title only guessed it:
    /// the file becomes a reference linked to that relationship, since the relationship is there already.
    fn link_to_proposed(&mut self) {
        for (pending, members) in std::mem::take(&mut self.guessed) {
            let Some((_, root)) = self
                .proposed_between
                .iter()
                .find(|(between, _)| *between == members)
            else {
                continue;
            };
            let link = relative(&format!("roots/{}", self.root_folder("Reference")), root);
            self.demote(
                &pending,
                Some(format!("x-vivarium-relation: {}", quote(&link))),
            );
        }
    }

    /// A relationship whose two characters are not both known becomes a reference, kept with its text.
    fn demote(&mut self, pending: &Pending, line: Option<String>) {
        let (unit, at) = pending.at;
        let folder = self.root_folder("Reference");
        let target = self
            .taken
            .unique(format!("roots/{folder}/{}.md", slug(&pending.name)));
        let target = self.sp(&target);
        if let Some(write) = self
            .units
            .get_mut(unit)
            .and_then(|unit| unit.writes.get_mut(at))
            && let Make::Root {
                kind,
                folder: made,
                lines,
                ..
            } = &mut write.make
        {
            "Reference".clone_into(kind);
            *made = folder;
            lines.retain(|line| !line.starts_with("x-vivarium-between"));
            lines.extend(line);
            write.target = target;
        }
    }

    /// The manuscript: branches, the files of a guide that is not a part, and the notes the prose gave up.
    fn branches(&mut self, manuscript: &plan::Manuscript) {
        if !accepted(self.record, GroupKind::Branches) {
            let parts = self
                .scan
                .files
                .iter()
                .filter(|found| matches!(found.role, Role::Part | Role::Guide))
                .map(|found| left(&found.rel));
            self.by_hand.extend(parts);
            return;
        }
        let mut file_units: BTreeMap<String, usize> = BTreeMap::new();
        for branch in &manuscript.branches {
            self.branch(branch, &mut file_units);
        }
        for notes in &manuscript.notes {
            let write = self.notes_write(notes);
            if let Some(unit) = file_units.get(&notes.source) {
                self.units[*unit].writes.push(write);
            }
        }
        let guides: Vec<String> = self
            .scan
            .of(Role::Guide)
            .map(|found| found.rel.clone())
            .collect();
        for guide in guides {
            self.guide(&guide);
        }
    }

    /// One branch: a unit of its own, or a write in the unit of the file that holds it with many others.
    fn branch(&mut self, branch: &plan::Branch, file_units: &mut BTreeMap<String, usize>) {
        let target = self.taken.unique(branch.target.clone());
        let unit = match &branch.made {
            BranchMade::Part(source) => {
                self.parts.push((branch.legacy.clone(), target.clone()));
                self.part_unit(branch, source, &target)
            }
            BranchMade::Level => self.level_unit(branch, &target),
            BranchMade::Slice { source, spans } => {
                self.parts.push((branch.legacy.clone(), target.clone()));
                let write = self.slice_write(branch, source, spans, &target);
                let unit = *file_units.entry(source.clone()).or_insert_with(|| {
                    self.units.push(Unit {
                        to: Vec::new(),
                        label: format!("Ramas · {}", branch.title),
                        moves: vec![self.sp(source)],
                        writes: Vec::new(),
                    });
                    self.units.len() - 1
                });
                self.units[unit].writes.push(write);
                return;
            }
        };
        self.units.push(unit);
    }

    fn slice_write(
        &self,
        branch: &plan::Branch,
        source: &str,
        spans: &[Span],
        target: &str,
    ) -> Write {
        let text = self
            .scan
            .find(source)
            .and_then(|found| found.text.clone())
            .unwrap_or_default();
        let head = branch_file(&BranchSpec {
            due: branch
                .planned
                .as_deref()
                .filter(|_| branch.state == PartState::Draft),
            level: &branch.level,
            title: &branch.title,
            order: branch.order,
            published: branch.published.as_deref(),
            approved: branch.state == PartState::Approved,
            planned: branch
                .planned
                .as_deref()
                .filter(|_| branch.state != PartState::Draft),
            label: branch.opening.then_some(branch.label.as_str()),
            named: self.is_named(branch),
            number: self.numbered(branch),
            body: "",
        });
        let head = self.with_narrator(branch, head);
        let mut pieces = vec![Piece::Text { text: head }];
        pieces.extend(
            spans
                .iter()
                .map(|&(start, end)| Piece::Source { start, end }),
        );
        Write {
            target: self.sp(target),
            make: Make::Compose {
                source: self.sp(source),
                hash: hash_of(&text),
                pieces,
                // The plan of an episode or a chapter follows the links; the prose of a part is hers as it is.
                links: !self
                    .kit
                    .node_type(&branch.level)
                    .is_some_and(|kind| kind.has_scenes),
            },
        }
    }

    /// The editorial notes of a file, kept whole beside the branches they came out of.
    fn notes_write(&mut self, notes: &plan::NotesFile) -> Write {
        let text = self
            .scan
            .find(&notes.source)
            .and_then(|found| found.text.clone())
            .unwrap_or_default();
        let target = self.taken.unique(notes.target.clone());
        let mut pieces = vec![Piece::Text {
            text: format!(
                "---\ntype: Reference\ntitle: {}\n---\n",
                quote(&format!("Notas editoriales · {}", notes.title))
            ),
        }];
        for (label, spans) in &notes.found {
            pieces.push(Piece::Text {
                text: format!("\n## {label}\n\n"),
            });
            pieces.extend(spans.iter().map(|&(start, end)| {
                if text[start..end].trim_start().starts_with("<!--") {
                    Piece::Plain { start, end }
                } else {
                    Piece::Source { start, end }
                }
            }));
        }
        Write {
            target: self.sp(&target),
            make: Make::Compose {
                source: self.sp(&notes.source),
                hash: hash_of(&text),
                pieces,
                links: true,
            },
        }
    }

    /// A guide of the manuscript is archived as it is, and what it says of where the work stands is made a
    /// document when the author accepts it.
    fn guide(&mut self, rel: &str) {
        let text = self
            .scan
            .find(rel)
            .and_then(|found| found.text.clone())
            .unwrap_or_default();
        let mut writes = Vec::new();
        let first = self.scan.of(Role::Guide).find_map(|found| {
            found
                .text
                .as_deref()
                .and_then(|text| section_named(text, &self.kit.bring_in.where_we_are))
                .map(|_| found.rel.clone())
        });
        if first.as_deref() == Some(rel)
            && accepted(self.record, GroupKind::Documents)
            && let Some(section) = section_named(&text, &self.kit.bring_in.where_we_are)
        {
            let target = self.taken.unique("where-we-are.md".to_owned());
            let body = format!(
                "{}\n",
                text[section.body.0..section.body.1].trim_matches('\n')
            );
            writes.push(Write {
                target: self.sp(&target),
                make: Make::Moved {
                    text: document_file("State", &body),
                    source: self.sp(rel),
                    whole: false,
                    claims: Vec::new(),
                },
            });
        }
        self.units.push(Unit {
            to: Vec::new(),
            label: "Guía".to_owned(),
            moves: vec![self.sp(rel)],
            writes,
        });
        self.by_hand.push(HandFile {
            path: rel.to_owned(),
            reason: HandReason::Archived,
        });
    }

    /// The number the author gave a branch that her type counts across the whole work (an episode, a chapter),
    /// so it keeps it: the brought-in folder reads as it did.
    fn numbered(&self, branch: &plan::Branch) -> Option<u32> {
        let counts = self
            .kit
            .node_type(&branch.level)
            .is_some_and(|kind| kind.numbering.mode == vivarium_core::NumberingMode::Work);
        (counts && !branch.opening).then_some(branch.order)
    }

    /// Whether the branch's title is the author's own words, and not a label its type generates.
    fn is_named(&self, branch: &plan::Branch) -> bool {
        !branch.title.is_empty()
            && !self
                .kit
                .node_type(&branch.level)
                .is_some_and(|kind| kind.is_generated(&branch.title))
    }

    fn part_unit(&self, branch: &plan::Branch, source: &str, target: &str) -> Unit {
        Unit {
            to: Vec::new(),
            label: format!("Ramas · {}", branch.title),
            moves: vec![self.sp(source)],
            writes: vec![Write {
                target: self.sp(target),
                make: Make::Part {
                    source: self.sp(source),
                    title: branch.title.clone(),
                    order: branch.order,
                    published: branch.published.clone(),
                    label: branch.opening.then(|| branch.label.clone()),
                    level: branch.level.clone(),
                    named: self.is_named(branch),
                    approved: branch.state == PartState::Approved,
                    planned: branch.planned.clone(),
                },
            }],
        }
    }

    /// The character planned so far that these names are: one whose name is one of them, or else the only
    /// one that has a name of two words or more whose words are, in order, the words of another («Simeon Fletcher» and «Padre
    /// Simeon Fletcher», «la hermana Isolda» and «Hermana Isolda»).
    fn same_character(&self, names: &[String]) -> Option<usize> {
        let names: Vec<String> = names.iter().map(|name| name.to_lowercase()).collect();
        if let Some(at) = self
            .characters
            .iter()
            .position(|named| names.iter().any(|name| named.names.contains(name)))
        {
            return Some(at);
        }
        // Only a name of two words or more is inside another: one word (a first name) is an alias, or nothing.
        let inside = |short: &str, long: &str| {
            let mut words = long.split_whitespace();
            short.split_whitespace().count() >= 2
                && short
                    .split_whitespace()
                    .all(|word| words.any(|next| next == word))
        };
        let like: Vec<usize> = (0..self.characters.len())
            .filter(|&at| {
                names.iter().any(|name| {
                    self.characters[at]
                        .names
                        .iter()
                        .any(|held| inside(name, held) || inside(held, name))
                })
            })
            .collect();
        match like.as_slice() {
            [one] => Some(*one),
            _ => None,
        }
    }

    /// What another source says of a thing, as the first root puts it after its own text.
    fn more_of(&self, source: String, body: RootBody) -> RootMore {
        let inside = source
            .strip_prefix(&format!("{}/", self.folder))
            .unwrap_or(&source);
        let label = format!("Del archivo «{inside}»");
        RootMore {
            source,
            body,
            label,
        }
    }

    /// Puts what a root says of a character after what the root planned first says of the same one: the
    /// source, the body and the names it answers to are the first root's now.
    fn fold_into(&mut self, known: usize, write: Write, names: &[String]) {
        let Make::Root {
            source,
            body,
            aliases,
            title,
            bonds,
            ..
        } = write.make
        else {
            return;
        };
        let Some((unit, at)) = self.characters[known].at else {
            return;
        };
        self.characters[known]
            .names
            .extend(names.iter().chain(&aliases).map(|name| name.to_lowercase()));
        let part = self.more_of(source, body);
        if let Some(Make::Root {
            aliases: held,
            more,
            title: first,
            bonds: held_bonds,
            ..
        }) = self
            .units
            .get_mut(unit)
            .and_then(|unit| unit.writes.get_mut(at))
            .map(|write| &mut write.make)
        {
            more.push(part);
            held_bonds.extend(bonds);
            for alias in aliases.into_iter().chain([title]) {
                let said = alias.to_lowercase();
                if said != first.to_lowercase() && !held.iter().any(|h| h.to_lowercase() == said) {
                    held.push(alias);
                }
            }
        }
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

    /// The chapter's point of view: the character the author named under its heading, or else the one its
    /// title ends in («Cap. 7 · Edith») when the name cannot mean anyone else.
    fn with_narrator(&self, branch: &plan::Branch, text: String) -> String {
        let root = match &branch.narrator {
            Some(who) => self.character_named(who),
            None if branch.level == "chapter" => {
                self.character_named(branch.title.rsplit('·').next().unwrap_or_default())
            }
            None => None,
        };
        match root {
            Some(root) => with_point_of_view(&text, Some(&format!("/{root}"))).unwrap_or(text),
            None => text,
        }
    }

    fn level_unit(&self, branch: &plan::Branch, target: &str) -> Unit {
        let text = branch_file(&BranchSpec {
            due: None,
            level: &branch.level,
            title: &branch.title,
            order: branch.order,
            published: None,
            approved: false,
            planned: None,
            label: None,
            named: self.is_named(branch),
            number: self.numbered(branch),
            body: "",
        });
        let text = self.with_narrator(branch, text);
        Unit {
            to: Vec::new(),
            label: format!("Ramas · {}", branch.title),
            moves: Vec::new(),
            writes: vec![Write {
                target: self.sp(target),
                make: Make::Text { text },
            }],
        }
    }

    /// The relationships and the secrets the AI proposed, one unit for each file of the bible.
    fn proposed(&mut self, role: Role, kind: GroupKind, noun: &str) {
        let wanted = if kind == GroupKind::Relationships {
            BibleKind::Relationship
        } else {
            BibleKind::Secret
        };
        let scan = self.scan;
        for found in scan.of_roles(&[Role::Character, role]) {
            if plan::kind_of(found, self.record, self.kit) != wanted {
                continue;
            }
            let items: Vec<&AiItem> = self
                .record
                .ai
                .iter()
                .filter(|group| group.kind == kind && group.source == found.rel)
                .flat_map(|group| &group.items)
                .collect();
            if !accepted(self.record, kind) || items.is_empty() {
                self.by_hand.push(left(&found.rel));
                continue;
            }
            let writes = items
                .into_iter()
                .map(|item| self.proposed_root(kind, noun, item, &found.rel))
                .collect();
            self.units.push(Unit {
                to: Vec::new(),
                label: match kind {
                    GroupKind::Relationships => "Relaciones".to_owned(),
                    _ => "Secretos".to_owned(),
                },
                moves: vec![self.sp(&found.rel)],
                writes,
            });
        }
    }

    fn proposed_root(&mut self, kind: GroupKind, noun: &str, item: &AiItem, from: &str) -> Write {
        let name = self.record.name_of(&item.id, &item.name);
        let folder_of = if kind == GroupKind::Relationships {
            "roots/relationships"
        } else {
            "roots/secrets"
        };
        let target = self.taken.unique(format!("{folder_of}/{}.md", slug(&name)));
        if kind == GroupKind::Relationships {
            let between = self.roots_named(&item.between);
            if between.len() == 2 {
                self.proposed_between.push((between, target.clone()));
            }
        }
        self.drafts += u32::from(item.draft_from.is_some());
        let characters: Vec<(Vec<String>, String)> = self
            .characters
            .iter()
            .map(|named| (named.names.clone(), named.target.clone()))
            .collect();
        let text = ai_root(&AiRoot {
            noun,
            folder: folder_of,
            name: &name,
            item,
            label: self.record.label_of(&item.id, item.label.as_ref()),
            characters: &characters,
            parts: &self.parts,
            archived: &format!("archive/{from}"),
        });
        Write {
            target: self.sp(&target),
            make: Make::Text { text },
        }
    }

    fn tone(&mut self) {
        for found in self.scan.of(Role::Tone) {
            let target = self.taken.unique("tone.md".to_owned());
            self.units.push(Unit {
                to: Vec::new(),
                label: "Tono".to_owned(),
                moves: vec![self.sp(&found.rel)],
                writes: vec![Write {
                    target: self.sp(&target),
                    make: Make::Document {
                        kind: "Tone".to_owned(),
                        source: self.sp(&found.rel),
                    },
                }],
            });
        }
    }

    fn skills(&mut self) {
        let mut skills: Vec<(String, Vec<&str>)> = Vec::new();
        for found in self.scan.of(Role::Skill) {
            let name = found.rel.split('/').nth(1).unwrap_or_default().to_owned();
            match skills.iter_mut().find(|(known, _)| *known == name) {
                Some((_, files)) => files.push(&found.rel),
                None => skills.push((name, vec![&found.rel])),
            }
        }
        for (name, files) in skills {
            let unit = Unit {
                to: Vec::new(),
                label: format!("Skills · {}", numbered(&name).1),
                moves: files.iter().map(|rel| self.sp(rel)).collect(),
                writes: files
                    .iter()
                    .map(|rel| Write {
                        target: (*rel).to_owned(),
                        make: Make::Raw {
                            source: self.sp(rel),
                        },
                    })
                    .collect(),
            };
            self.units.push(unit);
        }
    }

    /// What the author's skill for their voice, their guide of what to practise and their log of what
    /// they learned become in the space.
    fn space_documents(&mut self) {
        if !accepted(self.record, GroupKind::Documents) {
            return;
        }
        let documents = plan::documents(self.scan, self.kit);
        for extra in &self.scan.extras {
            let (id, label) = extra_words(extra.kind);
            if !documents.iter().any(|document| document.id == id) {
                continue;
            }
            let writes = match extra.kind {
                ExtraKind::Voice => self.voice(&extra.rel, &extra.text),
                ExtraKind::Practice => self.practice(&extra.rel, &extra.text),
                ExtraKind::Learnings => self.learnings(&extra.rel, &extra.text),
                ExtraKind::Retired => self.decisions(&extra.rel, &extra.text),
            };
            if writes.is_empty() {
                continue;
            }
            // The voice and the practice guide have one source from now on: the original goes to the archive.
            let moves = match extra.kind {
                ExtraKind::Voice | ExtraKind::Practice
                    if !self
                        .units
                        .iter()
                        .any(|unit| unit.moves.contains(&extra.rel)) =>
                {
                    vec![extra.rel.clone()]
                }
                _ => Vec::new(),
            };
            let to = moves.iter().map(|rel| format!("archive/{rel}")).collect();
            self.units.push(Unit {
                to,
                label: label.to_owned(),
                moves,
                writes,
            });
        }
    }

    /// The decisions of the log made of the author's list of retired phrases: the phrases that share why
    /// they were retired, or what holds now, are one decision; the rest are one decision of their own.
    /// The list itself stays where it is, and each decision says where it came from.
    fn decisions(&mut self, from: &str, list: &str) -> Vec<Write> {
        let Some(config) = crate::kit::decisions(self.kit) else {
            return Vec::new();
        };
        let entries = vivarium_core::read_retired_list(list, &self.kit.bring_in.retired);
        // The phrases that share why, who and until when they were retired are one entry.
        type Key = (Option<String>, Option<String>, Option<String>);
        let mut groups: Vec<(Key, Vec<vivarium_core::RetiredEntry>)> = Vec::new();
        for entry in entries {
            let key = (
                entry
                    .reason
                    .as_deref()
                    .or(entry.now.as_deref())
                    .map(vivarium_core::without_attribution),
                entry.who.clone(),
                entry.until.clone(),
            );
            match groups.iter_mut().find(|(known, _)| *known == key) {
                Some((_, members)) => members.push(entry),
                None => groups.push((key, vec![entry])),
            }
        }
        // Titles are short, so two entries can come out alike: the later one gets more of its reason.
        let mut titles: Vec<String> = Vec::new();
        let mut writes = Vec::new();
        for ((key, _, _), members) in groups {
            let now = members.iter().find_map(|entry| entry.now.as_deref());
            let title = now.or(key.as_deref()).map_or_else(
                || "Frases retiradas".to_owned(),
                |text| {
                    let bare = |title: &str| title.trim_end_matches('…').to_lowercase();
                    let mut chosen = vivarium_core::short_title(text);
                    for limit in [110, 200] {
                        if !titles.iter().any(|known| bare(known) == bare(&chosen)) {
                            break;
                        }
                        chosen = vivarium_core::short_title_within(text, limit);
                    }
                    chosen
                },
            );
            titles.push(title.clone());
            writes.push(self.decision_write(&config, from, &title, &members));
        }
        writes
    }

    /// The notebook entry of one group of phrases that share a reason. The kind comes from the label the
    /// list gave or, failing that, the words of the reason; the phrases stay with the entry whatever the
    /// kind, so Revisar goes on warning about them.
    fn decision_write(
        &mut self,
        config: &crate::kit::DecisionsConfig,
        from: &str,
        title: &str,
        members: &[vivarium_core::RetiredEntry],
    ) -> Write {
        let words = &self.kit.bring_in.retired;
        let kind = vivarium_core::classify_retired(members, words);
        let kind = config.kind(&kind).unwrap_or_else(|| config.decision_kind());
        let now = members.iter().find_map(|entry| entry.now.as_deref());
        let reason = members.iter().find_map(|entry| entry.reason.as_deref());
        let since = members
            .iter()
            .filter_map(|entry| entry.since.as_deref())
            .min()
            .map(str::to_owned)
            .or_else(|| reason.and_then(|why| vivarium_core::day_in(why, &words.months)));
        let state = self.state_of(&[title, now.unwrap_or_default(), reason.unwrap_or_default()]);
        let mut lines = entry_lines(config, &kind, &since, now, members, state);
        let who = members.iter().find_map(|entry| entry.who.as_deref());
        let until = members.iter().find_map(|entry| entry.until.as_deref());
        let said = match (who, until) {
            (Some(who), Some(until)) => Some(format!("**Quién.** {who}. **Hasta.** {until}.")),
            (Some(who), None) => Some(format!("**Quién.** {who}.")),
            (None, Some(until)) => Some(format!("**Hasta.** {until}.")),
            (None, None) => None,
        };
        // The reason is the body unless the title already says all of it.
        let reason = reason.filter(|why| vivarium_core::without_attribution(why) != title);
        lines.push(format!("{}: {}", config.notebook.origin, quote(from)));
        // Who and until when are fields too, so that Quién sabe qué can filter on them; the text keeps saying them.
        lines.extend(who.map(|who| format!("{}: {}", config.notebook.who, quote(who))));
        lines.extend(until.map(|until| format!("{}: {}", config.notebook.until, quote(until))));
        let body = [reason.map(str::to_owned), said]
            .into_iter()
            .flatten()
            .collect::<Vec<_>>()
            .join("\n\n");
        let text = root_file(&RootSpec {
            kind: &kind.type_id,
            title,
            draft: false,
            lines,
            sources: Vec::new(),
            body: &body,
        });
        let target = self.taken.unique(format!(
            "{}/{}/{}.md",
            crate::notebook::FOLDER,
            kind.folder,
            slug(title)
        ));
        Write {
            target: self.sp(&target),
            make: Make::Text { text },
        }
    }

    fn voice(&self, rel: &str, skill: &str) -> Vec<Write> {
        let words = &self.kit.bring_in;
        if self.space.join("voice").exists() || words.voice_kind.is_empty() {
            return Vec::new();
        }
        let body = split(skill).body.trim();
        let (source, body) = extra_front(body).unwrap_or(("", body));
        let (voice, log) = apart_register(body);
        let current = adopt_front(
            &format!(
                "{}\n{}\n",
                new_file("current", &words.voice_name),
                voice.trim()
            ),
            source,
        );
        [
            ("voice/index.md".to_owned(), new_index()),
            (format!("voice/current/{}.md", words.voice_kind), current),
            ("voice/log.md".to_owned(), log_with(log)),
        ]
        .into_iter()
        .map(|(target, text)| {
            let current = target.starts_with("voice/current/");
            let log = target == "voice/log.md";
            Write {
                make: Make::Moved {
                    text,
                    source: rel.to_owned(),
                    // The voice itself is the skill; its register is in the log, and a link to it goes there.
                    whole: current,
                    claims: if log {
                        vec!["registro".to_owned()]
                    } else {
                        Vec::new()
                    },
                },
                target,
            }
        })
        .collect()
    }

    /// The log of what the author learned becomes proposed rules, none of them accepted.
    fn learnings(&self, rel: &str, log: &str) -> Vec<Write> {
        let target = "voice/preferences.md";
        let found = vivarium_core::from_learnings(log, rel);
        if found.is_empty() || self.space.join(target).exists() {
            return Vec::new();
        }
        vec![Write {
            target: target.to_owned(),
            make: Make::Text {
                text: vivarium_core::proposals_file(&found),
            },
        }]
    }

    fn practice(&self, rel: &str, guide: &str) -> Vec<Write> {
        let words = &self.kit.bring_in;
        if words.practice_path.is_empty() || self.space.join(&words.practice_path).exists() {
            return Vec::new();
        }
        let body = split(guide).body;
        let now = practice_now_text(body, words);
        let title = words
            .practice_seed
            .lines()
            .next()
            .unwrap_or("# Guía de práctica");
        let head = match now {
            Some(now) => format!("{title}\n\n## {}\n\n{now}\n", words.practice_now),
            None => words.practice_seed.clone(),
        };
        let text = format!("{}\n{}", head.trim_end(), after_heading(body));
        let text = adopt_front(&text, extra_front(body).map_or("", |(source, _)| source));
        vec![Write {
            target: words.practice_path.clone(),
            make: Make::Moved {
                text,
                source: rel.to_owned(),
                whole: true,
                claims: Vec::new(),
            },
        }]
    }

    fn unrecognized(&mut self) {
        for found in self.scan.of(Role::Unrecognized) {
            if !self.as_reference(found) {
                self.archive_as_it_is(&found.rel);
            }
        }
        for found in self.scan.of(Role::Ignored) {
            self.by_hand.push(left(&found.rel));
        }
        for found in self.scan.of(Role::Unreadable) {
            match self.record.unreadable_decision(&found.rel) {
                Some(FileDecision::Archive) => self.archive_as_it_is(&found.rel),
                Some(FileDecision::Canon) => self.canon_of(&found.rel),
                Some(FileDecision::Skip) | None => self.by_hand.push(left(&found.rel)),
            }
        }
        let kept = self.scan.left.iter().map(|rel| left(rel));
        self.by_hand.extend(kept);
    }

    /// A text of her own that nothing recognizes comes in as a reference of the work, once the author
    /// accepted the bible; a README, the folder's own index, her guides and the typed notes of a graph that the
    /// kit does not map stay archived.
    fn as_reference(&mut self, found: &super::scan::Found) -> bool {
        let name = found.rel.rsplit('/').next().unwrap_or_default();
        let is_extra = self
            .scan
            .extras
            .iter()
            .any(|extra| extra.rel == self.sp(&found.rel));
        let Some(text) = found.text.as_deref() else {
            return false;
        };
        if !found.rel.ends_with(".md")
            || found.rel == "index.md"
            || name.to_lowercase().starts_with("readme")
            || is_extra
            // A note of a graph the kit does not map (its front matter has a type) is not a text of hers.
            || vivarium_core::front_field(text, "type").is_some()
            || !accepted(self.record, GroupKind::Bible)
        {
            return false;
        }
        let title = vivarium_core::front_field(text, "title")
            .or_else(|| vivarium_core::heading(text))
            .unwrap_or_else(|| vivarium_core::work_title(name.strip_suffix(".md").unwrap_or(name)));
        let name = self.record.name_of(&format!("bible:{}", found.rel), &title);
        let (_, write) = self.root_write("Reference", &name, &found.rel, RootBody::AfterHeading);
        // The original goes to the archive in a step of its own, before anything is made, so that a text
        // named like something the conversion makes (an old `outline.md`) is out of the way first.
        self.units.push(Unit {
            to: Vec::new(),
            label: format!("Referencias · {name}"),
            moves: vec![self.sp(&found.rel)],
            writes: Vec::new(),
        });
        self.units.push(Unit {
            to: Vec::new(),
            label: format!("Referencias · {name}"),
            moves: Vec::new(),
            writes: vec![write],
        });
        true
    }

    /// A transcript becomes a canon document of the work, and its original goes to the archive as it is.
    /// What cannot be read as a transcript is archived and left for the author's hand, as any other file.
    fn canon_of(&mut self, rel: &str) {
        let read = fs::read(self.space.join(self.sp(rel)))
            .ok()
            .and_then(|bytes| String::from_utf8(bytes).ok());
        let (Some(text), Some(format)) = (read, vivarium_core::CanonFormat::of(rel)) else {
            return self.archive_as_it_is(rel);
        };
        let stem = std::path::Path::new(rel)
            .file_stem()
            .and_then(|stem| stem.to_str())
            .map(slug)
            .filter(|stem| !stem.is_empty())
            .unwrap_or_else(|| "canon".to_owned());
        let kept = archive_of(self.folder, &self.sp(rel));
        let kept = kept
            .strip_prefix(&format!("{}/", self.folder))
            .unwrap_or(&kept);
        let made = vivarium_core::import_canon(&text, format, &stem.replace('-', " "), Some(kept));
        let target = self.taken.unique(format!("canon/{stem}.md"));
        self.units.push(Unit {
            to: Vec::new(),
            label: format!("Canon · {stem}"),
            moves: vec![self.sp(rel)],
            writes: vec![Write {
                target: self.sp(&target),
                make: Make::Text {
                    text: made.markdown,
                },
            }],
        });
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
}

impl Planner<'_> {
    /// The roots two sources made of the same thing are one: the relationships between the same two
    /// characters, and the references with the same name. What the later ones say goes after what the first
    /// one says, under the name of its file, and the later ones are not made.
    fn merge_same_roots(&mut self) {
        let mut first: BTreeMap<String, (usize, usize)> = BTreeMap::new();
        let mut folds: Vec<((usize, usize), (usize, usize))> = Vec::new();
        for (unit, step) in self.units.iter().enumerate() {
            for (at, write) in step.writes.iter().enumerate() {
                let Some(key) = same_root_key(&write.make) else {
                    continue;
                };
                match first.get(&key) {
                    Some(into) => folds.push(((unit, at), *into)),
                    None => {
                        first.insert(key, (unit, at));
                    }
                }
            }
        }
        for (from, into) in &folds {
            self.fold_root(*from, *into);
        }
        let mut gone: Vec<(usize, usize)> = folds.into_iter().map(|(from, _)| from).collect();
        gone.sort_unstable_by(|a, b| b.cmp(a));
        for (unit, at) in gone {
            self.units[unit].writes.remove(at);
        }
    }

    /// What the root at `from` says goes into the root at `into`, after what it says.
    fn fold_root(&mut self, from: (usize, usize), into: (usize, usize)) {
        let made = self
            .units
            .get(from.0)
            .and_then(|step| step.writes.get(from.1))
            .map(|write| write.make.clone());
        let Some(Make::Root {
            source,
            body,
            more,
            bonds,
            ..
        }) = made
        else {
            return;
        };
        let part = self.more_of(source, body);
        if let Some(Make::Root {
            more: held,
            bonds: held_bonds,
            ..
        }) = self
            .units
            .get_mut(into.0)
            .and_then(|step| step.writes.get_mut(into.1))
            .map(|write| &mut write.make)
        {
            held.push(part);
            held.extend(more);
            held_bonds.extend(bonds);
        }
    }

    /// The table of «who knows what» of a file of the bible: one Secret root for each row, with who knows it
    /// and who does not as the roots' own lines. There is no copy of it in the notebook: the work's view of
    /// who knows what is computed from these roots.
    fn knowledge_entries(&mut self, file: &str, text: &str) {
        let mut writes = Vec::new();
        let mut pending = Vec::new();
        for section in vivarium_core::sections(text, 0)
            .iter()
            .filter(|section| plan::is_knowledge_section(&section.title, self.kit))
        {
            for row in vivarium_core::rows_of(text, section.body.0, section.body.1) {
                let (cells, rest) = self.knowledge_row(&row);
                let body = RootBody::Text { text: rest };
                let (_, write) = self.root_write("Secret", &row.name, file, body);
                pending.push(Pending {
                    at: (self.units.len(), writes.len()),
                    kind: "Secret",
                    between: Vec::new(),
                    know: Vec::new(),
                    not_know: Vec::new(),
                    cells,
                    name: row.name.clone(),
                    guessed: false,
                });
                writes.push(write);
            }
        }
        if !writes.is_empty() {
            self.pending.extend(pending);
            self.units.push(Unit {
                to: Vec::new(),
                label: "Descubrimientos".to_owned(),
                moves: Vec::new(),
                writes,
            });
        }
    }

    /// What a row of that table says: its cells about who knows, and the rest of its columns as the text.
    fn knowledge_row(&self, row: &vivarium_core::Row) -> (Vec<KnowledgeCell>, String) {
        let words = &self.kit.bring_in;
        let is = |wanted: &[String], column: &str| {
            wanted
                .iter()
                .any(|word| plan::fold(word) == plan::fold(column))
        };
        let mut cells = Vec::new();
        let mut rest = Vec::new();
        for (column, value) in &row.fields {
            let said = format!("**{column}.** {value}");
            let knows = is(&words.known_columns, column);
            if knows || is(&words.unknown_columns, column) {
                let names = names_in(value);
                cells.push(KnowledgeCell { knows, names, said });
            } else {
                rest.push(said);
            }
        }
        (cells, rest.join("\n\n"))
    }

    /// Reads the cells of a secret's row now that every character is planned. A cell that is a list of names says who
    /// knows; any other («Lena, desde el capítulo 2») is the author's words about it, and nobody is made to know a
    /// thing from them. Returns the text of every cell the fields do not say whole: her words, and the lists with a
    /// name no root answers to.
    fn read_cells(&self, pending: &mut Pending) -> String {
        let mut said = Vec::new();
        for cell in std::mem::take(&mut pending.cells) {
            let found = |name: &String| self.character_named(name).is_some();
            if !cell.names.iter().all(found) {
                said.push(cell.said);
            }
            if !cell.names.iter().all(|name| found(name) || is_name(name)) {
                continue;
            }
            if cell.knows {
                pending.know.extend(cell.names);
            } else {
                pending.not_know.extend(cell.names);
            }
        }
        said.join("\n\n")
    }

    /// The rules a guide says are already decided, one decision of the notebook for each row of its table.
    fn decided_rules(&mut self) {
        if !accepted(self.record, GroupKind::Documents) {
            return;
        }
        let Some(config) = crate::kit::decisions(self.kit) else {
            return;
        };
        let kind = config.decision_kind();
        let mut writes = Vec::new();
        for found in self.scan.of(Role::Guide) {
            let Some(text) = found.text.as_deref() else {
                continue;
            };
            let Some(section) = section_named(text, &self.kit.bring_in.decided_sections) else {
                continue;
            };
            for row in vivarium_core::rows_of(text, section.body.0, section.body.1) {
                let rule: Vec<&str> = row.fields.iter().map(|(_, value)| value.as_str()).collect();
                let rule = rule.join(" ");
                let mut lines = Vec::new();
                if let Some(day) = vivarium_core::day_in(&rule, &self.kit.bring_in.retired.months) {
                    lines.push(format!("{}: {}", config.decided_on, quote(&day)));
                }
                lines.push(format!("{}: {}", config.decision, quote(&rule)));
                lines.push(format!(
                    "{}: {}",
                    config.state,
                    self.state_of(&[&rule, &row.name])
                ));
                lines.push(format!(
                    "{}: {}",
                    config.notebook.origin,
                    quote(&format!("{}/{}", self.folder, found.rel))
                ));
                writes.push(self.notebook_write(&kind, &row.name, lines, (&rule, &found.rel)));
            }
        }
        if !writes.is_empty() {
            self.units.push(Unit {
                to: Vec::new(),
                label: "Reglas ya decididas".to_owned(),
                moves: Vec::new(),
                writes,
            });
        }
    }

    /// The state a decision has: decided, unless the words say it is only proposed.
    fn state_of(&self, texts: &[&str]) -> &str {
        let words = &self.kit.bring_in;
        let said = texts.iter().any(|text| {
            let text = text.to_lowercase();
            words
                .proposal_words
                .iter()
                .any(|word| text.contains(&word.to_lowercase()))
        });
        if said && !words.proposal_state.is_empty() {
            &words.proposal_state
        } else {
            "decidida"
        }
    }

    /// One entry of the notebook.
    fn notebook_write(
        &mut self,
        kind: &crate::notebook::KindDef,
        title: &str,
        lines: Vec<String>,
        (body, source): (&str, &str),
    ) -> Write {
        let text = root_file(&RootSpec {
            kind: &kind.type_id,
            title,
            draft: false,
            lines,
            sources: Vec::new(),
            body,
        });
        let target = self.taken.unique(format!(
            "{}/{}/{}.md",
            crate::notebook::FOLDER,
            kind.folder,
            slug(title)
        ));
        Write {
            target: self.sp(&target),
            make: Make::Moved {
                text,
                source: self.sp(source),
                whole: false,
                claims: Vec::new(),
            },
        }
    }
}

/// What makes two roots the same one: a relationship is its two characters, a reference is its name.
fn same_root_key(make: &Make) -> Option<String> {
    let Make::Root {
        kind, title, lines, ..
    } = make
    else {
        return None;
    };
    match kind.as_str() {
        "Relationship" => lines
            .iter()
            .find(|line| line.starts_with("x-vivarium-between"))
            .map(|line| format!("relationship:{line}")),
        "Reference" => Some(format!("reference:{}", title.trim().to_lowercase())),
        _ => None,
    }
}

impl Planner<'_> {
    /// The files of hers that stay where they are and point at something the conversion moves: their links
    /// follow it, and nothing else of them changes.
    fn relink_beside(&mut self) {
        let mut files = Vec::new();
        collect_markdown(self.space, "", self.folder, &mut files);
        let made = relinks(self.space, self.folder, &files, &self.units);
        self.units.extend(made);
    }
}

/// A unit for each of these files of hers that has a link to something the units move, with the links as they
/// will be. A file that is itself moved is left to the unit that moves it.
pub(crate) fn relinks(space: &Path, folder: &str, files: &[String], units: &[Unit]) -> Vec<Unit> {
    let moved: BTreeSet<String> = units
        .iter()
        .flat_map(|unit| unit.moves.iter().map(|rel| super::scan::nfc(rel)))
        .collect();
    let mut made = Vec::new();
    for rel in files {
        if moved.contains(&super::scan::nfc(rel)) {
            continue;
        }
        let Ok(text) = fs::read_to_string(space.join(rel)) else {
            continue;
        };
        let ctx = links::Ctx {
            space,
            source: rel,
            to_dir: rel.rsplit_once('/').map_or("", |(dir, _)| dir),
            within: false,
            folder,
            moved: units,
        };
        let linked = links::rewrite(&text, &ctx);
        if linked != text {
            made.push(Unit {
                to: Vec::new(),
                label: format!("Enlaces · {rel}"),
                moves: Vec::new(),
                writes: vec![Write {
                    target: rel.clone(),
                    make: Make::Rewrite {
                        base: hash_of(&text),
                        text: linked,
                    },
                }],
            });
        }
    }
    made
}

/// The Markdown files of the space outside the work's folder, its archive and what is hidden.
pub(crate) fn collect_markdown(space: &Path, rel: &str, folder: &str, out: &mut Vec<String>) {
    let Ok(entries) = fs::read_dir(space.join(rel)) else {
        return;
    };
    let mut names: Vec<(String, bool)> = entries
        .flatten()
        .filter_map(|entry| {
            let name = entry.file_name().to_string_lossy().into_owned();
            let kind = entry.file_type().ok()?;
            (!kind.is_symlink()).then_some((name, kind.is_dir()))
        })
        .collect();
    names.sort();
    for (name, is_dir) in names {
        let path = if rel.is_empty() {
            name.clone()
        } else {
            format!("{rel}/{name}")
        };
        if skipped_for_links(&name, &path, folder, rel.is_empty()) {
            continue;
        }
        if is_dir {
            collect_markdown(space, &path, folder, out);
        } else if name.ends_with(".md") {
            out.push(path);
        }
    }
}

/// Whether a name is left out of the files whose links follow what moved: what is hidden, the work's own
/// folder, archives, and what the conversion never touches.
fn skipped_for_links(name: &str, path: &str, folder: &str, at_top: bool) -> bool {
    name.starts_with('.')
        || path == folder
        || matches!(name, "node_modules" | "archive")
        || super::scan::untouched(name, at_top)
}

impl Planner<'_> {
    /// The links the author declared («Name: label») become the root's `x-vivarium-links`, each one to the root
    /// the name stands for: by its title or one of its aliases, or else by its first name when only one root has
    /// it. A name nothing answers to is not invented: it is reported.
    fn resolve_bonds(&mut self) {
        let index: Vec<(Vec<String>, String)> = self
            .units
            .iter()
            .flat_map(|unit| &unit.writes)
            .filter_map(|write| match &write.make {
                Make::Root { title, aliases, .. } => Some((
                    std::iter::once(title)
                        .chain(aliases)
                        .map(|name| name.trim().to_lowercase())
                        .collect(),
                    work_path(self.folder, &write.target),
                )),
                _ => None,
            })
            .collect();
        let mut unresolved = Vec::new();
        for unit in &mut self.units {
            for write in &mut unit.writes {
                let Make::Root {
                    title,
                    lines,
                    bonds,
                    ..
                } = &mut write.make
                else {
                    continue;
                };
                let mut made = Vec::new();
                for bond in std::mem::take(bonds) {
                    let (name, label) = bond.split_once(':').unwrap_or((&bond, ""));
                    match root_named(&index, name) {
                        Some(to) => made.push(format!(
                            "  - to: {}\n    label: {}",
                            quote(&to),
                            quote(label.trim())
                        )),
                        None => unresolved.push(format!("{title}: {}", name.trim())),
                    }
                }
                if !made.is_empty() {
                    lines.push(format!("x-vivarium-links:\n{}", made.join("\n")));
                }
            }
        }
        self.unresolved.extend(unresolved);
    }
}

/// A path inside the work, with the leading slash the work's own links have.
fn work_path(folder: &str, target: &str) -> String {
    format!(
        "/{}",
        target.strip_prefix(&format!("{folder}/")).unwrap_or(target)
    )
}

/// The root a name stands for: the one with that title or alias, or else the only one whose first name it is.
fn root_named(index: &[(Vec<String>, String)], name: &str) -> Option<String> {
    let name = name.trim().to_lowercase();
    let exact: Vec<&String> = index
        .iter()
        .filter(|(names, _)| names.contains(&name))
        .map(|(_, to)| to)
        .collect();
    if let [one] = exact.as_slice() {
        return Some((*one).clone());
    }
    if !exact.is_empty() {
        return None;
    }
    let first: Vec<&String> = index
        .iter()
        .filter(|(names, _)| {
            names
                .iter()
                .any(|full| full.split_whitespace().next() == Some(name.as_str()))
        })
        .map(|(_, to)| to)
        .collect();
    match first.as_slice() {
        [one] => Some((*one).clone()),
        _ => None,
    }
}

impl Planner<'_> {
    /// A reference made of one part for each character gives each part to its character, so that what is said
    /// of someone is in one place: its rows and subsections go into the character's root under the name of the
    /// reference, and the reference keeps the rest and a link to each.
    fn distribute_per_character(&mut self) {
        let mut found: Vec<(usize, usize)> = Vec::new();
        for (unit, step) in self.units.iter().enumerate() {
            for (at, write) in step.writes.iter().enumerate() {
                if matches!(&write.make, Make::Root { kind, body: RootBody::Span { .. }, .. } if kind == "Reference")
                {
                    found.push((unit, at));
                }
            }
        }
        for (unit, at) in found {
            self.distribute_one(unit, at);
        }
    }

    /// The character a name is among those planned, by one of its names or else by its first name when
    /// no other has it: one only.
    fn character_exactly(&self, name: &str) -> Option<usize> {
        let name = name.trim().to_lowercase();
        let planned = |at: &usize| self.characters[*at].at.is_some();
        let only = |found: Vec<usize>| match found.as_slice() {
            [one] => Some(*one),
            _ => None,
        };
        let by_name: Vec<usize> = (0..self.characters.len())
            .filter(planned)
            .filter(|&at| self.characters[at].names.contains(&name))
            .collect();
        if !by_name.is_empty() {
            return only(by_name);
        }
        only(
            (0..self.characters.len())
                .filter(planned)
                .filter(|&at| {
                    self.characters[at]
                        .names
                        .iter()
                        .any(|full| full.split_whitespace().next() == Some(name.as_str()))
                })
                .collect(),
        )
    }

    /// The source, the title and the text of a reference that is a range of a file.
    fn reference_range(&self, unit: usize, at: usize) -> Option<(String, String, String)> {
        let Some(Make::Root {
            source,
            title,
            body: RootBody::Span { start, end, .. },
            ..
        }) = self.units[unit]
            .writes
            .get(at)
            .map(|write| write.make.clone())
        else {
            return None;
        };
        let rel = source
            .strip_prefix(&format!("{}/", self.folder))
            .unwrap_or(&source);
        let span = self
            .scan
            .find(rel)
            .and_then(|found| found.text.as_deref())
            .and_then(|text| text.get(start..end))?
            .to_owned();
        Some((source, title, span))
    }

    fn distribute_one(&mut self, unit: usize, at: usize) {
        let Some((source, title, span)) = self.reference_range(unit, at) else {
            return;
        };
        let out = per_character::split(&span, &|name| self.character_exactly(name));
        if out.parts.len() < 2 {
            return;
        }
        let mut who: Vec<usize> = Vec::new();
        for (character, content) in &out.parts {
            self.give_to(*character, &source, &title, content);
            if !who.contains(character) {
                who.push(*character);
            }
        }
        let rest = format!(
            "{}\n\n**En cada personaje, «{title}»:**\n\n{}\n",
            out.rest.trim_end(),
            self.links_to(&who, &title).join("\n")
        );
        if let Some(Make::Root { body, .. }) = self.units[unit]
            .writes
            .get_mut(at)
            .map(|write| &mut write.make)
        {
            *body = RootBody::Text { text: rest };
        }
    }

    /// A line for each character, linking to what the reference says of it.
    fn links_to(&self, who: &[usize], title: &str) -> Vec<String> {
        who.iter()
            .map(|&character| {
                let to = relative("roots/references", &self.characters[character].target);
                let name = self.characters[character]
                    .names
                    .first()
                    .cloned()
                    .unwrap_or_default();
                format!("- [{name}]({to}#{})", slug(title))
            })
            .collect()
    }

    /// Adds what a reference says of a character to the character's root, under a heading of its own.
    fn give_to(&mut self, character: usize, source: &str, title: &str, content: &str) {
        let Some((unit, at)) = self.characters[character].at else {
            return;
        };
        let heading = format!("\n\n## {title}\n\n");
        if let Some(Make::Root { more, .. }) = self
            .units
            .get_mut(unit)
            .and_then(|step| step.writes.get_mut(at))
            .map(|write| &mut write.make)
        {
            // What the same reference says again of the same character goes under the same heading.
            let held = more.iter_mut().find_map(|part| match &mut part.body {
                RootBody::Text { text } if part.source == source && text.starts_with(&heading) => {
                    Some(text)
                }
                _ => None,
            });
            match held {
                Some(text) => text.push_str(&format!("\n{content}\n")),
                None => more.push(RootMore {
                    source: source.to_owned(),
                    body: RootBody::Text {
                        text: format!("{heading}{content}\n"),
                    },
                    label: String::new(),
                }),
            }
        }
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

struct AiRoot<'a> {
    noun: &'a str,
    folder: &'a str,
    name: &'a str,
    item: &'a AiItem,
    label: Option<String>,
    characters: &'a [(Vec<String>, String)],
    parts: &'a [(String, String)],
    archived: &'a str,
}

impl AiRoot<'_> {
    /// The root made for a character of the bible, as a link from the roots' folder.
    fn resolve(&self, who: &str) -> Option<String> {
        let who = who.to_lowercase();
        self.characters
            .iter()
            .find(|(names, _)| names.contains(&who))
            .map(|(_, target)| relative(self.folder, target))
    }

    /// The branch made from a part of the manuscript, as a link from the roots' folder. A file that holds
    /// many stands for its first part.
    fn part(&self, legacy: &str) -> Option<String> {
        self.parts
            .iter()
            .find(|(known, _)| known == legacy)
            .or_else(|| {
                self.parts
                    .iter()
                    .find(|(known, _)| known.starts_with(&format!("{legacy}#")))
            })
            .map(|(_, target)| relative(self.folder, target))
    }

    /// The lines that say who knows a secret, and since which part.
    fn known_by(&self) -> Vec<String> {
        self.item
            .known_by
            .iter()
            .filter_map(|known| {
                let who = self.resolve(&known.who)?;
                let since = match known.since.as_deref() {
                    None | Some("always") => Some("always".to_owned()),
                    Some(legacy) => self.part(legacy),
                };
                Some(since.map_or_else(
                    || format!("  - who: {who}"),
                    |since| format!("  - who: {who}\n    since: {since}"),
                ))
            })
            .collect()
    }
}

fn ai_root(root: &AiRoot<'_>) -> String {
    let mut lines = Vec::new();
    if let [first, second] = root.item.between.as_slice()
        && let (Some(a), Some(b)) = (root.resolve(first), root.resolve(second))
    {
        lines.push(format!("x-vivarium-between:\n  - {a}\n  - {b}"));
    }
    if let Some(label) = &root.label {
        lines.push(format!("x-vivarium-label: {}", quote(label)));
    }
    let known = root.known_by();
    if !known.is_empty() {
        lines.push(format!("x-vivarium-known-by:\n{}", known.join("\n")));
    }
    let mut sources = Vec::new();
    if let Some(legacy) = &root.item.draft_from
        && let Some(link) = root.part(legacy)
    {
        sources.push(link);
    }
    sources.push(relative(root.folder, root.archived));
    root_file(&RootSpec {
        kind: root.noun,
        title: root.name,
        draft: root.item.draft_from.is_some(),
        lines,
        sources,
        body: &root.item.quote,
    })
}

/// The list of the originals in the archive and what replaces each one.
pub(super) fn archive_index(folder: &str, units: &[Unit]) -> Unit {
    let archive = format!("{folder}/archive");
    let mut text = String::from(
        "---\ntype: Reference\ntitle: \"Originales archivados\"\nstatus: deprecated\n---\n\n# Originales archivados\n\nLo que había en la carpeta antes de traerla a Vivarium, tal como estaba, y lo que lo sustituye.\n\n",
    );
    for unit in units {
        for original in &unit.moves {
            let kept = destination(units, folder, original);
            let link = relative(&archive, &kept);
            let shown = kept
                .strip_prefix(&format!("{archive}/"))
                .unwrap_or(&kept)
                .to_owned();
            text.push_str(&format!("- [{shown}]({link})"));
            let replaced: Vec<String> = unit
                .writes
                .iter()
                .map(|write| {
                    let link = relative(&archive, &write.target);
                    format!(
                        "[{}]({link})",
                        write
                            .target
                            .strip_prefix(&format!("{folder}/"))
                            .unwrap_or(&write.target)
                    )
                })
                .collect();
            if !replaced.is_empty() {
                text.push_str(" → ");
                text.push_str(&replaced.join(", "));
            }
            text.push('\n');
        }
    }
    Unit {
        to: Vec::new(),
        label: "Archivo".to_owned(),
        moves: Vec::new(),
        writes: vec![Write {
            target: format!("{archive}/index.md"),
            make: Make::Text { text },
        }],
    }
}

fn read_source(space: &Path, folder: &str, moved: &[Unit], source: &str) -> io::Result<Vec<u8>> {
    match fs::read(space.join(source)) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            fs::read(space.join(destination(moved, folder, source)))
        }
        other => other,
    }
}

fn read_text(space: &Path, folder: &str, moved: &[Unit], source: &str) -> io::Result<String> {
    String::from_utf8(read_source(space, folder, moved, source)?).map_err(io::Error::other)
}

/// The bytes of one range of a source, once the source is known to be the one the range was taken from.
fn source_bytes(
    space: &Path,
    folder: &str,
    moved: &[Unit],
    source: &str,
    hash: &str,
) -> io::Result<String> {
    let text = read_text(space, folder, moved, source)?;
    if hash_of(&text) != hash {
        return Err(io::Error::other("the source changed since it was read"));
    }
    Ok(text)
}

fn aliases_line(aliases: &[String]) -> Option<String> {
    (!aliases.is_empty()).then(|| {
        let items: Vec<String> = aliases
            .iter()
            .map(|alias| format!("  - {}", quote(alias)))
            .collect();
        format!("x-vivarium-alias:\n{}", items.join("\n"))
    })
}

/// A root made of a file of the bible, of a section of one or of a note of a graph, with what the other
/// sources of the same thing say after it: each one after a rule and the name of its file.
fn render_root(
    space: &Path,
    folder: &str,
    moved: &[Unit],
    root: &RootMake<'_>,
) -> io::Result<Vec<u8>> {
    let dir = format!("roots/{}", root.folder);
    let (sources, prose) = root_prose(space, folder, moved, root, &dir)?;
    let (sheet, prose) = sheet_front(root.kit, root.kind, root.lines, &prose);
    let mut lines = root.lines.to_vec();
    lines.extend(sheet);
    lines.extend(aliases_line(root.aliases));
    Ok(root_file(&RootSpec {
        kind: root.kind,
        title: root.title,
        draft: false,
        lines,
        sources,
        body: &prose,
    })
    .into_bytes())
}

/// The text of a root, with what each other source says of it after a rule, and the files it is made of.
fn root_prose(
    space: &Path,
    folder: &str,
    moved: &[Unit],
    root: &RootMake<'_>,
    dir: &str,
) -> io::Result<(Vec<String>, String)> {
    let mut sources = Vec::new();
    let mut prose = String::new();
    let parts = std::iter::once((root.source, root.body, "")).chain(
        root.more
            .iter()
            .map(|part| (part.source.as_str(), &part.body, part.label.as_str())),
    );
    for (source, body, label) in parts {
        let archived = destination(moved, folder, source);
        let archived = archived
            .strip_prefix(&format!("{folder}/"))
            .unwrap_or(source);
        let said = relative(dir, archived);
        if !sources.contains(&said) {
            sources.push(said);
        }
        let said = body_of_root(space, folder, moved, source, body)?;
        let ctx = links::Ctx {
            space,
            source,
            to_dir: dir,
            within: true,
            folder,
            moved,
        };
        if !label.is_empty() {
            prose.push_str(&format!("\n\n---\n\n**{label}**\n\n"));
        }
        prose.push_str(&links::rewrite(&said, &ctx));
    }
    Ok((sources, prose))
}

/// What one source says, as the root takes it.
fn body_of_root(
    space: &Path,
    folder: &str,
    moved: &[Unit],
    source: &str,
    body: &RootBody,
) -> io::Result<String> {
    Ok(match body {
        RootBody::AfterHeading => {
            after_heading(&read_text(space, folder, moved, source)?).to_owned()
        }
        RootBody::Described { description } => format!(
            "{description}\n\n{}",
            after_heading(&read_text(space, folder, moved, source)?).trim_start()
        ),
        RootBody::Span { start, end, hash } => {
            source_bytes(space, folder, moved, source, hash)?[*start..*end].to_owned()
        }
        RootBody::Text { text } => text.clone(),
    })
}

/// What a root is made of, as `render_root` reads it.
struct RootMake<'a> {
    kind: &'a str,
    folder: &'a str,
    title: &'a str,
    source: &'a str,
    aliases: &'a [String],
    lines: &'a [String],
    body: &'a RootBody,
    more: &'a [RootMore],
    kit: &'a str,
}

/// The folder a file of the work is in, relative to the work's own folder.
fn dir_in_work<'a>(folder: &str, target: &'a str) -> &'a str {
    let inside = target.strip_prefix(&format!("{folder}/")).unwrap_or(target);
    inside.rsplit_once('/').map_or("", |(dir, _)| dir)
}

/// A file made of ranges of one file and text written when the conversion was planned.
fn render_compose(
    space: &Path,
    folder: &str,
    moved: &[Unit],
    source: &str,
    hash: &str,
    pieces: &[Piece],
) -> io::Result<Vec<u8>> {
    let text = source_bytes(space, folder, moved, source, hash)?;
    let made: String = pieces
        .iter()
        .map(|piece| match piece {
            Piece::Text { text } => text.clone(),
            Piece::Source { start, end } => text[*start..*end].to_owned(),
            Piece::Plain { start, end } => plain_comment(&text[*start..*end]),
        })
        .collect();
    Ok(made.into_bytes())
}

/// What a comment says, as a paragraph of its own: `<!-- nota: Publicada el 1 de diciembre. -->` is
/// «Publicada el 1 de diciembre.».
fn plain_comment(comment: &str) -> String {
    let inner = comment
        .trim()
        .strip_prefix("<!--")
        .and_then(|rest| rest.trim_end().strip_suffix("-->"))
        .unwrap_or(comment)
        .trim();
    let said = inner
        .get(..5)
        .filter(|head| head.eq_ignore_ascii_case("nota:"))
        .map_or(inner, |_| inner[5..].trim());
    format!("{said}\n\n")
}

/// The file of a part kept as the author kept it, with the front matter of the work.
fn part_file(text: &str, make: &Make) -> Vec<u8> {
    let Make::Part {
        title,
        order,
        published,
        label,
        level,
        named,
        approved,
        planned,
        ..
    } = make
    else {
        return Vec::new();
    };
    branch_file(&BranchSpec {
        due: None,
        level,
        title,
        order: *order,
        published: published.as_deref(),
        approved: *approved,
        planned: planned.as_deref(),
        label: label.as_deref(),
        named: *named,
        number: None,
        body: &vivarium_core::mark_breaks(read_part(text).body, title),
    })
    .into_bytes()
}

/// The file of a root, from what the conversion planned of it.
fn render_made_root(
    space: &Path,
    folder: &str,
    moved: &[Unit],
    make: &Make,
) -> io::Result<Vec<u8>> {
    let Make::Root {
        kind,
        folder: root_folder,
        title,
        source,
        aliases,
        lines,
        body,
        more,
        kit,
        ..
    } = make
    else {
        return Ok(Vec::new());
    };
    render_root(
        space,
        folder,
        moved,
        &RootMake {
            kind,
            folder: root_folder,
            title,
            source,
            aliases,
            lines,
            body,
            more,
            kit,
        },
    )
}

/// A file made of ranges of one file: with its links where they are now when it is a plan or a note.
fn render_composed(at: &Landing<'_>, make: &Make) -> io::Result<Vec<u8>> {
    let Make::Compose {
        source,
        hash,
        pieces,
        links: follow,
    } = make
    else {
        return Ok(Vec::new());
    };
    let text = render_compose(at.space, at.folder, at.moved, source, hash, pieces)?;
    Ok(if *follow {
        at.follow(&String::from_utf8_lossy(&text), source)
            .into_bytes()
    } else {
        text
    })
}

/// Where a file goes, and what it may look at to say where its links go.
struct Landing<'a> {
    space: &'a Path,
    folder: &'a str,
    moved: &'a [Unit],
    target: &'a str,
}

impl Landing<'_> {
    /// The text of a file made of `source`, with its links where they are now.
    fn follow(&self, text: &str, source: &str) -> String {
        let ctx = links::Ctx {
            space: self.space,
            source,
            to_dir: dir_in_work(self.folder, self.target),
            within: self.target.starts_with(&format!("{}/", self.folder)),
            folder: self.folder,
            moved: self.moved,
        };
        links::rewrite(text, &ctx)
    }
}

pub(super) fn render(
    space: &Path,
    folder: &str,
    moved: &[Unit],
    target: &str,
    make: &Make,
) -> io::Result<Vec<u8>> {
    let at = Landing {
        space,
        folder,
        moved,
        target,
    };
    match make {
        Make::Existing => Ok(Vec::new()),
        Make::Rewrite { text, .. } | Make::Text { text } => Ok(text.clone().into_bytes()),
        Make::Moved { text, source, .. } => Ok(at.follow(text, source).into_bytes()),
        Make::Raw { source } => read_source(space, folder, moved, source),
        Make::Root { .. } => render_made_root(space, folder, moved, make),
        Make::Compose { .. } => render_composed(&at, make),
        Make::Part { source, .. } => {
            let text = read_text(space, folder, moved, source)?;
            Ok(part_file(&text, make))
        }
        Make::Document { kind, source } => {
            let text = read_text(space, folder, moved, source)?;
            Ok(document_file(kind, &at.follow(&text, source)).into_bytes())
        }
    }
}

/// What a unit did the time it ran.
#[derive(Default)]
pub(crate) struct Did {
    pub(crate) created: Vec<String>,
    pub(crate) archived: Vec<String>,
    /// The hash of every file the unit has made, as it made it.
    pub(crate) written: Vec<(String, String)>,
}

/// Does the unit, finding what an earlier run of it already did and leaving that as it is.
pub(crate) fn run(
    store: &mut Store,
    space: &Path,
    folder: &str,
    units: &[Unit],
    unit: &Unit,
) -> Result<Did, MigrationProblem> {
    let failed = |_: io::Error| MigrationProblem::Failed;
    let mut did = Did::default();
    for original in &unit.moves {
        let from = space.join(original);
        let to = space.join(destination(units, folder, original));
        if fs::symlink_metadata(&from).is_ok()
            && !replaced_already(space, folder, units, unit, original)
        {
            store.archive(&from, &to).map_err(failed)?;
            remove_emptied_folders(space, folder, original);
            did.archived.push(original.clone());
        }
    }
    for write in unit.writes.iter().filter(|write| write.make.makes_a_file()) {
        make(store, space, folder, units, write, &mut did)?;
    }
    Ok(did)
}

/// Removes the folders an archived original left empty, from the one it was in up to, but not including,
/// the work's own folder or the space. A folder with anything in it stays.
fn remove_emptied_folders(space: &Path, folder: &str, original: &str) {
    let mut dir = Path::new(original).parent();
    while let Some(rel) = dir {
        if rel.as_os_str().is_empty() || rel == Path::new(folder) {
            break;
        }
        if !matches!(store::remove_empty_dir(&space.join(rel)), Ok(true)) {
            break;
        }
        dir = rel.parent();
    }
}

/// Whether a file the unit replaces was already archived by an earlier run, which then made the file
/// that stands in its place: the file there now is the new one and must not follow the old one.
fn replaced_already(
    space: &Path,
    folder: &str,
    units: &[Unit],
    unit: &Unit,
    original: &str,
) -> bool {
    unit.writes.iter().any(|write| write.target == original)
        && fs::symlink_metadata(space.join(destination(units, folder, original))).is_ok()
}

/// Makes one file, unless an earlier run already made it exactly so.
fn make(
    store: &mut Store,
    space: &Path,
    folder: &str,
    units: &[Unit],
    write: &Write,
    did: &mut Did,
) -> Result<(), MigrationProblem> {
    let failed = |_: io::Error| MigrationProblem::Failed;
    let bytes = render(space, folder, units, &write.target, &write.make).map_err(failed)?;
    let bytes = in_the_new_format(folder, write, bytes);
    let path = space.join(&write.target);
    if let Make::Rewrite { base, .. } = &write.make {
        return rewrite_in_place(store, &path, &bytes, (write, base), did);
    }
    made_new(store, &path, &bytes, write, did)?;
    keep_the_time(space, folder, units, write);
    Ok(())
}

/// A root the conversion makes is born in the new format, like any other new root.
fn in_the_new_format(folder: &str, write: &Write, bytes: Vec<u8>) -> Vec<u8> {
    let inside = write
        .target
        .strip_prefix(folder)
        .and_then(|rest| rest.strip_prefix('/'));
    let root = inside.is_some_and(|path| crate::roots::is_root_file(Path::new(path)));
    match std::str::from_utf8(&bytes) {
        Ok(text) if root && matches!(write.make, Make::Root { .. }) => {
            crate::roots::new_format(text).into_bytes()
        }
        _ => bytes,
    }
}

/// A branch made of a file of hers has the day that file was last changed, as a copy that keeps its times
/// would: what the conversion made is not what she changed last. A branch with no text of its own (a part the
/// guide lists) has the day of the file it was derived from.
fn keep_the_time(space: &Path, folder: &str, units: &[Unit], write: &Write) {
    let (Make::Compose { source, .. } | Make::Part { source, .. }) = &write.make else {
        return;
    };
    let Ok(modified) = read_source_path(space, folder, units, source)
        .and_then(fs::metadata)
        .and_then(|meta| meta.modified())
    else {
        return;
    };
    if let Ok(file) = fs::File::options()
        .write(true)
        .open(space.join(&write.target))
    {
        let _ = file.set_modified(modified);
    }
}

/// Where a source is now: where it was, or in the archive when it has been moved.
fn read_source_path(
    space: &Path,
    folder: &str,
    units: &[Unit],
    source: &str,
) -> io::Result<std::path::PathBuf> {
    let there = space.join(source);
    if fs::symlink_metadata(&there).is_ok() {
        return Ok(there);
    }
    Ok(space.join(destination(units, folder, source)))
}

/// A file the conversion makes: already there exactly so, or not there and made; anything else is in the way.
fn made_new(
    store: &mut Store,
    path: &Path,
    bytes: &[u8],
    write: &Write,
    did: &mut Did,
) -> Result<(), MigrationProblem> {
    let failed = |_: io::Error| MigrationProblem::Failed;
    match fs::read(path) {
        Ok(held) if held == bytes => {
            did.written.push((write.target.clone(), store::hash(&held)));
            Ok(())
        }
        Ok(_) => Err(MigrationProblem::Conflict),
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            if let Some(parent) = path.parent() {
                store::create_dir(parent).map_err(failed)?;
            }
            store.create(path, bytes).map_err(failed)?;
            did.created.push(write.target.clone());
            did.written.push((write.target.clone(), store::hash(bytes)));
            Ok(())
        }
        Err(error) => Err(failed(error)),
    }
}

/// Whether a path of the conversion goes through a link: a folder of the space that is a link would send
/// what the conversion writes or archives outside the folder.
fn through_link(space: &Path, rel: &str) -> bool {
    let mut at = space.to_path_buf();
    Path::new(rel).components().any(|part| {
        at.push(part);
        fs::symlink_metadata(&at).is_ok_and(|meta| meta.file_type().is_symlink())
    })
}

/// Puts the text with its links where they are now over the file of hers it was made from. A file she
/// changed since it was planned is left as it is.
fn rewrite_in_place(
    store: &mut Store,
    path: &Path,
    bytes: &[u8],
    (write, base): (&Write, &str),
    did: &mut Did,
) -> Result<(), MigrationProblem> {
    let failed = |_: io::Error| MigrationProblem::Failed;
    let held = fs::read(path).map_err(failed)?;
    if held == bytes {
        did.written.push((write.target.clone(), store::hash(bytes)));
    } else if store::hash(&held) == base {
        store
            .write(path, bytes, base)
            .map_err(|_| MigrationProblem::Conflict)?;
        did.written.push((write.target.clone(), store::hash(bytes)));
    }
    Ok(())
}

/// Whether the conversion cannot go through as planned: a file it would make is already there and is not the
/// original it replaces, or something it writes or archives would go through a link.
pub(crate) fn conflicts(space: &Path, units: &[Unit]) -> bool {
    let moved: BTreeSet<&str> = units
        .iter()
        .flat_map(|unit| unit.moves.iter().map(String::as_str))
        .collect();
    let in_the_way = units.iter().flat_map(|unit| &unit.writes).any(|write| {
        !moved.contains(write.target.as_str())
            && !matches!(write.make, Make::Rewrite { .. })
            && write.make.makes_a_file()
            && fs::symlink_metadata(space.join(&write.target)).is_ok()
    });
    in_the_way
        || units.iter().any(|unit| {
            unit.to.iter().any(|to| through_link(space, to))
                || unit
                    .writes
                    .iter()
                    .any(|write| through_link(space, &write.target))
        })
}

/// What the author practises now, for the «now» section of the guide brought in: what the last row of
/// the guide's practice log says comes next, with the day it was noted, or else the first paragraph of
/// the section the kit names for it («Qué practicar», «Dónde estás»).
fn practice_now_text(body: &str, words: &vivarium_core::BringIn) -> Option<String> {
    if let Some(next) = vivarium_core::practice_next(body, &words.practice_next_columns) {
        return Some(next.day.map_or_else(
            || next.text.clone(),
            |day| {
                format!(
                    "{}\n\n_{}_",
                    next.text,
                    words.practice_noted.replace("{date}", &day)
                )
            },
        ));
    }
    section_named(body, &words.practice_now_sections).and_then(|section| {
        body[section.body.0..section.body.1]
            .split("\n\n")
            .map(str::trim)
            .find(|paragraph| !paragraph.is_empty() && !paragraph.starts_with('#'))
            .map(|paragraph| {
                paragraph
                    .lines()
                    .map(str::trim)
                    .collect::<Vec<_>>()
                    .join(" ")
            })
    })
}

#[cfg(test)]
mod practice_tests {
    use super::practice_now_text;

    #[test]
    fn the_guide_brought_in_practises_what_its_log_says_comes_next_with_its_day()
    -> Result<(), crate::error::EngineError> {
        let kit = crate::kit::default_kit()?.kit;
        let guide = "# Guía\n\n## Dónde estás\n\nA 26 de noviembre, cuatro capítulos.\n\n## Bitácora de práctica\n\n| Parte | Qué salió | Qué sigue |\n| --- | --- | --- |\n| 6 · Aida (II) | 11 de diciembre: frenó. | En el capítulo 7, dejar que el gesto diga el tono. |\n";
        assert_eq!(
            practice_now_text(guide, &kit.bring_in).as_deref(),
            Some(
                "En el capítulo 7, dejar que el gesto diga el tono.\n\n_Anotado el 11 de diciembre_"
            )
        );
        // With no log, the section the kit names still says it, as before.
        assert_eq!(
            practice_now_text(
                "# Guía\n\n## Dónde estás\n\nA 26 de noviembre.\n",
                &kit.bring_in
            )
            .as_deref(),
            Some("A 26 de noviembre.")
        );
        Ok(())
    }
}
