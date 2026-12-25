//! Bringing in the whole author space, not only the novel: every folder or file of it that is a work
//! of its own, with the kit it will have and the name it will be called, and the name of the space. The
//! plan is read without writing anything; the author confirms it, and only then is anything written.
//!
//! A work is found by what the author said (`vivarium.obra` and `tipo_de_obra` in the front matter of its
//! `index.md` or its file), else by the words of the kits (`bringInWords`), and is asked for when neither
//! decides. A path never comes from a label or from a title: it is a name the folder already has, made
//! safe, and every read goes through an opened [`Directory`], which refuses `..`, absolute paths and links.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use serde::{Deserialize, Serialize};
use ts_rs::TS;
use vivarium_core::{
    BranchSpec, Kit, Labels, branch_file, front_field, heading, index_file, read_labels, slug,
    work_title,
};

use super::units::{Make, Unit, Write, archive_index};
use super::view::MigrationStage;
use crate::store::Directory;

/// The folders of the space that hold works of their own, one for each subfolder.
const WORK_FOLDERS: [&str; 2] = ["obras", "works"];
/// Folders of the space that are never a work: the author's own layer and what is never touched.
const NOT_WORKS: [&str; 11] = [
    "skills",
    "voice",
    "practice",
    "escritura",
    "marca",
    "redes",
    "output",
    "social",
    "brand",
    "archive",
    "notebook",
];
/// What is never touched, read or brought in, beside the folders above.
const NEVER_TOUCHED: [&str; 3] = ["AGENTS.md", "CLAUDE.md", ".remember"];
/// Files of a folder of texts that are not texts of the work.
const NOT_TEXTS: [&str; 2] = ["index.md", "README.md"];

/// Whether a folder of the space is the author's own layer, or one that is never touched: it is no work to add.
pub(crate) fn is_the_authors_own(name: &str) -> bool {
    NOT_WORKS.contains(&name) || NEVER_TOUCHED.contains(&name)
}

/// Whether a folder holds works, one for each folder inside it.
pub(crate) fn holds_works(name: &str) -> bool {
    WORK_FOLDERS.contains(&name)
}

/// What a work is made of, in the space.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum WorkHow {
    /// A folder in the author's own format: its bible and its manuscript. It goes through the whole proposal.
    Novel,
    /// A folder of texts: each file is a branch of the work.
    Folder,
    /// A single file that is a work of its own.
    File,
}

/// Where the kit of a work came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum KitBy {
    /// The author said it: `tipo_de_obra`.
    Label,
    /// The words of a kit name the folder.
    Words,
    /// The author chose it in the plan.
    Chosen,
    /// Nothing says it: the author is asked.
    Asked,
}

/// Where the name of the space came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum NameSource {
    /// The author wrote it.
    Chosen,
    /// The space already has one in `vivarium.yml`.
    Existing,
    /// The space's own label: `vivarium: { espacio: "…" }` in its `vivarium.yml` or its `index.md`.
    Label,
    /// The name of the folder, made readable: nothing else says it, and the author may change it.
    Folder,
}

/// A kit the author can choose for a work.
#[derive(Debug, Clone, Serialize, TS)]
pub struct KitOption {
    pub id: String,
    pub name: String,
}

/// The name the space will have.
#[derive(Debug, Clone, Serialize, TS)]
pub struct SpaceName {
    pub value: String,
    pub source: NameSource,
}

/// One work of the space, as the plan shows it.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct PlannedWork {
    /// The folder or file it is made of, relative to the space.
    pub source: String,
    /// The folder it will be in the space.
    pub id: String,
    pub how: WorkHow,
    /// The id of its kit and the name of it, as the author reads it.
    pub kit: String,
    pub kit_name: String,
    pub kit_by: KitBy,
    /// What it will be called.
    pub title: String,
    /// How many files it holds.
    pub files: u32,
    /// Whether it is brought in: a file nobody labelled is not, until the author asks.
    pub included: bool,
    /// Where it stands once the plan was applied.
    pub stage: Option<MigrationStage>,
}

/// Two files that may be the same text, for the author to decide.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Duplicate {
    pub first: String,
    pub second: String,
    /// Whether their text is the same, front matter aside.
    pub same: bool,
    /// What the author decided: the path left out, or `both`. Nothing until she decides, unless the
    /// text is the same and one of them is loose in the folder of works.
    pub decision: Option<String>,
}

/// The plan for the whole space.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct SpacePlan {
    pub name: SpaceName,
    pub works: Vec<PlannedWork>,
    pub kits: Vec<KitOption>,
    pub duplicates: Vec<Duplicate>,
    /// What is left alone, whatever happens: `marca/`, `redes/`, `output/`, `AGENTS.md`.
    pub untouched: Vec<String>,
    /// The author's guides of the craft the chat can read where they are.
    pub guides: Vec<String>,
    /// Whether everything the author has to say is said.
    pub ready: bool,
    /// Whether the plan was applied already.
    pub applied: bool,
}

