//! The conversion as a list of units, each one a file of the author's current folder and what it becomes.
//! A unit can be done again after being done in part: what it already did is found and left as it is.

use std::collections::BTreeSet;
use std::fs;
use std::io;
use std::path::Path;

use serde::{Deserialize, Serialize};
use vivarium_core::{
    BranchSpec, Kit, RootSpec, after_heading, branch_file, document_file, index_file, numbered,
    quote, read_part, relative, root_file, slug, work_title,
};

use super::conflicts::{self, Found};
use super::plan::{self, accepted};
use super::record::{AiItem, Record};
use super::scan::{Role, Scan};
use super::view::{FileDecision, GroupKind, HandFile, HandReason, MigrationProblem};
use crate::store::{self, Store};

/// How a file the conversion makes gets its bytes.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "make", rename_all = "camelCase")]
pub(crate) enum Make {
    /// Text that was written when the conversion was planned.
    Text { text: String },
    /// A character root made of a profile of the bible.
    Character { source: String, title: String },
    /// A part made of a part of the manuscript.
    Part {
        source: String,
        title: String,
        order: u32,
        published: Option<String>,
    },
    /// The tone document.
    Tone { source: String },
    /// A copy of a file, byte for byte.
    Raw { source: String },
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
    pub(crate) writes: Vec<Write>,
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

/// Where an original goes: the same path under the folder's `archive/`.
pub(crate) fn archive_of(folder: &str, original: &str) -> String {
    let rest = original
        .strip_prefix(&format!("{folder}/"))
        .unwrap_or(original);
    format!("{folder}/archive/{rest}")
}

/// What the conversion is made of, and what it leaves for the author.
pub(crate) struct Built {
    pub(crate) units: Vec<Unit>,
    /// The files that are already there and that the author has to decide about.
    pub(crate) conflicts: Vec<Found>,
    pub(crate) by_hand: Vec<HandFile>,
    pub(crate) drafts: u32,
}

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

/// The conversion as it is planned, one kind of file at a time.
struct Planner<'a> {
    folder: &'a str,
    scan: &'a Scan,
    record: &'a Record,
    taken: Names,
    units: Vec<Unit>,
    by_hand: Vec<HandFile>,
    drafts: u32,
    characters: Vec<(String, String)>,
    parts: Vec<(String, String)>,
}

