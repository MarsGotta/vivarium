//! Bringing in the whole author space, not only the novel: every folder or file of it that is a work
//! of its own, with the kit it will have and the name it will be called, and the name of the space. The
//! plan is read without writing anything; the author confirms it, and only then is anything written.
//!
//! A work is found by what the author said (`vivarium.obra` and `tipo_de_obra` in the front matter of its
//! `index.md` or its file), else by the words of the kits (`bringInWords`), and is asked for when neither
//! decides. A path never comes from a label or from a title: it is a name the folder already has, made
//! safe, and every read goes through an opened [`Directory`](crate::store::Directory).

mod discovery;
mod naming;
mod texts;
mod twins;

pub(crate) use discovery::holds_works;
#[cfg(test)]
pub(crate) use naming::readable;
pub(crate) use texts::units;

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use discovery::{Found, SourceFile, discover, guides, in_place, names, untouched};
use naming::{free_id, kit_of, name_of, title_of};
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use twins::{
    asks_the_author, decided_by_name, duplicates_of, hand_over_the_archived, kit_of_twins,
    left_out_of, take_the_place,
};

use super::view::MigrationStage;
use crate::kit::{self, KitData};
use crate::store::Directory;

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
    data: &'static KitData,
}

/// What every work of the plan is resolved against.
struct Context<'a> {
    default: &'static KitData,
    left_out: BTreeSet<String>,
    /// The files the author decided against by name, and the ones she kept in their place.
    archived: BTreeSet<String>,
    kept: BTreeSet<String>,
    /// For a file kept in the place of its twin, the twin's path: the order it takes in the work.
    sort_as: BTreeMap<String, String>,
    /// The kit a kept file takes from the work its twin was in.
    twin_kits: BTreeMap<String, (&'static KitData, KitBy)>,
    offered_novel: &'a dyn Fn(&str) -> String,
}

/// The kit of a work, or the one of the work a file she kept took the place of when nothing else says.
fn kit_with_twin(
    work: &Found,
    record: &SpaceRecord,
    context: &Context<'_>,
) -> (&'static KitData, KitBy) {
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
    let (Ok(directory), Some(default)) = (Directory::open(space), kit::registry().first()) else {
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
        kits: kit::registry()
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