/// What the author decided in the plan, kept in the space's own `.vivarium/`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub(crate) struct SpaceRecord {
    pub(crate) name: Option<String>,
    pub(crate) kits: Vec<(String, String)>,
    pub(crate) titles: Vec<(String, String)>,
    pub(crate) included: Vec<(String, bool)>,
    /// For each pair of duplicates, `first|second`, what was decided: the path left out or `both`.
    pub(crate) duplicates: Vec<(String, String)>,
    pub(crate) applied: bool,
}

pub(crate) const RECORD: &str = ".vivarium/migration-space.json";

impl SpaceRecord {
    fn set<T: PartialEq + Clone>(list: &mut Vec<(String, T)>, key: &str, value: Option<T>) {
        list.retain(|(known, _)| known != key);
        if let Some(value) = value {
            list.push((key.to_owned(), value));
        }
    }

    pub(crate) fn choose_kit(&mut self, source: &str, kit: Option<String>) {
        Self::set(&mut self.kits, source, kit);
    }

    pub(crate) fn choose_title(&mut self, source: &str, title: Option<String>) {
        Self::set(&mut self.titles, source, title);
    }

    pub(crate) fn include(&mut self, source: &str, included: Option<bool>) {
        Self::set(&mut self.included, source, included);
    }

    pub(crate) fn decide_duplicate(&mut self, key: &str, decision: Option<String>) {
        Self::set(&mut self.duplicates, key, decision);
    }

    fn find<'a, T>(list: &'a [(String, T)], key: &str) -> Option<&'a T> {
        list.iter()
            .find(|(known, _)| known == key)
            .map(|(_, value)| value)
    }
}

/// One file of a work, read.
#[derive(Debug, Clone)]
struct SourceFile {
    rel: String,
    text: String,
    labels: Labels,
}

/// A folder or a file of the space that may be a work, as it was found.
#[derive(Debug, Clone)]
struct Found {
    source: String,
    how: WorkHow,
    files: Vec<SourceFile>,
    /// The `index.md` of a folder of texts.
    index: Option<SourceFile>,
    /// What its own labels say: those of its index, or of its file.
    labels: Labels,
}

fn read_file(space: &Directory, rel: &str) -> Option<SourceFile> {
    let bytes = space.read(Path::new(rel)).ok()?;
    let text = String::from_utf8(bytes).ok()?;
    let labels = read_labels(&text);
    Some(SourceFile {
        rel: rel.to_owned(),
        text,
        labels,
    })
}

fn names(space: &Directory, rel: &str) -> Vec<(String, bool)> {
    let mut found: Vec<(String, bool)> = space
        .entries(Path::new(rel))
        .unwrap_or_default()
        .into_iter()
        .filter_map(|(name, folder)| Some((name.into_string().ok()?, folder)))
        .filter(|(name, _)| !name.starts_with('.'))
        .collect();
    found.sort();
    found
}

fn join(rel: &str, name: &str) -> String {
    if rel.is_empty() {
        name.to_owned()
    } else {
        format!("{rel}/{name}")
    }
}

/// A folder whose own files are texts: its Markdown files, but its `index.md` and its `README.md`.
fn folder_found(space: &Directory, rel: &str) -> Option<Found> {
    let index = read_file(space, &join(rel, "index.md"));
    let mut files = Vec::new();
    for (name, folder) in names(space, rel) {
        if folder || !name.ends_with(".md") || NOT_TEXTS.contains(&name.as_str()) {
            continue;
        }
        if let Some(file) = read_file(space, &join(rel, &name))
            && !file.labels.ignored()
        {
            files.push(file);
        }
    }
    (!files.is_empty()).then(|| Found {
        source: rel.to_owned(),
        how: WorkHow::Folder,
        labels: index
            .as_ref()
            .map(|index| index.labels.clone())
            .unwrap_or_default(),
        files,
        index,
    })
}

/// Every folder or file of the space that is, or may be, a work.
fn discover(space: &Directory, root: &Path) -> Vec<Found> {
    let mut out = Vec::new();
    for (name, folder) in names(space, "") {
        if NOT_WORKS.contains(&name.as_str()) || NEVER_TOUCHED.contains(&name.as_str()) {
            continue;
        }
        if !folder {
            continue;
        }
        if WORK_FOLDERS.contains(&name.as_str()) {
            out.extend(works_folder(space, &name));
        } else if super::scan::is_candidate(&root.join(&name)) {
            out.push(Found {
                source: name.clone(),
                how: WorkHow::Novel,
                files: Vec::new(),
                index: None,
                labels: Labels::default(),
            });
        } else if let Some(found) = folder_found(space, &name)
            && found.labels.work.is_some()
            && !already_a_work(space, &name)
        {
            out.push(found);
        }
    }
    out
}

