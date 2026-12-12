//! The inventory, the plan and the proposal's groups: everything the first three steps show, read from
//! the folder and from what Vivarium kept of it.

use std::collections::{BTreeMap, BTreeSet};

use vivarium_core::{
    Kit, Node, Section, Span, StatusRow, after_heading, front_field, heading, is_iso_date,
    numbered, read_part, sections, slug, split_manuscript, status_table, type_of, work_title,
};

use super::record::Record;
use super::scan::{Extra, ExtraKind, Found, Role, Scan, graph_root};
use super::view::{
    BibleKind, DraftFrom, GroupDecision, GroupKind, Inventory, ItemField, ItemFieldKind,
    MigrationGroup, MigrationItem, PlaceLevel, PlanHow, PlanKind, PlanRow,
};

pub(crate) fn inventory(scan: &Scan) -> Inventory {
    let count = |roles: &[Role]| {
        let found = scan
            .files
            .iter()
            .filter(|found| roles.contains(&found.role))
            .count();
        u32::try_from(found).unwrap_or(u32::MAX)
    };
    Inventory {
        bible: count(&[
            Role::Character,
            Role::Relationships,
            Role::Secrets,
            Role::Graph,
        ]),
        manuscript: count(&[Role::Part, Role::Guide]),
        tone_and_skills: count(&[Role::Tone, Role::Skill]),
        unrecognized: scan
            .files
            .iter()
            .filter(|found| matches!(found.role, Role::Unrecognized | Role::Unreadable))
            .map(|found| found.rel.clone())
            .collect(),
    }
}

/// The title of the work: what the author chose, else the title the folder's own index gives, else the
/// folder's name.
pub(crate) fn title_of(scan: &Scan, record: &Record, folder: &str) -> String {
    record
        .title
        .as_deref()
        .map(str::trim)
        .filter(|title| !title.is_empty())
        .map(str::to_owned)
        .or_else(|| {
            scan.find("index.md")
                .and_then(|found| found.text.as_deref())
                .and_then(|text| front_field(text, "title"))
        })
        .unwrap_or_else(|| work_title(folder))
}

// ---------------------------------------------------------------------------------------------
// The bible: what each file is.

fn stem(rel: &str) -> String {
    let name = rel.rsplit('/').next().unwrap_or(rel);
    let name = name.strip_suffix(".md").unwrap_or(name);
    name.trim_start_matches(|c: char| c.is_ascii_digit() || c == '-' || c == '_')
        .to_owned()
}

fn kind_named(word: &str) -> BibleKind {
    match word {
        "cast" => BibleKind::Cast,
        "place" => BibleKind::Place,
        "reference" => BibleKind::Reference,
        "seed" => BibleKind::Seed,
        "outline" => BibleKind::Outline,
        "archive" => BibleKind::Archive,
        _ => BibleKind::Character,
    }
}

/// What a file of the bible is before the author says: by its role, then by the words of the kit in its
/// name and in the type its front matter gives it, and else a profile.
pub(crate) fn default_kind(found: &Found, kit: &Kit) -> BibleKind {
    match found.role {
        Role::Relationships => return BibleKind::Relationship,
        Role::Secrets => return BibleKind::Secret,
        _ => {}
    }
    let name = stem(&found.rel).to_lowercase();
    let kind = found
        .text
        .as_deref()
        .and_then(type_of)
        .unwrap_or_default()
        .to_lowercase();
    kit.bring_in
        .bible_hints
        .iter()
        .find(|hint| {
            hint.words.iter().any(|word| {
                let word = word.to_lowercase();
                name.contains(&word) || kind.contains(&word)
            })
        })
        .map_or(BibleKind::Character, |hint| kind_named(&hint.kind))
}

fn is_bible(found: &Found) -> bool {
    matches!(
        found.role,
        Role::Character | Role::Relationships | Role::Secrets
    )
}

/// What a file of the bible is, by the author's word or else by default.
pub(crate) fn kind_of(found: &Found, record: &Record, kit: &Kit) -> BibleKind {
    record
        .kind(&format!("bible:{}", found.rel))
        .unwrap_or_else(|| default_kind(found, kit))
}

/// The sections of a cast file: one level-two heading each.
fn cast_sections(found: &Found) -> Vec<Section> {
    found
        .text
        .as_deref()
        .map(|text| sections(text, 2))
        .unwrap_or_default()
}

/// Whether some file of the bible needs the author's word on what it is.
pub(crate) fn bible_needed(scan: &Scan, kit: &Kit) -> bool {
    scan.files
        .iter()
        .filter(|found| is_bible(found))
        .any(|found| {
            !matches!(
                default_kind(found, kit),
                BibleKind::Character | BibleKind::Relationship | BibleKind::Secret
            )
        })
}

/// A file of the bible, or a section of a cast file, with what it becomes.
#[derive(Debug, Clone)]
pub(crate) struct BibleItem {
    /// Identifies it, for the author's choice and correction.
    pub(crate) id: String,
    /// The file, relative to the folder.
    pub(crate) file: String,
    /// Its name: the heading of the file, or the title of the section.
    pub(crate) title: String,
    pub(crate) kind: BibleKind,
    /// For a section, its body in the file.
    pub(crate) body: Option<Span>,
    pub(crate) section: bool,
}

impl BibleItem {
    /// The id its name is corrected by.
    pub(crate) fn name_id(&self) -> String {
        if self.kind == BibleKind::Character {
            self.id.replacen("bible:", "characters:", 1)
        } else {
            self.id.clone()
        }
    }
}

fn trimmed(text: &str, (from, to): Span) -> Span {
    let slice = &text[from..to];
    let start = from + (slice.len() - slice.trim_start().len());
    let end = (start + slice.trim().len()).max(start);
    (start, end)
}

/// Every file of the bible and every section of a cast file, with what the author chose each to be.
pub(crate) fn bible_items(scan: &Scan, record: &Record, kit: &Kit) -> Vec<BibleItem> {
    let mut out = Vec::new();
    for found in scan.files.iter().filter(|found| is_bible(found)) {
        let kind = kind_of(found, record, kit);
        let title = found
            .text
            .as_deref()
            .and_then(heading)
            .unwrap_or_else(|| stem(&found.rel));
        out.push(BibleItem {
            id: format!("bible:{}", found.rel),
            file: found.rel.clone(),
            title,
            kind,
            body: None,
            section: false,
        });
        if kind != BibleKind::Cast {
            continue;
        }
        let text = found.text.as_deref().unwrap_or_default();
        for (n, section) in cast_sections(found).into_iter().enumerate() {
            let id = format!("bible:{}#{n}", found.rel);
            out.push(BibleItem {
                kind: record.kind(&id).unwrap_or(BibleKind::Character),
                id,
                file: found.rel.clone(),
                title: section.title.clone(),
                body: Some(trimmed(text, section.body)),
                section: true,
            });
        }
    }
    out
}