impl Planner<'_> {
    /// A path inside the folder, relative to the space.
    fn sp(&self, rel: &str) -> String {
        format!("{}/{rel}", self.folder)
    }

    fn characters(&mut self) {
        let ok = accepted(self.record, GroupKind::Characters);
        for found in self.scan.of(Role::Character) {
            if !ok {
                self.by_hand.push(left(&found.rel));
                continue;
            }
            let name = plan::character_name(found, self.record);
            let target = self
                .taken
                .unique(format!("roots/characters/{}.md", slug(&name)));
            self.characters.push((name.to_lowercase(), target.clone()));
            self.units.push(Unit {
                label: format!("Personajes · {name}"),
                moves: vec![self.sp(&found.rel)],
                writes: vec![Write {
                    target: self.sp(&target),
                    make: Make::Character {
                        source: self.sp(&found.rel),
                        title: name,
                    },
                }],
            });
        }
    }

    fn branches(&mut self, branches: &[plan::Branch]) {
        if !accepted(self.record, GroupKind::Branches) {
            let parts = self.scan.of(Role::Part).map(|found| left(&found.rel));
            self.by_hand.extend(parts);
            return;
        }
        for branch in branches {
            let target = self.taken.unique(branch.target.clone());
            let unit = match &branch.source {
                Some(source) => {
                    self.parts.push((branch.legacy.clone(), target.clone()));
                    self.part_unit(branch, source, &target)
                }
                None => self.level_unit(branch, &target),
            };
            self.units.push(unit);
        }
    }

    fn part_unit(&self, branch: &plan::Branch, source: &str, target: &str) -> Unit {
        Unit {
            label: format!("Ramas · {}", branch.title),
            moves: vec![self.sp(source)],
            writes: vec![Write {
                target: self.sp(target),
                make: Make::Part {
                    source: self.sp(source),
                    title: branch.title.clone(),
                    order: branch.order,
                    published: branch.published.clone(),
                },
            }],
        }
    }

    fn level_unit(&self, branch: &plan::Branch, target: &str) -> Unit {
        let text = branch_file(&BranchSpec {
            level: branch.level,
            title: &branch.title,
            order: branch.order,
            published: None,
            body: "",
        });
        Unit {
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
        for found in self.scan.of(role) {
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
        self.drafts += u32::from(item.draft_from.is_some());
        let text = ai_root(&AiRoot {
            noun,
            folder: folder_of,
            name: &name,
            item,
            label: self.record.label_of(&item.id, item.label.as_ref()),
            characters: &self.characters,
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
                label: "Tono".to_owned(),
                moves: vec![self.sp(&found.rel)],
                writes: vec![Write {
                    target: self.sp(&target),
                    make: Make::Tone {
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

    fn unrecognized(&mut self) {
        for found in self.scan.of(Role::Unrecognized) {
            self.archive_as_it_is(&found.rel);
        }
        for found in self.scan.of(Role::Unreadable) {
            match self.record.unreadable_decision(&found.rel) {
                Some(FileDecision::Archive) => self.archive_as_it_is(&found.rel),
                Some(FileDecision::Skip) | None => self.by_hand.push(left(&found.rel)),
            }
        }
        let kept = self.scan.left.iter().map(|rel| left(rel));
        self.by_hand.extend(kept);
    }

    /// The file goes to the archive as it is, and the report says so.
    fn archive_as_it_is(&mut self, rel: &str) {
        self.units.push(Unit {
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

/// Plans the conversion of the folder from the groups the author accepted.
pub(crate) fn build(space: &Path, folder: &str, scan: &Scan, record: &Record, kit: &Kit) -> Built {
    let mut planner = Planner {
        folder,
        scan,
        record,
        taken: Names(BTreeSet::new()),
        units: Vec::new(),
        by_hand: Vec::new(),
        drafts: 0,
        characters: Vec::new(),
        parts: Vec::new(),
    };
    planner.characters();
    let branches = plan::branches(scan, record, kit);
    planner.branches(&branches);
    planner.proposed(
        Role::Relationships,
        GroupKind::Relationships,
        "Relationship",
    );
    planner.proposed(Role::Secrets, GroupKind::Secrets, "Secret");
    planner.tone();
    planner.skills();
    planner.unrecognized();
    let Planner {
        mut units,
        by_hand,
        drafts,
        ..
    } = planner;
    let conflicts = conflicts::find(space, folder, &units, record);
    conflicts::settle(&mut units, &conflicts);
    units.push(archive_index(folder, &units));
    let serial = branches.iter().any(|branch| branch.level == "episode");
    units.push(index_unit(folder, &kit.id, serial));
    Built {
        units,
        conflicts,
        by_hand,
        drafts,
    }
}

/// The index of the converted work, made last.
fn index_unit(folder: &str, kit_id: &str, serial: bool) -> Unit {
    let form = if serial { "serial" } else { "novel" };
    Unit {
        label: "Índice".to_owned(),
        moves: Vec::new(),
        writes: vec![Write {
            target: format!("{folder}/index.md"),
            make: Make::Text {
                text: index_file(&work_title(folder), kit_id, form),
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
    characters: &'a [(String, String)],
    parts: &'a [(String, String)],
    archived: &'a str,
}

impl AiRoot<'_> {
    /// The root made for a character of the bible, as a link from the roots' folder.
    fn resolve(&self, who: &str) -> Option<String> {
        self.characters
            .iter()
            .find(|(name, _)| *name == who.to_lowercase())
            .map(|(_, target)| relative(self.folder, target))
    }

    /// The branch made from a part of the manuscript, as a link from the roots' folder.
    fn part(&self, legacy: &str) -> Option<String> {
        self.parts
            .iter()
            .find(|(known, _)| known == legacy)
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
fn archive_index(folder: &str, units: &[Unit]) -> Unit {
    let archive = format!("{folder}/archive");
    let mut text = String::from(
        "---\ntype: Reference\ntitle: \"Originales archivados\"\nstatus: deprecated\n---\n\n# Originales archivados\n\nLo que había en la carpeta antes de traerla a Vivarium, tal como estaba, y lo que lo sustituye.\n\n",
    );
    for unit in units {
        for original in &unit.moves {
            let kept = archive_of(folder, original);
            let kept = kept
                .strip_prefix(&format!("{archive}/"))
                .unwrap_or(&kept)
                .to_owned();
            text.push_str(&format!("- [{kept}]({kept})"));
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
        label: "Archivo".to_owned(),
        moves: Vec::new(),
        writes: vec![Write {
            target: format!("{archive}/index.md"),
            make: Make::Text { text },
        }],
    }
}

fn read_source(space: &Path, folder: &str, source: &str) -> io::Result<Vec<u8>> {
    match fs::read(space.join(source)) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            fs::read(space.join(archive_of(folder, source)))
        }
        other => other,
    }
}

fn read_text(space: &Path, folder: &str, source: &str) -> io::Result<String> {
    String::from_utf8(read_source(space, folder, source)?).map_err(io::Error::other)
}

pub(super) fn render(space: &Path, folder: &str, make: &Make) -> io::Result<Vec<u8>> {
    let inside = |source: &str| {
        source
            .strip_prefix(&format!("{folder}/"))
            .unwrap_or(source)
            .to_owned()
    };
    Ok(match make {
        Make::Existing => Vec::new(),
        Make::Text { text } => text.clone().into_bytes(),
        Make::Raw { source } => read_source(space, folder, source)?,
        Make::Character { source, title } => {
            let text = read_text(space, folder, source)?;
            root_file(&RootSpec {
                kind: "Character",
                title,
                draft: false,
                lines: Vec::new(),
                sources: vec![relative(
                    "roots/characters",
                    &format!("archive/{}", inside(source)),
                )],
                body: after_heading(&text),
            })
            .into_bytes()
        }
        Make::Part {
            source,
            title,
            order,
            published,
        } => {
            let text = read_text(space, folder, source)?;
            branch_file(&BranchSpec {
                level: "part",
                title,
                order: *order,
                published: published.as_deref(),
                body: read_part(&text).body,
            })
            .into_bytes()
        }
        Make::Tone { source } => {
            document_file("Tone", &read_text(space, folder, source)?).into_bytes()
        }
    })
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
    unit: &Unit,
) -> Result<Did, MigrationProblem> {
    let failed = |_: io::Error| MigrationProblem::Failed;
    let mut did = Did::default();
    for original in &unit.moves {
        let from = space.join(original);
        let to = space.join(archive_of(folder, original));
        if fs::symlink_metadata(&from).is_ok() && !replaced_already(space, folder, unit, original) {
            store.archive(&from, &to).map_err(failed)?;
            did.archived.push(original.clone());
        }
    }
    for write in unit.writes.iter().filter(|write| write.make.makes_a_file()) {
        make(store, space, folder, write, &mut did)?;
    }
    Ok(did)
}

/// Whether a file the unit replaces was already archived by an earlier run, which then made the file
/// that stands in its place: the file there now is the new one and must not follow the old one.
fn replaced_already(space: &Path, folder: &str, unit: &Unit, original: &str) -> bool {
    unit.writes.iter().any(|write| write.target == original)
        && fs::symlink_metadata(space.join(archive_of(folder, original))).is_ok()
}

/// Makes one file, unless an earlier run already made it exactly so.
fn make(
    store: &mut Store,
    space: &Path,
    folder: &str,
    write: &Write,
    did: &mut Did,
) -> Result<(), MigrationProblem> {
    let failed = |_: io::Error| MigrationProblem::Failed;
    let bytes = render(space, folder, &write.make).map_err(failed)?;
    let path = space.join(&write.target);
    match fs::read(&path) {
        Ok(held) if held == bytes => {
            did.written.push((write.target.clone(), store::hash(&held)));
            Ok(())
        }
        Ok(_) => Err(MigrationProblem::Conflict),
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            if let Some(parent) = path.parent() {
                store::create_dir(parent).map_err(failed)?;
            }
            store.create(&path, &bytes).map_err(failed)?;
            did.created.push(write.target.clone());
            did.written
                .push((write.target.clone(), store::hash(&bytes)));
            Ok(())
        }
        Err(error) => Err(failed(error)),
    }
}

/// Whether a file the conversion would make is already there and is not the original it replaces.
pub(crate) fn conflicts(space: &Path, units: &[Unit]) -> bool {
    let moved: BTreeSet<&str> = units
        .iter()
        .flat_map(|unit| unit.moves.iter().map(String::as_str))
        .collect();
    units.iter().flat_map(|unit| &unit.writes).any(|write| {
        !moved.contains(write.target.as_str())
            && write.make.makes_a_file()
            && fs::symlink_metadata(space.join(&write.target)).is_ok()
    })
}