/// Whether the folder already holds a work of Vivarium's: its index names a kit.
fn already_a_work(space: &Directory, rel: &str) -> bool {
    read_file(space, &join(rel, "index.md"))
        .is_some_and(|index| front_field(&index.text, "x-vivarium-kit").is_some())
}

/// The works a folder of works holds: each subfolder, and each file that says it is a work of its own.
fn works_folder(space: &Directory, rel: &str) -> Vec<Found> {
    let mut out = Vec::new();
    for (name, folder) in names(space, rel) {
        let path = join(rel, &name);
        if folder {
            if let Some(mut found) = folder_found(space, &path) {
                // A file of the folder that says it is a work of its own is one, and not a part of it.
                let (own, rest): (Vec<_>, Vec<_>) = found
                    .files
                    .into_iter()
                    .partition(|file| file.labels.work.is_some());
                found.files = rest;
                out.extend(own.into_iter().map(file_found));
                if !found.files.is_empty() {
                    out.push(found);
                }
            }
        } else if name.ends_with(".md")
            && !NOT_TEXTS.contains(&name.as_str())
            && let Some(file) = read_file(space, &path)
            && !file.labels.ignored()
        {
            out.push(file_found(file));
        }
    }
    out
}

fn file_found(file: SourceFile) -> Found {
    Found {
        source: file.rel.clone(),
        how: WorkHow::File,
        labels: file.labels.clone(),
        files: vec![file],
        index: None,
    }
}

/// The kit a word names: its id or its name, as the author wrote it in `tipo_de_obra`.
fn kit_named(word: &str) -> Option<&'static crate::kit::KitData> {
    let word = slug(word);
    crate::kit::registry()
        .iter()
        .find(|data| slug(&data.kit.id) == word || slug(&data.kit.name) == word)
}

/// The kit whose words name a folder, when exactly one kit does: the whole name of the folder is one of
/// the words of a type, or one of its words is a word of the folder's name.
fn kit_by_words(name: &str) -> Option<&'static crate::kit::KitData> {
    let folder = slug(name);
    let tokens: BTreeSet<&str> = folder.split('-').collect();
    let matching: Vec<&crate::kit::KitData> = crate::kit::registry()
        .iter()
        .filter(|data| {
            data.kit
                .types
                .iter()
                .flat_map(|kind| &kind.bring_in_words)
                .map(|word| slug(word))
                .any(|word| word == folder || tokens.contains(word.as_str()))
        })
        .collect();
    match matching.as_slice() {
        [one] => Some(one),
        _ => None,
    }
}

/// The kit a found work has, and where it came from.
fn kit_of(
    found: &Found,
    default: &'static crate::kit::KitData,
    record: &SpaceRecord,
) -> (&'static crate::kit::KitData, KitBy) {
    if let Some(data) =
        SpaceRecord::find(&record.kits, &found.source).and_then(|id| crate::kit::kit_data(id))
    {
        return (data, KitBy::Chosen);
    }
    if found.how == WorkHow::Novel {
        return (default, KitBy::Label);
    }
    if let Some(data) = found.labels.work_kind.as_deref().and_then(kit_named) {
        return (data, KitBy::Label);
    }
    let name = Path::new(&found.source)
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default();
    let name = if found.how == WorkHow::File {
        stem(&name)
    } else {
        name
    };
    if let Some(data) = kit_by_words(&name) {
        return (data, KitBy::Words);
    }
    (short_default(default), KitBy::Asked)
}