/// The profiles that become character roots: a file that is one profile, or a section of a cast.
pub(crate) fn profiles(scan: &Scan, record: &Record, kit: &Kit) -> Vec<BibleItem> {
    bible_items(scan, record, kit)
        .into_iter()
        .filter(|item| item.kind == BibleKind::Character)
        .collect()
}

pub(crate) fn character_name(item: &BibleItem, record: &Record) -> String {
    record.name_of(&item.name_id(), &record.name_of(&item.id, &item.title))
}

// ---------------------------------------------------------------------------------------------
// The generated graph: typed notes.

/// A typed note of a graph generated from the work.
#[derive(Debug, Clone)]
pub(crate) struct GraphNote {
    pub(crate) rel: String,
    pub(crate) title: String,
    pub(crate) description: String,
    /// The type its front matter gives it, which is what the author decides by.
    pub(crate) bucket: String,
    pub(crate) kind: BibleKind,
    /// The name the file has, when it is another name of the same thing.
    pub(crate) alias: Option<String>,
    /// The notes it links to, relative to the folder.
    pub(crate) links: Vec<String>,
}

pub(crate) fn bucket_id(bucket: &str) -> String {
    format!("graph:{}", bucket.to_lowercase())
}

fn root_kind(root: &str) -> BibleKind {
    match root {
        "Character" => BibleKind::Character,
        "Place" => BibleKind::Place,
        "Object" => BibleKind::Object,
        "Relationship" => BibleKind::Relationship,
        "Secret" => BibleKind::Secret,
        _ => BibleKind::Reference,
    }
}

fn links_of(text: &str, rel: &str) -> Vec<String> {
    let dir: Vec<&str> = rel.split('/').collect();
    let dir = &dir[..dir.len() - 1];
    let mut out = Vec::new();
    let mut rest = text;
    while let Some(at) = rest.find("](") {
        let after = &rest[at + 2..];
        let Some(end) = after.find(')') else { break };
        let target = after[..end].split('#').next().unwrap_or_default();
        rest = &after[end..];
        if target.is_empty() || target.contains("://") {
            continue;
        }
        let mut parts: Vec<&str> = dir.to_vec();
        for part in target.split('/') {
            match part {
                "." | "" => {}
                ".." => {
                    parts.pop();
                }
                other => parts.push(other),
            }
        }
        out.push(parts.join("/"));
    }
    out
}

/// The notes of a generated graph the kit maps to roots, with what the author chose for each type.
pub(crate) fn graph_notes(scan: &Scan, record: &Record, kit: &Kit) -> Vec<GraphNote> {
    scan.of(Role::Graph)
        .filter_map(|found| {
            let text = found.text.as_deref()?;
            let bucket = type_of(text)?;
            let root = graph_root(text, kit)?;
            let kind = record
                .kind(&bucket_id(&bucket))
                .unwrap_or_else(|| root_kind(&root));
            let file_stem = found
                .rel
                .rsplit('/')
                .next()
                .and_then(|name| name.strip_suffix(".md"))
                .unwrap_or_default()
                .to_owned();
            let title = front_field(text, "title")
                .or_else(|| heading(text))
                .unwrap_or_else(|| file_stem.clone());
            let alias = (slug(&file_stem) != slug(&title) && !file_stem.is_empty()).then(|| {
                let mut chars = file_stem
                    .replace(['-', '_'], " ")
                    .chars()
                    .collect::<Vec<_>>()
                    .into_iter();
                chars.next().map_or_else(String::new, |first| {
                    first.to_uppercase().chain(chars).collect()
                })
            });
            Some(GraphNote {
                rel: found.rel.clone(),
                title,
                description: front_field(text, "description").unwrap_or_default(),
                bucket,
                kind,
                alias,
                links: links_of(text, &found.rel),
            })
        })
        .collect()
}

/// The kinds a type of graph note can be chosen to be.
const GRAPH_KINDS: [BibleKind; 6] = [
    BibleKind::Character,
    BibleKind::Place,
    BibleKind::Object,
    BibleKind::Relationship,
    BibleKind::Reference,
    BibleKind::Archive,
];

/// The kinds a file of the bible can be chosen to be.
const BIBLE_KINDS: [BibleKind; 9] = [
    BibleKind::Character,
    BibleKind::Cast,
    BibleKind::Place,
    BibleKind::Relationship,
    BibleKind::Secret,
    BibleKind::Reference,
    BibleKind::Seed,
    BibleKind::Outline,
    BibleKind::Archive,
];

/// The kinds a section of a cast can be chosen to be.
const SECTION_KINDS: [BibleKind; 4] = [
    BibleKind::Character,
    BibleKind::Place,
    BibleKind::Reference,
    BibleKind::Archive,
];

// ---------------------------------------------------------------------------------------------
// The guides: where the work stands and the state of each chapter.

/// The documents the conversion makes of guides and skills, which the author accepts or not.
#[derive(Debug, Clone)]
pub(crate) struct Document {
    pub(crate) id: &'static str,
    pub(crate) summary: String,
    pub(crate) plan: PlanKind,
    pub(crate) from: String,
    pub(crate) to: String,
}

/// The first line that says something, to show what a document is made of.
fn summary(text: &str) -> String {
    after_heading(text)
        .lines()
        .map(str::trim)
        .find(|line| !line.is_empty() && !line.starts_with('#') && !line.starts_with("---"))
        .unwrap_or_default()
        .chars()
        .take(180)
        .collect()
}

pub(crate) fn guide_rows(scan: &Scan, kit: &Kit) -> Vec<StatusRow> {
    scan.of(Role::Guide)
        .filter_map(|found| found.text.as_deref())
        .flat_map(|text| status_table(text, kit))
        .collect()
}

/// The document an extra source makes, when it has anything to make one of.
fn extra_document(extra: &Extra, kit: &Kit) -> Option<Document> {
    let (id, plan, to) = match extra.kind {
        ExtraKind::Voice => ("documents:voice", PlanKind::Voice, "voice/"),
        ExtraKind::Practice => (
            "documents:practice",
            PlanKind::Practice,
            kit.bring_in.practice_path.as_str(),
        ),
        ExtraKind::Learnings => (
            "documents:learnings",
            PlanKind::Preferences,
            "voice/preferences.md",
        ),
        ExtraKind::Retired => (
            "documents:decisions",
            PlanKind::Decisions,
            "roots/decisions/",
        ),
    };
    let what = if extra.kind == ExtraKind::Retired {
        let phrases = vivarium_core::read_retired_list(&extra.text, &kit.bring_in.retired).len();
        if phrases == 0 {
            return None;
        }
        format!("{phrases} frases retiradas")
    } else {
        summary(&extra.text)
    };
    Some(Document {
        id,
        summary: what,
        plan,
        from: extra.rel.clone(),
        to: to.to_owned(),
    })
}

/// The documents the folder, the guides and the skills can make.
pub(crate) fn documents(scan: &Scan, kit: &Kit) -> Vec<Document> {
    let mut out = Vec::new();
    for found in scan.of(Role::Guide) {
        let Some(text) = found.text.as_deref() else {
            continue;
        };
        if let Some(section) = vivarium_core::section_named(text, &kit.bring_in.where_we_are) {
            out.push(Document {
                id: "documents:where-we-are",
                summary: summary(&text[section.body.0..section.body.1]),
                plan: PlanKind::State,
                from: found.rel.clone(),
                to: "where-we-are.md".to_owned(),
            });
            break;
        }
    }
    out.extend(
        scan.extras
            .iter()
            .filter_map(|extra| extra_document(extra, kit)),
    );
    out
}

/// The groups the author has to go through for this folder, in the order they are shown.
pub(crate) fn required_groups(scan: &Scan, kit: &Kit) -> Vec<GroupKind> {
    let mut groups = Vec::new();
    if bible_needed(scan, kit) {
        groups.push(GroupKind::Bible);
    }
    if scan.of(Role::Graph).next().is_some() {
        groups.push(GroupKind::Graph);
    }
    groups.extend([
        GroupKind::Characters,
        GroupKind::Relationships,
        GroupKind::Secrets,
        GroupKind::Branches,
    ]);
    if !documents(scan, kit).is_empty() {
        groups.push(GroupKind::Documents);
    }
    groups
}

// ---------------------------------------------------------------------------------------------
// The manuscript: branches.

/// How the file of a branch gets its text.
#[derive(Debug, Clone)]
pub(crate) enum BranchMade {
    /// A folder of the author's manuscript: the branch has no text of its own.
    Level,
    /// A part kept in a file of its own, with its front matter.
    Part(String),
    /// Ranges of a file that holds many branches.
    Slice { source: String, spans: Vec<Span> },
}

/// A branch of the migrated work: an episode, a chapter or a part.
#[derive(Debug, Clone)]
pub(crate) struct Branch {
    /// What it is called in decisions: the folder or file it comes from, or a place in a file.
    pub(crate) legacy: String,
    pub(crate) level: String,
    pub(crate) title: String,
    /// What the kit's label for it says: «Episodio 1», or the word that opened it.
    pub(crate) label: String,
    pub(crate) order: u32,
    /// Whether a word of its own opened it, such as «Víspera»: its label is that word and its title.
    pub(crate) opening: bool,
    /// The file it becomes, relative to the folder.
    pub(crate) target: String,
    pub(crate) made: BranchMade,
    pub(crate) parent: Option<String>,
    pub(crate) published: Option<String>,
    /// What the guide says of the state of its chapter.
    pub(crate) hint: Option<String>,
}

/// The editorial notes of one file: the notes file they go to and what each part gave.
#[derive(Debug, Clone)]
pub(crate) struct NotesFile {
    pub(crate) source: String,
    pub(crate) target: String,
    pub(crate) title: String,
    /// The place each was found in, and its ranges in the file.
    pub(crate) found: Vec<(String, Vec<Span>)>,
}

/// The branches the manuscript becomes, and the notes it gave up.
#[derive(Debug, Clone, Default)]
pub(crate) struct Manuscript {
    pub(crate) branches: Vec<Branch>,
    pub(crate) notes: Vec<NotesFile>,
}

/// What is gathered while the headings of one file are walked: how many branches of each level each one
/// holds, and the editorial notes found.
#[derive(Default)]
struct Walk {
    siblings: BTreeMap<String, u32>,
    notes: Vec<(String, Vec<Span>)>,
}

/// What the heading of a branch of a file that holds many says of it.
struct Facts {
    id: String,
    level: String,
    order: u32,
    label: String,
    title: String,
    chapter: Option<u32>,
    chain: Vec<String>,
    published: Option<String>,
    hint: Option<String>,
    base: String,
    parent: Option<String>,
}

/// The place in the file of a branch of a file that holds many.
struct Place {
    id: String,
    dir: String,
    chain: Vec<String>,
    chapter: Option<u32>,
    label: String,
}

struct Layout<'a> {
    record: &'a Record,
    kit: &'a Kit,
    rows: &'a [StatusRow],
    out: Vec<Branch>,
    notes: Vec<NotesFile>,
    episodes: BTreeMap<String, String>,
    chapters: BTreeMap<String, String>,
    by_parent: BTreeMap<String, u32>,
    /// The folders of branches made so far, so that two headings with one number keep two folders.
    dirs: BTreeSet<String>,
}

fn part_label(kit: &Kit, order: u32) -> String {
    kit.level("part")
        .map_or_else(String::new, |level| level.label_for(order))
}