/// The kit offered when nothing says: the one for short texts, or else the first there is.
fn short_default(first: &'static crate::kit::KitData) -> &'static crate::kit::KitData {
    crate::kit::kit_data("short-prose").unwrap_or(first)
}

fn stem(rel: &str) -> String {
    let name = rel.rsplit('/').next().unwrap_or(rel);
    name.strip_suffix(".md").unwrap_or(name).to_owned()
}

/// What a text is called: the title its front matter gives, the first heading, or its file name.
fn title_of_file(file: &SourceFile) -> String {
    front_field(&file.text, "title")
        .or_else(|| heading(&file.text))
        .unwrap_or_else(|| work_title(&stem(&file.rel)))
}

/// What a work is called: what the author said, else what it is made of.
fn title_of(found: &Found, record: &SpaceRecord, offered_novel: &str) -> String {
    if let Some(title) = SpaceRecord::find(&record.titles, &found.source) {
        return title.clone();
    }
    if let Some(title) = &found.labels.work {
        return title.clone();
    }
    match found.how {
        WorkHow::Novel => offered_novel.to_owned(),
        WorkHow::File => found.files.first().map_or_else(String::new, title_of_file),
        WorkHow::Folder => work_title(
            Path::new(&found.source)
                .file_name()
                .and_then(|name| name.to_str())
                .unwrap_or_default(),
        ),
    }
}

/// The text of a file without its front matter, trimmed: what two files are compared by.
fn body_of(text: &str) -> String {
    let parts = vivarium_core::split(text);
    let body = &parts.body[vivarium_core::leading_len(parts.body)..];
    body.trim().to_owned()
}

fn depth(rel: &str) -> usize {
    rel.split('/').count()
}

/// The pairs of files that may be the same text: the same file name, or the same words.
fn duplicates_of(found: &[Found], record: &SpaceRecord) -> Vec<Duplicate> {
    let all: Vec<&SourceFile> = found.iter().flat_map(|work| &work.files).collect();
    let mut out = Vec::new();
    for (n, first) in all.iter().enumerate() {
        for second in &all[n + 1..] {
            let same = body_of(&first.text) == body_of(&second.text);
            if !same && slug(&stem(&first.rel)) != slug(&stem(&second.rel)) {
                continue;
            }
            let key = format!("{}|{}", first.rel, second.rel);
            let loose = [first, second]
                .into_iter()
                .filter(|file| depth(&file.rel) == 2)
                .map(|file| file.rel.clone())
                .collect::<Vec<_>>();
            let by_default = match (same, loose.as_slice()) {
                (true, [one]) => Some(one.clone()),
                _ => None,
            };
            out.push(Duplicate {
                first: first.rel.clone(),
                second: second.rel.clone(),
                same,
                decision: SpaceRecord::find(&record.duplicates, &key)
                    .cloned()
                    .or(by_default),
            });
        }
    }
    out
}

/// The name the space's own label gives it, when one exists: in `vivarium.yml` or in the `index.md` of its top.
fn label_name(space: &Directory) -> Option<String> {
    let read = |file: &str| String::from_utf8(space.read(Path::new(file)).ok()?).ok();
    let from_marker =
        read("vivarium.yml").and_then(|text| read_labels(&format!("---\n{text}\n---\n")).space);
    from_marker.or_else(|| read("index.md").and_then(|text| read_labels(&text).space))
}

/// A folder name read as words: hyphens and underscores are spaces and each word has a capital.
pub(crate) fn readable(name: &str) -> String {
    name.split(['-', '_', ' '])
        .filter(|word| !word.is_empty())
        .map(|word| {
            let mut chars = word.chars();
            chars.next().map_or_else(String::new, |first| {
                first.to_uppercase().chain(chars).collect()
            })
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// The name the space will have.
fn name_of(space: &Directory, root: &Path, record: &SpaceRecord) -> SpaceName {
    if let Some(name) = record.name.clone().filter(|name| !name.trim().is_empty()) {
        return SpaceName {
            value: name,
            source: NameSource::Chosen,
        };
    }
    if let Some(name) = crate::space::display_name(root) {
        return SpaceName {
            value: name,
            source: NameSource::Existing,
        };
    }
    match label_name(space) {
        Some(name) => SpaceName {
            value: name,
            source: NameSource::Label,
        },
        None => SpaceName {
            value: readable(&crate::space::folder_name(root)),
            source: NameSource::Folder,
        },
    }
}

/// A folder name for a work that nothing in the space holds yet.
fn free_id(taken: &mut BTreeSet<String>, wanted: &str) -> String {
    let base = match slug(wanted) {
        base if base.is_empty() => "obra".to_owned(),
        base => base,
    };
    let mut chosen = base.clone();
    let mut n = 2;
    while !taken.insert(chosen.to_lowercase()) {
        chosen = format!("{base}-{n}");
        n += 1;
    }
    chosen
}

/// What the plan holds before anything is applied, kept with the files each work is made of.
pub(crate) struct Resolved {
    pub(crate) work: PlannedWork,
    /// The files of the folder that stay where they are because the author left them out.
    left_out: BTreeSet<String>,
    /// The files the author decided against by name, of two that were the same title: they go to the archive
    /// of the work that holds them.
    archived: BTreeSet<String>,
    /// For a file kept in the place of its twin, the path of the twin: it is read in that order.
    sort_as: BTreeMap<String, String>,
    /// Those of a work that is not brought in at all: they go to the archive of the work with the one she kept.
    handed: Vec<SourceFile>,
    found: Found,
    data: &'static crate::kit::KitData,
}

/// The files the author leaves out: the one she said, or the loose one when two are the same text.
fn left_out_of(duplicates: &[Duplicate]) -> BTreeSet<String> {
    duplicates
        .iter()
        .filter_map(|duplicate| duplicate.decision.clone())
        .filter(|decision| decision != "both")
        .collect()
}

/// The files the author decided against by name, each with the one she kept in its place: a pair whose
/// decision was not only the default of the loose file being left out. Each one is `(kept, archived)`.
fn decided_by_name(duplicates: &[Duplicate], record: &SpaceRecord) -> Vec<(String, String)> {
    let mut pairs = Vec::new();
    for duplicate in duplicates {
        let key = format!("{}|{}", duplicate.first, duplicate.second);
        let Some(said) = SpaceRecord::find(&record.duplicates, &key) else {
            continue;
        };
        for (left, other) in [
            (&duplicate.first, &duplicate.second),
            (&duplicate.second, &duplicate.first),
        ] {
            if said == left {
                pairs.push((other.clone(), left.clone()));
            }
        }
    }
    pairs
}

/// The file she kept of two with one title takes the place of the other in the work that holds it: it is
/// moved into that work's files, and out of the work it was in (a loose file is then no work). Only a work
/// made of a folder holds a place; when neither file is in one, the kept file follows the rules of a loose one.
/// Gives, for each file that took a place, the path of the file whose place it took.
fn take_the_place(found: &mut Vec<Found>, pairs: &[(String, String)]) -> BTreeMap<String, String> {
    let mut placed = BTreeMap::new();
    for (kept, archived) in pairs {
        let holds = |work: &Found, rel: &String| work.files.iter().any(|file| &file.rel == rel);
        let Some(twin) = found
            .iter()
            .position(|work| work.how == WorkHow::Folder && holds(work, archived))
        else {
            continue;
        };
        let Some(from) = found
            .iter()
            .position(|work| holds(work, kept) && !holds(work, archived))
        else {
            continue;
        };
        let at = found[from].files.iter().position(|file| &file.rel == kept);
        let Some(file) = at.map(|at| found[from].files.remove(at)) else {
            continue;
        };
        found[twin].files.push(file);
        placed.insert(kept.clone(), archived.clone());
        if found[from].files.is_empty() && found[from].how == WorkHow::File {
            found.remove(from);
        }
    }
    placed
}

/// A file she decided against that sits in a work with nothing left to bring in has no work to archive it:
/// the work of the file she kept does.
fn hand_over_the_archived(resolved: &mut [Resolved], pairs: &[(String, String)]) {
    for (kept, archived) in pairs {
        let Some(file) = resolved
            .iter()
            .filter(|made| !made.work.included)
            .find_map(|made| made.found.files.iter().find(|file| &file.rel == archived))
            .cloned()
        else {
            continue;
        };
        if let Some(keeper) = resolved
            .iter_mut()
            .find(|made| made.found.files.iter().any(|file| &file.rel == kept))
        {
            keeper.handed.push(file);
        }
    }
}

/// The kit of the work that holds the file a kept one took the place of: a text she kept is of the kind of
/// the texts around the one she put aside, and she is not asked again.
fn kit_of_twins(
    found: &[Found],
    pairs: &[(String, String)],
    default: &'static crate::kit::KitData,
    record: &SpaceRecord,
) -> BTreeMap<String, (&'static crate::kit::KitData, KitBy)> {
    let mut out = BTreeMap::new();
    for (kept, archived) in pairs {
        let twin = found
            .iter()
            .find(|work| work.files.iter().any(|file| &file.rel == archived));
        if let Some(work) = twin {
            let (data, by) = kit_of(work, default, record);
            if by != KitBy::Asked {
                out.insert(kept.clone(), (data, by));
            }
        }
    }
    out
}

/// What every work of the plan is resolved against.
struct Context<'a> {
    default: &'static crate::kit::KitData,
    left_out: BTreeSet<String>,
    /// The files the author decided against by name, and the ones she kept in their place.
    archived: BTreeSet<String>,
    kept: BTreeSet<String>,
    /// For a file kept in the place of its twin, the twin's path: the order it takes in the work.
    sort_as: BTreeMap<String, String>,
    /// The kit a kept file takes from the work its twin was in.
    twin_kits: BTreeMap<String, (&'static crate::kit::KitData, KitBy)>,
    offered_novel: &'a dyn Fn(&str) -> String,
}

/// The kit of a work, or the one of the work a file she kept took the place of when nothing else says.
fn kit_with_twin(
    work: &Found,
    record: &SpaceRecord,
    context: &Context<'_>,
) -> (&'static crate::kit::KitData, KitBy) {
    let twin = work
        .files
        .iter()
        .find_map(|file| context.twin_kits.get(&file.rel))
        .copied();
    match (kit_of(work, context.default, record), twin) {
        ((_, KitBy::Asked), Some(twin)) => twin,
        (found, _) => found,
    }
}

/// A found work as the plan shows it: its kit, its folder in the space, its name and whether it is brought in.
fn resolve_one(
    work: Found,
    record: &SpaceRecord,
    context: &Context<'_>,
    taken: &mut BTreeSet<String>,
) -> Resolved {
    let (data, kit_by) = kit_with_twin(&work, record, context);
    let id = match work.how {
        WorkHow::Novel => work.source.clone(),
        _ if in_place(&work) => work.source.clone(),
        _ => {
            let name = Path::new(&work.source)
                .file_stem()
                .and_then(|name| name.to_str())
                .unwrap_or_default()
                .to_owned();
            free_id(taken, &name)
        }
    };
    let title = title_of(&work, record, &(context.offered_novel)(&work.source));
    let kept = work
        .files
        .iter()
        .filter(|file| !context.left_out.contains(&file.rel))
        .count();
    let kept_by_name = work
        .files
        .iter()
        .any(|file| context.kept.contains(&file.rel));
    let included = match SpaceRecord::find(&record.included, &work.source) {
        Some(included) => *included,
        None => work.how != WorkHow::File || work.labels.work.is_some() || kept_by_name,
    } && (work.how == WorkHow::Novel || kept > 0);
    Resolved {
        left_out: context.left_out.clone(),
        archived: context.archived.clone(),
        sort_as: context.sort_as.clone(),
        handed: Vec::new(),
        work: PlannedWork {
            source: work.source.clone(),
            id,
            how: work.how,
            kit: data.kit.id.clone(),
            kit_name: data.kit.name.clone(),
            kit_by,
            title,
            files: u32::try_from(kept).unwrap_or(u32::MAX),
            included,
            stage: None,
        },
        found: work,
        data,
    }
}

/// Whether the author has nothing left to say: every work she brings has its kit, and every pair of files
/// she brings together is decided.
fn is_ready(resolved: &[Resolved], duplicates: &[Duplicate]) -> bool {
    resolved
        .iter()
        .filter(|made| made.work.included)
        .all(|made| made.work.kit_by != KitBy::Asked)
        && duplicates
            .iter()
            .filter(|duplicate| asks_the_author(duplicate, resolved))
            .all(|duplicate| duplicate.decision.is_some())
}

/// The plan, and what each work is made of.
pub(crate) fn resolve(
    space: &Path,
    record: &SpaceRecord,
    offered_novel: impl Fn(&str) -> String,
) -> (SpacePlan, Vec<Resolved>) {
    let (Ok(directory), Some(default)) = (Directory::open(space), crate::kit::registry().first())
    else {
        return empty();
    };
    let mut found = discover(&directory, space);
    let duplicates = duplicates_of(&found, record);
    let pairs = decided_by_name(&duplicates, record);
    let sort_as = take_the_place(&mut found, &pairs);
    let twin_kits = kit_of_twins(&found, &pairs, default, record);
    let context = Context {
        default,
        left_out: left_out_of(&duplicates),
        archived: pairs.iter().map(|(_, archived)| archived.clone()).collect(),
        kept: pairs.iter().map(|(kept, _)| kept.clone()).collect(),
        twin_kits,
        sort_as,
        offered_novel: &offered_novel,
    };
    let mut taken: BTreeSet<String> = names(&directory, "")
        .into_iter()
        .map(|(name, _)| name.to_lowercase())
        .collect();
    let mut resolved: Vec<Resolved> = found
        .into_iter()
        .map(|work| resolve_one(work, record, &context, &mut taken))
        .collect();
    hand_over_the_archived(&mut resolved, &pairs);
    let plan = SpacePlan {
        name: name_of(&directory, space, record),
        works: resolved.iter().map(|made| made.work.clone()).collect(),
        kits: crate::kit::registry()
            .iter()
            .map(|data| KitOption {
                id: data.kit.id.clone(),
                name: data.kit.name.clone(),
            })
            .collect(),
        ready: is_ready(&resolved, &duplicates),
        duplicates,
        untouched: untouched(&directory),
        guides: guides(&directory),
        applied: record.applied,
    };
    (plan, resolved)
}

fn empty() -> (SpacePlan, Vec<Resolved>) {
    (
        SpacePlan {
            name: SpaceName {
                value: String::new(),
                source: NameSource::Folder,
            },
            works: Vec::new(),
            kits: Vec::new(),
            duplicates: Vec::new(),
            untouched: Vec::new(),
            guides: Vec::new(),
            ready: false,
            applied: false,
        },
        Vec::new(),
    )
}

/// Whether a folder of texts is a work where it stands: a top folder of the space, not one of `obras/`.
fn in_place(work: &Found) -> bool {
    work.how == WorkHow::Folder && !work.source.contains('/')
}

/// Whether the author has to say which of two files of the same title she keeps: at least one of them is
/// in a work she brings.
fn asks_the_author(duplicate: &Duplicate, resolved: &[Resolved]) -> bool {
    let included = |rel: &str| {
        resolved
            .iter()
            .any(|made| made.work.included && made.found.files.iter().any(|file| file.rel == rel))
    };
    included(&duplicate.first) || included(&duplicate.second)
}

fn untouched(space: &Directory) -> Vec<String> {
    names(space, "")
        .into_iter()
        .map(|(name, folder)| if folder { format!("{name}/") } else { name })
        .chain(
            space
                .entries(Path::new(""))
                .unwrap_or_default()
                .into_iter()
                .filter_map(|(name, _)| name.into_string().ok())
                .filter(|name| name == ".remember"),
        )
        .filter(|name| {
            let bare = name.trim_end_matches('/');
            [
                "marca",
                "redes",
                "output",
                "social",
                "brand",
                "AGENTS.md",
                "CLAUDE.md",
                ".remember",
            ]
            .contains(&bare)
        })
        .collect()
}

fn guides(space: &Directory) -> Vec<String> {
    let mut found: Vec<String> = names(space, "escritura")
        .into_iter()
        .filter(|(name, folder)| !folder && name.ends_with(".md"))
        .map(|(name, _)| format!("escritura/{name}"))
        .collect();
    if names(space, "")
        .iter()
        .any(|(name, folder)| !folder && name == "origen.md")
    {
        found.push("origen.md".to_owned());
    }
    found
}

// ---------------------------------------------------------------------------------------------
// The units of a work made of texts.

/// The type whose nodes are the texts of a work: the last type that is published and is not verse.
fn leaf_of(kit: &Kit) -> String {
    kit.types
        .iter()
        .rev()
        .find(|kind| kind.publishable && !kind.verse)
        .or_else(|| kit.types.iter().rev().find(|kind| kind.publishable))
        .or_else(|| kit.types.last())
        .map_or_else(|| "part".to_owned(), |kind| kind.id.clone())
}

/// The type for a text the author wrote in lines, one line to a row: a type of the kit that is published and
/// is verse, when the leaf is not it.
fn lined_leaf_of(kit: &Kit, leaf: &str) -> Option<String> {
    kit.types
        .iter()
        .find(|kind| kind.publishable && kind.verse && kind.id != leaf)
        .map(|kind| kind.id.clone())
}

/// Whether a text has a paragraph of lines that single line breaks separate, with no hard break marked in it:
/// read as prose, those lines would run together into one.
fn is_in_lines(text: &str) -> bool {
    let body = vivarium_core::split(text).body;
    body.split("\n\n").any(|block| {
        let rows: Vec<&str> = block.lines().filter(|row| !row.trim().is_empty()).collect();
        rows.len() >= 2
            && rows.iter().all(|row| {
                let row = row.trim_start();
                !row.starts_with(['#', '>', '|', '-', '*', '+', '`'])
                    && !row.starts_with(|c: char| c.is_ascii_digit())
            })
            && !rows
                .iter()
                .any(|row| row.ends_with("  ") || row.ends_with('\\'))
    })
}

/// A name nobody in the work has, from a file name: its slug, or a number after it when taken.
fn unique(taken: &mut BTreeSet<String>, wanted: &str) -> String {
    let base = match slug(wanted) {
        base if base.is_empty() => "texto".to_owned(),
        base => base,
    };
    let mut chosen = base.clone();
    let mut n = 2;
    while !taken.insert(chosen.clone()) {
        chosen = format!("{base}-{n}");
        n += 1;
    }
    chosen
}

/// The file of a text in the archive of its work: its own name, or a number after it when taken.
fn kept_name(taken: &mut BTreeSet<String>, rel: &str) -> String {
    let original = rel.rsplit('/').next().unwrap_or(rel);
    let stem = original.strip_suffix(".md").unwrap_or(original);
    let mut chosen = original.to_owned();
    let mut count = 2;
    while !taken.insert(chosen.to_lowercase()) {
        chosen = format!("{stem}-{count}.md");
        count += 1;
    }
    chosen
}

/// Where a text of a work goes: the work's folder, the type of its branches and its place among them.
struct Text<'a> {
    id: &'a str,
    leaf: &'a str,
    order: usize,
}

fn text_unit(
    file: &SourceFile,
    which: &Text<'_>,
    branches: &mut BTreeSet<String>,
    archive: &mut BTreeSet<String>,
) -> Unit {
    let title = title_of_file(file);
    let name = unique(branches, &stem(&file.rel));
    let kept = kept_name(archive, &file.rel);
    let text = branch_file(&BranchSpec {
        due: None,
        level: which.leaf,
        title: &title,
        order: u32::try_from(which.order).unwrap_or(u32::MAX),
        published: None,
        approved: false,
        planned: None,
        label: None,
        named: true,
        number: None,
        body: &file.text,
    });
    Unit {
        label: format!("Obra · {title}"),
        moves: vec![file.rel.clone()],
        to: vec![format!("{}/archive/{kept}", which.id)],
        writes: vec![Write {
            target: format!("{}/branches/{name}.md", which.id),
            make: Make::Text { text },
        }],
    }
}

/// The index of the work, made last; the index the folder had goes to the archive with its bytes.
fn index_unit(made: &Resolved) -> Unit {
    let work = &made.work;
    let kit = &made.data.kit;
    let form = match work.how {
        WorkHow::File => crate::kit::single_form(&kit.id),
        _ => crate::kit::collection_form(&kit.id),
    }
    .unwrap_or_default();
    let mut index = Unit {
        label: "Índice".to_owned(),
        moves: Vec::new(),
        to: Vec::new(),
        writes: vec![Write {
            target: format!("{}/index.md", work.id),
            make: Make::Text {
                text: index_file(&work.title, &kit.id, &form),
            },
        }],
    };
    if let Some(legacy) = &made.found.index {
        index.moves.push(legacy.rel.clone());
        index
            .to
            .push(format!("{}/archive/legacy-index.md", work.id));
    }
    index
}

/// The conversion of a work made of texts: each text goes to the archive as it is, and a branch with the
/// same bytes under its new front matter takes its place; the index of the work is made last.
pub(crate) fn units(made: &Resolved) -> Vec<Unit> {
    let leaf = leaf_of(&made.data.kit);
    let lined = lined_leaf_of(&made.data.kit, &leaf);
    let mut branches = BTreeSet::new();
    let mut archive = BTreeSet::from(["legacy-index.md".to_owned(), "index.md".to_owned()]);
    let mut files: Vec<&SourceFile> = made
        .found
        .files
        .iter()
        .filter(|file| !made.left_out.contains(&file.rel))
        .collect();
    files.sort_by_key(|file| {
        made.sort_as
            .get(&file.rel)
            .unwrap_or(&file.rel)
            .to_lowercase()
    });
    let mut units: Vec<Unit> = files
        .iter()
        .enumerate()
        .map(|(n, file)| {
            // A text written in lines is of the type that shows its lines as she wrote them, her bytes as they are.
            let kind = lined
                .as_deref()
                .filter(|_| is_in_lines(&file.text))
                .unwrap_or(&leaf);
            let which = Text {
                id: &made.work.id,
                leaf: kind,
                order: n + 1,
            };
            text_unit(file, &which, &mut branches, &mut archive)
        })
        .collect();
    units.extend(archived_units(made, &mut archive));
    let archived = archive_index(&made.work.id, &units);
    units.push(archived);
    units.push(index_unit(made));
    units
}

/// The files of the work the author decided against by name: each goes to the archive of the work.
fn archived_units(made: &Resolved, archive: &mut BTreeSet<String>) -> Vec<Unit> {
    made.found
        .files
        .iter()
        .filter(|file| made.archived.contains(&file.rel))
        .chain(&made.handed)
        .map(|file| {
            let kept = kept_name(archive, &file.rel);
            Unit {
                label: format!("Archivado · {}", title_of_file(file)),
                moves: vec![file.rel.clone()],
                to: vec![format!("{}/archive/{kept}", made.work.id)],
                writes: Vec::new(),
            }
        })
        .collect()
}

impl Resolved {
    /// What the work is made of when it is not the work's own folder: the folder of texts it was in,
    /// or the one file. The version from before covers that, and nothing else of the space.
    pub(crate) fn source(&self) -> Option<String> {
        match self.work.how {
            WorkHow::Novel => None,
            WorkHow::Folder if in_place(&self.found) => None,
            WorkHow::Folder | WorkHow::File => Some(self.work.source.clone()),
        }
    }

    /// Every file the conversion would move, relative to the space.
    pub(crate) fn moves(&self) -> Vec<String> {
        self.found
            .files
            .iter()
            .filter(|file| !self.left_out.contains(&file.rel) || self.archived.contains(&file.rel))
            .map(|file| file.rel.clone())
            .chain(self.found.index.iter().map(|index| index.rel.clone()))
            .collect()
    }
}

/// Whether a path of the plan is a plain path inside the space that resolves below it: no `..`, nothing
/// absolute, and no link on the way.
pub(crate) fn inside(space: &Path, rel: &str) -> bool {
    let path = Path::new(rel);
    path.components()
        .all(|part| matches!(part, std::path::Component::Normal(_)))
        && Directory::open(space).is_ok_and(|directory| directory.parent_of(path, false).is_ok())
}