impl Layout<'_> {
    /// The day a branch was published and what the guide says of it: the author's word first, then
    /// what the manuscript says of itself, then the guide's table.
    fn published(
        &self,
        chain: &[String],
        own: Option<String>,
        chapter: Option<u32>,
    ) -> (Option<String>, Option<String>) {
        let row = chapter.and_then(|number| self.rows.iter().find(|row| row.chapter == number));
        let hint = row.map(|row| row.text.clone());
        for id in chain {
            if let Some(said) = self.record.said_published(id) {
                return (said.clone().filter(|day| is_iso_date(day)), hint);
            }
        }
        let day = own.or_else(|| {
            row.filter(|row| row.published)
                .and_then(|row| row.date.clone())
        });
        (day, hint)
    }

    /// The folder of the episode a part is in, made when it is the first part of it.
    fn episode(&mut self, parts: &[&str]) -> String {
        let at = format!("{}/{}", parts[0], parts[1]);
        if !self.episodes.contains_key(&at) {
            let (number, name) = numbered(parts[1]);
            let order = number.unwrap_or_else(|| next_among(&self.episodes));
            let title = self.record.name_of(&format!("branches:{at}"), &name);
            let dir = format!("ep{order}-{}", slug(&title));
            let (published, hint) = self.published(std::slice::from_ref(&at), None, None);
            self.out.push(Branch {
                opening: false,
                legacy: at.clone(),
                level: "episode".to_owned(),
                label: self.label("episode", order),
                title,
                order,
                target: format!("branches/{dir}/branch.md"),
                made: BranchMade::Level,
                parent: None,
                published,
                hint,
            });
            self.episodes.insert(at.clone(), format!("branches/{dir}"));
        }
        self.episodes[&at].clone()
    }

    fn label(&self, level: &str, order: u32) -> String {
        self.kit
            .level(level)
            .map_or_else(String::new, |level| level.label_for(order))
    }

    /// The folder of the chapter a part is in, inside `folder`.
    fn chapter(&mut self, parts: &[&str], folder: &str) -> String {
        let at = format!("{}/{}/{}", parts[0], parts[1], parts[2]);
        if !self.chapters.contains_key(&at) {
            let (number, name) = numbered(parts[2]);
            let order = number.unwrap_or_else(|| next_among(&self.chapters));
            let title = self.record.name_of(&format!("branches:{at}"), &name);
            let dir = format!("{folder}/ch-{order:02}-{}", slug(&title));
            let parent = format!("{}/{}", parts[0], parts[1]);
            let (published, hint) = self.published(&[at.clone(), parent.clone()], None, None);
            self.out.push(Branch {
                opening: false,
                legacy: at.clone(),
                level: "chapter".to_owned(),
                label: self.label("chapter", order),
                title,
                order,
                target: format!("{dir}/branch.md"),
                made: BranchMade::Level,
                parent: Some(parent),
                published,
                hint,
            });
            self.chapters.insert(at.clone(), dir);
        }
        self.chapters[&at].clone()
    }

    fn part(&mut self, part: &Found, folder: &str, parent: Option<String>, chain: Vec<String>) {
        let position = self.by_parent.entry(folder.to_owned()).or_insert(0);
        *position += 1;
        let name = part.rel.rsplit('/').next().unwrap_or_default();
        let order = numbered(name).0.unwrap_or(*position);
        let read = part.text.as_deref().map(read_part);
        let title = self.record.name_of(
            &format!("branches:{}", part.rel),
            &read
                .as_ref()
                .and_then(|read| read.title.clone())
                .unwrap_or_else(|| part_label(self.kit, order)),
        );
        let mut ids = vec![part.rel.clone()];
        ids.extend(chain);
        let (published, hint) = self.published(&ids, read.and_then(|read| read.published), None);
        self.out.push(Branch {
            opening: false,
            legacy: part.rel.clone(),
            level: "part".to_owned(),
            label: self.label("part", order),
            title,
            order,
            target: format!("{folder}/part-{order}.md"),
            made: BranchMade::Part(part.rel.clone()),
            parent,
            published,
            hint,
        });
    }

    /// A file that holds episodes, chapters and parts, split by its headings.
    fn split(&mut self, found: &Found, nodes: &[Node]) {
        let mut walk = Walk::default();
        for (n, node) in nodes.iter().enumerate() {
            walk.notes.clear();
            let place = self.node(found, node, &n.to_string(), None, &mut walk);
            let notes = std::mem::take(&mut walk.notes);
            if !notes.is_empty() {
                self.notes.push(NotesFile {
                    source: found.rel.clone(),
                    target: format!("{}/notes.md", place.dir),
                    title: self
                        .out
                        .iter()
                        .find(|branch| branch.legacy == place.id)
                        .map(|branch| branch.title.clone())
                        .unwrap_or_default(),
                    found: notes,
                });
            }
        }
    }

    /// What a heading of a file that holds many branches says of the branch it opens.
    fn facts(
        &self,
        found: &Found,
        node: &Node,
        path: &str,
        parent: Option<&Place>,
        position: u32,
    ) -> Facts {
        let id = format!("{}#{path}", found.rel);
        let level = node.heading.level.clone();
        let order = match (&node.heading.opening, node.heading.number) {
            (Some(_), _) => 0,
            (None, Some(number)) => number,
            (None, None) => position,
        };
        let label = match &node.heading.opening {
            Some(_) => node.heading.title.clone().unwrap_or_default(),
            None => self.label(&level, order),
        };
        let title = self.record.name_of(
            &format!("branches:{id}"),
            &node.heading.title.clone().unwrap_or_else(|| label.clone()),
        );
        let chapter = match (level.as_str(), node.heading.number) {
            ("chapter", Some(number)) => Some(number),
            _ => parent.and_then(|parent| parent.chapter),
        };
        let mut chain = vec![id.clone()];
        chain.extend(
            parent
                .map(|parent| parent.chain.clone())
                .unwrap_or_default(),
        );
        let (published, hint) = self.published(&chain, None, chapter);
        Facts {
            id,
            level,
            order,
            label,
            title,
            chapter,
            chain,
            published,
            hint,
            base: parent.map_or_else(|| "branches".to_owned(), |parent| parent.dir.clone()),
            parent: parent.map(|parent| parent.id.clone()),
        }
    }

    fn node(
        &mut self,
        found: &Found,
        node: &Node,
        path: &str,
        parent: Option<&Place>,
        walk: &mut Walk,
    ) -> Place {
        let key = format!(
            "{}|{}",
            parent.map_or("", |parent| parent.id.as_str()),
            node.heading.level
        );
        let position = walk.siblings.entry(key).or_insert(0);
        *position += 1;
        let facts = self.facts(found, node, path, parent, *position);
        let is_part = self
            .kit
            .levels
            .last()
            .is_some_and(|last| last.id == facts.level);
        if is_part {
            return self.part_branch(found, node, facts, parent, walk);
        }
        let place = self.container_branch(found, node, facts, walk);
        for (n, child) in node.children.iter().enumerate() {
            self.node(found, child, &format!("{path}.{n}"), Some(&place), walk);
        }
        place
    }

    /// A branch of the deepest level: a part, kept in a file of its own.
    fn part_branch(
        &mut self,
        found: &Found,
        node: &Node,
        facts: Facts,
        parent: Option<&Place>,
        walk: &mut Walk,
    ) -> Place {
        let target = match &node.heading.opening {
            Some(file) => {
                let name = facts
                    .title
                    .rsplit_once('·')
                    .map_or(facts.title.as_str(), |(_, rest)| rest);
                format!("{}/{file}-{}.md", facts.base, slug(name))
            }
            None => format!("{}/part-{}.md", facts.base, facts.order),
        };
        self.out.push(Branch {
            opening: node.heading.opening.is_some(),
            legacy: facts.id.clone(),
            level: facts.level.clone(),
            title: facts.title.clone(),
            label: facts.label.clone(),
            order: facts.order,
            target,
            made: BranchMade::Slice {
                source: found.rel.clone(),
                spans: node.body.clone(),
            },
            parent: facts.parent.clone(),
            published: facts.published.clone(),
            hint: facts.hint.clone(),
        });
        if !node.notes.is_empty() {
            let place = parent.map_or_else(String::new, |parent| format!("{} · ", parent.label));
            walk.notes
                .push((format!("{place}{}", facts.label), node.notes.clone()));
        }
        Place {
            id: facts.id,
            dir: facts.base,
            chain: facts.chain,
            chapter: facts.chapter,
            label: facts.label,
        }
    }

    /// A branch that holds others: an episode or a chapter, a folder with its own `branch.md`.
    fn container_branch(
        &mut self,
        found: &Found,
        node: &Node,
        facts: Facts,
        walk: &mut Walk,
    ) -> Place {
        let dir = match facts.level.as_str() {
            "episode" => format!("{}/ep{}-{}", facts.base, facts.order, slug(&facts.title)),
            _ => format!(
                "{}/ch-{:02}-{}",
                facts.base,
                facts.order,
                slug(&facts.title)
            ),
        };
        let dir = self.free_dir(dir);
        let lone = self.is_whole_chapter(node);
        self.out.push(Branch {
            opening: false,
            legacy: facts.id.clone(),
            level: facts.level.clone(),
            title: facts.title.clone(),
            label: facts.label.clone(),
            order: facts.order,
            target: format!("{dir}/branch.md"),
            made: BranchMade::Slice {
                source: found.rel.clone(),
                spans: if lone { Vec::new() } else { node.body.clone() },
            },
            parent: facts.parent.clone(),
            published: facts.published.clone(),
            hint: facts.hint.clone(),
        });
        let place = Place {
            id: facts.id,
            dir,
            chain: facts.chain,
            chapter: facts.chapter,
            label: facts.label,
        };
        if lone {
            self.implicit_part(found, node, &place, &mut walk.notes);
        } else if !node.notes.is_empty() {
            walk.notes.push((place.label.clone(), node.notes.clone()));
        }
        place
    }

    /// A folder no other branch of the file has: a number after the name when it is taken.
    fn free_dir(&mut self, dir: String) -> String {
        let key = |dir: &str| dir.to_lowercase();
        let mut chosen = dir.clone();
        let mut n = 2;
        while !self.dirs.insert(key(&chosen)) {
            chosen = format!("{dir}-{n}");
            n += 1;
        }
        chosen
    }

    /// A chapter that holds no parts is one part: its text is the part's.
    fn is_whole_chapter(&self, node: &Node) -> bool {
        node.children.is_empty()
            && self
                .kit
                .level_below(&node.heading.level)
                .is_some_and(|below| {
                    self.kit
                        .levels
                        .last()
                        .is_some_and(|last| last.id == below.id)
                })
    }

    fn implicit_part(
        &mut self,
        found: &Found,
        node: &Node,
        place: &Place,
        notes: &mut Vec<(String, Vec<Span>)>,
    ) {
        let id = format!("{}.0", place.id);
        let label = part_label(self.kit, 1);
        let title = self.record.name_of(&format!("branches:{id}"), &label);
        let mut chain = vec![id.clone()];
        chain.extend(place.chain.clone());
        let (published, hint) = self.published(&chain, None, place.chapter);
        self.out.push(Branch {
            opening: false,
            legacy: id,
            level: "part".to_owned(),
            title,
            label: label.clone(),
            order: 1,
            target: format!("{}/part-1.md", place.dir),
            made: BranchMade::Slice {
                source: found.rel.clone(),
                spans: node.body.clone(),
            },
            parent: Some(place.id.clone()),
            published,
            hint,
        });
        if !node.notes.is_empty() {
            notes.push((format!("{} · {label}", place.label), node.notes.clone()));
        }
    }
}

/// The branches the manuscript becomes, in tree order, and the editorial notes it gave up.
pub(crate) fn manuscript(scan: &Scan, record: &Record, kit: &Kit) -> Manuscript {
    let rows = guide_rows(scan, kit);
    let mut layout = Layout {
        record,
        kit,
        rows: &rows,
        out: Vec::new(),
        notes: Vec::new(),
        episodes: BTreeMap::new(),
        chapters: BTreeMap::new(),
        by_parent: BTreeMap::new(),
        dirs: BTreeSet::new(),
    };
    for part in scan.of(Role::Part) {
        let parts: Vec<&str> = part.rel.split('/').collect();
        if parts.len() == 2
            && let Some(text) = part.text.as_deref()
            && let Some(nodes) = split_manuscript(text, kit)
        {
            layout.split(part, &nodes);
            continue;
        }
        let mut folder = "branches".to_owned();
        let mut parent = None;
        let mut chain = Vec::new();
        if parts.len() >= 3 {
            folder = layout.episode(&parts);
            parent = Some(format!("{}/{}", parts[0], parts[1]));
            chain.push(format!("{}/{}", parts[0], parts[1]));
        }
        if parts.len() == 4 {
            folder = layout.chapter(&parts, &folder);
            parent = Some(format!("{}/{}/{}", parts[0], parts[1], parts[2]));
            chain.insert(0, format!("{}/{}/{}", parts[0], parts[1], parts[2]));
        }
        layout.part(part, &folder, parent, chain);
    }
    Manuscript {
        branches: layout.out,
        notes: layout.notes,
    }
}

/// The branches the manuscript becomes, in tree order.
pub(crate) fn branches(scan: &Scan, record: &Record, kit: &Kit) -> Vec<Branch> {
    manuscript(scan, record, kit).branches
}

fn next_among(known: &BTreeMap<String, String>) -> u32 {
    u32::try_from(known.len() + 1).unwrap_or(u32::MAX)
}

// ---------------------------------------------------------------------------------------------
// The plan.

fn row(from: &str, to: String, kind: PlanKind, how: PlanHow) -> PlanRow {
    PlanRow {
        from: from.to_owned(),
        to,
        kind,
        how,
        detail: String::new(),
    }
}

/// One row for each file of `role`, all of them going to the same place.
fn rows_of(scan: &Scan, role: Role, to: &str, kind: PlanKind, how: PlanHow) -> Vec<PlanRow> {
    scan.of(role)
        .map(|found| row(&found.rel, to.to_owned(), kind, how))
        .collect()
}

/// The row of a file of the bible, by what it is.
fn bible_row(found: &Found, kind: BibleKind, record: &Record) -> Option<PlanRow> {
    let title = found.text.as_deref().and_then(heading).unwrap_or_default();
    let name = record.name_of(&format!("bible:{}", found.rel), &title);
    Some(match kind {
        BibleKind::Character => row(&found.rel, title, PlanKind::Character, PlanHow::NoAi),
        BibleKind::Cast => {
            let count = cast_sections(found).len();
            row(
                &found.rel,
                format!("{count} secciones"),
                PlanKind::Cast,
                PlanHow::NoAi,
            )
        }
        BibleKind::Place => row(&found.rel, name, PlanKind::Place, PlanHow::NoAi),
        BibleKind::Object => row(&found.rel, name, PlanKind::Object, PlanHow::NoAi),
        BibleKind::Reference => row(&found.rel, name, PlanKind::Reference, PlanHow::NoAi),
        BibleKind::Seed => row(
            &found.rel,
            "zeed.md".to_owned(),
            PlanKind::Seed,
            PlanHow::NoAi,
        ),
        BibleKind::Outline => row(
            &found.rel,
            "outline.md".to_owned(),
            PlanKind::Outline,
            PlanHow::NoAi,
        ),
        BibleKind::Archive => row(
            &found.rel,
            "Sin reconocer".to_owned(),
            PlanKind::Archived,
            PlanHow::ByHand,
        ),
        // The AI's own files are listed by their role.
        BibleKind::Relationship | BibleKind::Secret => return None,
    })
}

pub(crate) fn plan(scan: &Scan, record: &Record, kit: &Kit) -> Vec<PlanRow> {
    let mut rows: Vec<PlanRow> = scan
        .files
        .iter()
        .filter(|found| is_bible(found))
        .filter_map(|found| bible_row(found, kind_of(found, record, kit), record))
        .collect();
    rows.extend(rows_of(
        scan,
        Role::Relationships,
        &kit_name(kit, "Relationship"),
        PlanKind::Relationships,
        PlanHow::AiSplits,
    ));
    rows.extend(rows_of(
        scan,
        Role::Secrets,
        &kit_name(kit, "Secret"),
        PlanKind::Secrets,
        PlanHow::AiExtracts,
    ));
    rows.extend(graph_rows(scan, record, kit));
    rows.extend(manuscript_rows(scan, kit, record));
    rows.extend(rows_of(
        scan,
        Role::Tone,
        "Tono",
        PlanKind::Document,
        PlanHow::NoAi,
    ));
    let skills: BTreeSet<&str> = scan
        .of(Role::Skill)
        .map(|found| found.rel.split('/').nth(1).unwrap_or_default())
        .collect();
    rows.extend(skills.into_iter().map(|name| {
        row(
            &format!("skills/{name}/"),
            numbered(name).1,
            PlanKind::Skill,
            PlanHow::NoAi,
        )
    }));
    rows.extend(
        documents(scan, kit)
            .into_iter()
            .map(|document| row(&document.from, document.to, document.plan, PlanHow::NoAi)),
    );
    rows.extend(by_hand_rows(scan));
    rows
}

/// One row for each type of the notes of a graph.
fn graph_rows(scan: &Scan, record: &Record, kit: &Kit) -> Vec<PlanRow> {
    let mut buckets: BTreeMap<String, (BibleKind, usize)> = BTreeMap::new();
    for note in graph_notes(scan, record, kit) {
        buckets.entry(note.bucket).or_insert((note.kind, 0)).1 += 1;
    }
    buckets
        .into_iter()
        .map(|(bucket, (kind, count))| {
            row(
                &format!("{bucket} · {count}"),
                match kind {
                    BibleKind::Archive => "Sin reconocer".to_owned(),
                    _ => format!("{count} raíces, con la descripción de cada nota; la nota entera queda archivada"),
                },
                PlanKind::Graph,
                PlanHow::NoAi,
            )
        })
        .collect()
}

/// The files nothing recognizes and the files that cannot be read: each is archived as it is, or
/// left where it is, by the author's hand.
fn by_hand_rows(scan: &Scan) -> Vec<PlanRow> {
    let mut rows = rows_of(
        scan,
        Role::Unrecognized,
        "Sin reconocer",
        PlanKind::Archived,
        PlanHow::ByHand,
    );
    rows.extend(rows_of(
        scan,
        Role::Unreadable,
        "No se puede leer",
        PlanKind::Archived,
        PlanHow::ByHand,
    ));
    rows
}

/// "Relaciones" and "Secretos": the plural the kit gives the type, which is what the AI's roots are called.
fn kit_name(_kit: &Kit, kind: &str) -> String {
    match kind {
        "Relationship" => "Relaciones",
        _ => "Secretos",
    }
    .to_owned()
}

/// One row for each folder of the manuscript that holds parts, one for each part kept on its own, one for
/// each file that holds episodes and one for each guide.
fn manuscript_rows(scan: &Scan, kit: &Kit, record: &Record) -> Vec<PlanRow> {
    let mut folders: BTreeMap<String, Vec<&Found>> = BTreeMap::new();
    let mut rows = Vec::new();
    let all = manuscript(scan, record, kit);
    for part in scan.of(Role::Part) {
        let split = all
            .branches
            .iter()
            .any(|branch| branch.legacy.starts_with(&format!("{}#", part.rel)));
        if split {
            let notes = notes_in(&all, &part.rel);
            rows.push(split_row(&part.rel, &all.branches, kit, notes));
            continue;
        }
        let parent = part.rel.rsplit_once('/').map_or("", |(parent, _)| parent);
        folders.entry(parent.to_owned()).or_default().push(part);
    }
    rows.extend(
        folders
            .into_iter()
            .map(|(folder, parts)| folder_row(kit, &folder, parts.len())),
    );
    for guide in scan.of(Role::Guide) {
        rows.push(row(
            &guide.rel,
            "Guía del manuscrito".to_owned(),
            PlanKind::Guide,
            PlanHow::NoAi,
        ));
    }
    rows
}

/// How many editorial notes come out of the prose of a file.
fn notes_in(all: &Manuscript, file: &str) -> usize {
    all.notes
        .iter()
        .filter(|notes| notes.source == file)
        .flat_map(|notes| &notes.found)
        .map(|(_, spans)| spans.len())
        .sum()
}

/// The row of a folder of the manuscript that holds `count` parts, in the kit's words.
fn folder_row(kit: &Kit, folder: &str, count: usize) -> PlanRow {
    let depth = folder.split('/').count();
    let name = folder.rsplit('/').next().unwrap_or_default();
    let (number, _) = numbered(name);
    let part = kit.level("part");
    let noun = part.map_or("parte", |p| if count == 1 { &p.noun } else { &p.plural });
    let to = match (depth, number) {
        (3, Some(n)) => kit.level("chapter").map(|l| l.label_for(n)),
        (2, Some(n)) => kit.level("episode").map(|l| l.label_for(n)),
        _ => None,
    }
    .map_or_else(
        || format!("{count} {noun}"),
        |label| format!("{label} · {count} {noun}"),
    );
    PlanRow {
        from: format!("{folder}/"),
        to,
        kind: PlanKind::Branches,
        how: PlanHow::NoAi,
        detail: String::new(),
    }
}

/// The row of a file that holds an episode: what it holds, in the kit's words.
fn split_row(file: &str, branches: &[Branch], kit: &Kit, notes: usize) -> PlanRow {
    let inside: Vec<&Branch> = branches
        .iter()
        .filter(|branch| branch.legacy.starts_with(&format!("{file}#")))
        .collect();
    let count = |level: &str| inside.iter().filter(|branch| branch.level == level).count();
    let words: Vec<String> = kit
        .levels
        .iter()
        .skip(1)
        .filter_map(|level| {
            let number = count(&level.id);
            (number > 0).then(|| {
                format!(
                    "{number} {}",
                    if number == 1 {
                        &level.noun
                    } else {
                        &level.plural
                    }
                )
            })
        })
        .collect();
    let first = inside
        .iter()
        .find(|branch| {
            kit.levels
                .first()
                .is_some_and(|level| level.id == branch.level)
        })
        .or(inside.first());
    let head = first.map_or_else(String::new, |branch| {
        if branch.label.is_empty() {
            branch.title.clone()
        } else {
            format!("{} · {}", branch.label, branch.title)
        }
    });
    let mut to = if words.is_empty() {
        head
    } else {
        format!("{head} · {}", words.join(", "))
    };
    if notes > 0 {
        to.push_str(&format!(" · {notes} notas editoriales aparte, en notes.md"));
    }
    row(file, to, PlanKind::Branches, PlanHow::NoAi)
}

// ---------------------------------------------------------------------------------------------
// The groups of the proposal.

fn first_line(text: &str) -> String {
    let line = after_heading(text)
        .lines()
        .map(str::trim)
        .find(|line| !line.is_empty() && !line.starts_with('-'))
        .or_else(|| {
            after_heading(text)
                .lines()
                .map(|line| line.trim().trim_start_matches("- "))
                .find(|line| !line.is_empty())
        })
        .unwrap_or_default();
    line.chars().take(180).collect()
}

fn plain_item(id: String, name: String, fields: Vec<ItemField>) -> MigrationItem {
    MigrationItem {
        id,
        name,
        draft: false,
        fields,
        draft_from: None,
        kind: None,
        kinds: Vec::new(),
        section: false,
        dated: false,
        published: None,
    }
}

fn characters_group(scan: &Scan, record: &Record, kit: &Kit) -> MigrationGroup {
    MigrationGroup {
        kind: GroupKind::Characters,
        label: String::new(),
        source: None,
        by_ai: false,
        decision: record.decision(GroupKind::Characters),
        items: profiles(scan, record, kit)
            .iter()
            .map(|item| {
                let found = scan.find(&item.file);
                let quote = match (item.body, found.and_then(|found| found.text.as_deref())) {
                    (Some(body), Some(text)) => text[body.0..body.1].chars().take(180).collect(),
                    (None, Some(text)) => first_line(text),
                    _ => String::new(),
                };
                plain_item(
                    item.name_id(),
                    character_name(item, record),
                    vec![ItemField {
                        kind: ItemFieldKind::FromBible,
                        value: quote,
                    }],
                )
            })
            .collect(),
    }
}

fn bible_group(scan: &Scan, record: &Record, kit: &Kit) -> MigrationGroup {
    MigrationGroup {
        kind: GroupKind::Bible,
        label: String::new(),
        source: None,
        by_ai: false,
        decision: record.decision(GroupKind::Bible),
        items: bible_items(scan, record, kit)
            .into_iter()
            .map(|item| {
                let found = scan.find(&item.file);
                let quote = match (item.body, found.and_then(|found| found.text.as_deref())) {
                    (Some(body), Some(text)) => text[body.0..body.1].chars().take(180).collect(),
                    (None, Some(text)) => first_line(text),
                    _ => String::new(),
                };
                let name = if item.kind == BibleKind::Character {
                    character_name(&item, record)
                } else {
                    record.name_of(&item.id, &item.title)
                };
                MigrationItem {
                    kind: Some(item.kind),
                    kinds: if item.section {
                        SECTION_KINDS.to_vec()
                    } else {
                        BIBLE_KINDS.to_vec()
                    },
                    section: item.section,
                    ..plain_item(
                        item.id.clone(),
                        name,
                        vec![
                            ItemField {
                                kind: ItemFieldKind::Source,
                                value: item.file.clone(),
                            },
                            ItemField {
                                kind: ItemFieldKind::FromBible,
                                value: quote,
                            },
                        ],
                    )
                }
            })
            .collect(),
    }
}

fn graph_group(scan: &Scan, record: &Record, kit: &Kit) -> MigrationGroup {
    let mut buckets: BTreeMap<String, (BibleKind, Vec<GraphNote>)> = BTreeMap::new();
    for note in graph_notes(scan, record, kit) {
        buckets
            .entry(note.bucket.clone())
            .or_insert_with(|| (note.kind, Vec::new()))
            .1
            .push(note);
    }
    MigrationGroup {
        kind: GroupKind::Graph,
        label: String::new(),
        source: None,
        by_ai: false,
        decision: record.decision(GroupKind::Graph),
        items: buckets
            .into_iter()
            .map(|(bucket, (kind, notes))| {
                let names: Vec<&str> = notes
                    .iter()
                    .take(6)
                    .map(|note| note.title.as_str())
                    .collect();
                MigrationItem {
                    kind: Some(kind),
                    kinds: GRAPH_KINDS.to_vec(),
                    ..plain_item(
                        bucket_id(&bucket),
                        format!("{bucket} · {}", notes.len()),
                        vec![ItemField {
                            kind: ItemFieldKind::FromBible,
                            value: names.join(", "),
                        }],
                    )
                }
            })
            .collect(),
    }
}

fn documents_group(scan: &Scan, record: &Record, kit: &Kit) -> MigrationGroup {
    MigrationGroup {
        kind: GroupKind::Documents,
        label: String::new(),
        source: None,
        by_ai: false,
        decision: record.decision(GroupKind::Documents),
        items: documents(scan, kit)
            .into_iter()
            .map(|document| {
                plain_item(
                    document.id.to_owned(),
                    document.to.clone(),
                    vec![
                        ItemField {
                            kind: ItemFieldKind::Source,
                            value: document.from.clone(),
                        },
                        ItemField {
                            kind: ItemFieldKind::FromBible,
                            value: document.summary,
                        },
                    ],
                )
            })
            .collect(),
    }
}

fn branch_item(branch: Branch, kit: &Kit) -> MigrationItem {
    let mut fields = vec![ItemField {
        kind: ItemFieldKind::Level,
        value: if branch.label.is_empty() {
            kit.level(&branch.level)
                .map(|level| level.label_for(branch.order))
                .unwrap_or_default()
        } else {
            branch.label.clone()
        },
    }];
    if let Some(day) = &branch.published {
        fields.push(ItemField {
            kind: ItemFieldKind::Published,
            value: day.clone(),
        });
    }
    if let Some(hint) = &branch.hint {
        fields.push(ItemField {
            kind: ItemFieldKind::Status,
            value: hint.clone(),
        });
    }
    MigrationItem {
        id: format!("branches:{}", branch.legacy),
        name: branch.title,
        draft: branch.level == "part" && branch.published.is_none(),
        fields,
        draft_from: None,
        kind: None,
        kinds: Vec::new(),
        section: false,
        dated: true,
        published: branch.published,
    }
}

/// The groups of the proposal, with what the AI proposed and what the author decided.
pub(crate) fn groups(scan: &Scan, record: &Record, kit: &Kit) -> Vec<MigrationGroup> {
    let all = branches(scan, record, kit);
    let mut out = Vec::new();
    let needed = required_groups(scan, kit);
    if needed.contains(&GroupKind::Bible) {
        out.push(bible_group(scan, record, kit));
    }
    if needed.contains(&GroupKind::Graph) {
        out.push(graph_group(scan, record, kit));
    }
    out.push(characters_group(scan, record, kit));
    for kind in [GroupKind::Relationships, GroupKind::Secrets] {
        let ai: Vec<_> = record
            .ai
            .iter()
            .filter(|group| group.kind == kind)
            .collect();
        out.push(MigrationGroup {
            kind,
            label: String::new(),
            source: ai.first().map(|group| group.source.clone()),
            by_ai: true,
            decision: record.decision(kind),
            items: ai
                .iter()
                .flat_map(|group| &group.items)
                .map(|item| ai_item(item, kind, record, &all, kit))
                .collect(),
        });
    }
    out.push(MigrationGroup {
        kind: GroupKind::Branches,
        label: String::new(),
        source: None,
        by_ai: false,
        decision: record.decision(GroupKind::Branches),
        items: all
            .into_iter()
            .map(|branch| branch_item(branch, kit))
            .collect(),
    });
    if needed.contains(&GroupKind::Documents) {
        out.push(documents_group(scan, record, kit));
    }
    out
}

/// The branch a path of the manuscript stands for: the part or the folder it names, or the first part of the
/// file that holds many.
fn branch_of<'a>(path: &str, all: &'a [Branch]) -> Option<&'a Branch> {
    all.iter()
        .find(|branch| branch.legacy == path)
        .or_else(|| {
            all.iter().find(|branch| {
                branch.legacy.starts_with(&format!("{path}#")) && branch.level == "part"
            })
        })
        .or_else(|| {
            all.iter()
                .find(|branch| path.starts_with(&format!("{}/", branch.legacy)))
        })
}

fn draft_from(path: &str, all: &[Branch], kit: &Kit) -> DraftFrom {
    let mut chain = Vec::new();
    let mut at = branch_of(path, all);
    while let Some(branch) = at {
        chain.push(branch);
        at = branch
            .parent
            .as_deref()
            .and_then(|parent| all.iter().find(|known| known.legacy == parent));
    }
    chain.reverse();
    let mut place: Vec<PlaceLevel> = chain
        .iter()
        .filter_map(|branch| {
            let level = kit.level(&branch.level)?;
            let label = level.label_for(branch.order);
            Some(PlaceLevel {
                noun: level.noun.clone(),
                number: label
                    .strip_prefix(&level.label)
                    .unwrap_or(&label)
                    .trim()
                    .to_owned(),
                gender: match level.gender {
                    vivarium_core::Gender::Masculine => crate::payload::Gender::Masculine,
                    vivarium_core::Gender::Feminine => crate::payload::Gender::Feminine,
                },
            })
        })
        .collect();
    if place.len() > 2 {
        place.remove(0);
    }
    DraftFrom {
        path: path.to_owned(),
        place,
    }
}

fn ai_item(
    item: &super::record::AiItem,
    kind: GroupKind,
    record: &Record,
    all: &[Branch],
    kit: &Kit,
) -> MigrationItem {
    let mut fields = Vec::new();
    if kind == GroupKind::Relationships {
        fields.push(ItemField {
            kind: ItemFieldKind::Between,
            value: item.between.join(" · "),
        });
        if let Some(label) = record.label_of(&item.id, item.label.as_ref()) {
            fields.push(ItemField {
                kind: ItemFieldKind::Label,
                value: label,
            });
        }
    } else {
        fields.push(ItemField {
            kind: ItemFieldKind::KnownBy,
            value: item
                .known_by
                .iter()
                .map(|known| known.who.as_str())
                .collect::<Vec<_>>()
                .join(" · "),
        });
    }
    fields.push(ItemField {
        kind: ItemFieldKind::FromBible,
        value: item.quote.clone(),
    });
    MigrationItem {
        draft: item.draft_from.is_some(),
        draft_from: item
            .draft_from
            .as_deref()
            .map(|path| draft_from(path, all, kit)),
        ..plain_item(
            item.id.clone(),
            record.name_of(&item.id, &item.name),
            fields,
        )
    }
}

/// Whether a group has been decided as accepted.
pub(crate) fn accepted(record: &Record, kind: GroupKind) -> bool {
    record.decision(kind) == GroupDecision::Accepted
}
