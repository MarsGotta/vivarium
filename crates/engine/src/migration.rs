//! Bringing in the author's existing folder: its inventory, its plan, the AI's proposal by groups, the
//! conversion through the store and the way back. The folder stays where it is and its interior is
//! reorganized; the originals go to its `archive/`, byte for byte.

mod conflicts;
mod links;
mod map;
mod per_character;
mod plan;
mod record;
mod scan;
mod space_plan;
mod units;
mod view;

use crate::trouble_log::Heeded;
use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use vivarium_core::{Kit, front_field, is_iso_date, work_title};

use crate::ai::migration as ai;
use crate::error::EngineError;
use crate::store::{self, SavedFile, Store};

pub(crate) use map::PATH as MAP_PATH;
pub(crate) use plan::{required_groups, title_of};
pub(crate) use record::{AiGroup, AiItem, Applying, Correction, KnownBy, Record};
pub(crate) use scan::{Role, is_candidate, is_still_to_bring_in, nfc, scan, shape_of_folder};
#[cfg(test)]
pub(crate) use space_plan::readable as readable_name;
pub use space_plan::{
    Duplicate, KitBy, KitOption, NameSource, PlannedWork, SpaceName, SpacePlan, WorkHow,
};
pub(crate) use space_plan::{
    RECORD as SPACE_RECORD, Resolved, SpaceRecord, holds_works, inside, is_the_authors_own,
    resolve as resolve_space, units as short_units,
};
pub(crate) use units::{
    Built, Make, Unit, build, collect_markdown, conflicts, destination, relinks, run,
};
pub use view::{
    BibleKind, ConflictChoice, ConflictKind, ConflictTexts, DraftFrom, FileDecision, GroupDecision,
    GroupKind, HandFile, HandReason, Inventory, ItemField, ItemFieldKind, Migration,
    MigrationConflict, MigrationGroup, MigrationItem, MigrationOffer, MigrationProblem,
    MigrationReport, MigrationStage, PlaceLevel, PlanHow, PlanKind, PlanRow, UnreadableFile,
};

fn invalid(why: &str) -> EngineError {
    EngineError::Invalid(why.to_owned())
}

/// The folder of the space the author is bringing in: a direct child of the space, not a hidden one.
pub(crate) fn folder_dir(space: &Path, folder: &str) -> Result<PathBuf, EngineError> {
    if folder.is_empty() || folder.starts_with('.') || folder.contains(['/', '\\']) {
        return Err(EngineError::NotFound(folder.to_owned()));
    }
    let dir = fs::canonicalize(space.join(folder))
        .map_err(|_| EngineError::NotFound(folder.to_owned()))?;
    (dir.parent() == Some(space) && dir.is_dir())
        .then_some(dir)
        .ok_or_else(|| EngineError::NotFound(folder.to_owned()))
}

fn record_path(folder: &str) -> String {
    format!(".vivarium/migration/{folder}.json")
}

/// What Vivarium kept of the folder.
pub(crate) fn load(space: &Path, folder: &str) -> Result<Record, EngineError> {
    let space = store::Directory::open(space)?;
    let file = store::review::space_file(&space, &record_path(folder))?;
    let mut record = file.decode::<Record>()?.unwrap_or_default();
    if let Some(applying) = &mut record.applying {
        applying.sanitize(folder);
    }
    Ok(record)
}

/// The units of every conversion the space has a journal of, by the folder it is: what the map of where
/// things are is made from.
pub(crate) fn journals(space: &Path) -> Vec<(String, Vec<Unit>)> {
    let Ok(listed) = std::fs::read_dir(space.join(".vivarium/migration")) else {
        return Vec::new();
    };
    let mut folders: Vec<String> = listed
        .flatten()
        .filter_map(|entry| {
            let name = entry.file_name().to_string_lossy().into_owned();
            name.strip_suffix(".json").map(str::to_owned)
        })
        .collect();
    folders.sort();
    folders
        .into_iter()
        .filter_map(|folder| {
            let units = load(space, &folder).ok()?.applying?.units;
            Some((folder, units))
        })
        .collect()
}

/// Makes the map of where everything went, or takes it away when no conversion is left, through the store.
/// Gives whether the file is there afterwards.
pub(crate) fn refresh_map(store: &mut Store, space: &Path) -> bool {
    let path = space.join(map::PATH);
    let held = std::fs::read(&path).ok();
    match (map::render(&journals(space)), held) {
        (Some(text), Some(held)) if held == text.as_bytes() => true,
        (Some(text), Some(held)) => store
            .write(&path, text.as_bytes(), &store::hash(&held))
            .is_ok(),
        (Some(text), None) => {
            path.parent()
                .is_some_and(|dir| store::create_dir(dir).is_ok())
                && store.create(&path, text.as_bytes()).is_ok()
        }
        (None, Some(held)) => {
            store
                .remove(&path, &store::hash(&held))
                .noted("conversion", "file-not-removed");
            let _ = path.parent().map(store::remove_empty_dir);
            false
        }
        (None, None) => false,
    }
}

/// Keeps the record, through the store.
pub(crate) fn save(
    store: &mut Store,
    space: &Path,
    folder: &str,
    record: &Record,
) -> Result<(), EngineError> {
    let space = store::Directory::open(space)?;
    let mut file = store::review::space_file(&space, &record_path(folder))?;
    file.save(store, record)?;
    Ok(())
}

/// Forgets the record, once nothing is left to resume or undo.
pub(crate) fn forget(store: &mut Store, space: &Path, folder: &str) -> Result<(), EngineError> {
    let directory = store::Directory::open(space)?;
    let mut file = store::review::space_file(&directory, &record_path(folder))?;
    file.clear(store)?;
    store::remove_empty_dir(&space.join(".vivarium/migration"))?;
    Ok(())
}

/// What the author decided in the plan of the whole space.
pub(crate) fn load_space(space: &Path) -> Result<SpaceRecord, EngineError> {
    let directory = store::Directory::open(space)?;
    let file = store::review::space_file(&directory, SPACE_RECORD)?;
    Ok(file.decode::<SpaceRecord>()?.unwrap_or_default())
}

/// Keeps the decisions about the plan of the whole space, through the store.
pub(crate) fn save_space(
    store: &mut Store,
    space: &Path,
    record: &SpaceRecord,
) -> Result<(), EngineError> {
    let directory = store::Directory::open(space)?;
    let mut file = store::review::space_file(&directory, SPACE_RECORD)?;
    file.save(store, record)?;
    Ok(())
}

/// The title a folder in the author's own format will have as a work.
pub(crate) fn novel_title(space: &Path, folder: &str) -> String {
    offered_title(space, folder, &load(space, folder).unwrap_or_default())
}

/// The title the work will have, before anything is read of it but its index.
fn offered_title(space: &Path, folder: &str, record: &Record) -> String {
    if let Some(applying) = &record.applying
        && !applying.title.is_empty()
    {
        return applying.title.clone();
    }
    record
        .title
        .clone()
        .filter(|title| !title.trim().is_empty())
        .or_else(|| {
            fs::read_to_string(space.join(folder).join("index.md"))
                .ok()
                .and_then(|text| front_field(&text, "title"))
        })
        .unwrap_or_else(|| work_title(folder))
}

fn counts(record: &Record) -> (u32, u32) {
    let Some(applying) = &record.applying else {
        return (0, 0);
    };
    let counted = |units: &[Unit]| {
        u32::try_from(units.iter().filter(|unit| unit.counted()).count()).unwrap_or(u32::MAX)
    };
    (
        counted(&applying.units[..applying.next.min(applying.units.len())]),
        counted(&applying.units),
    )
}

fn stage_of(record: &Record, running: bool) -> MigrationStage {
    match &record.applying {
        Some(applying) if applying.finished => MigrationStage::Done,
        Some(_) if running => MigrationStage::Applying,
        Some(_) => MigrationStage::Interrupted,
        None if record.proposed => MigrationStage::Proposal,
        None => MigrationStage::Ready,
    }
}

/// The folders of the space that can be brought in, and the ones whose bringing in was cut off.
pub(crate) fn offers(space: &Path, running: &BTreeSet<String>) -> Vec<MigrationOffer> {
    let Ok(entries) = fs::read_dir(space) else {
        return Vec::new();
    };
    let mut folders: Vec<_> = entries
        .filter_map(Result::ok)
        .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_dir()))
        .filter_map(|entry| entry.file_name().into_string().ok())
        .filter(|name| !name.starts_with('.'))
        .collect();
    folders.sort();
    folders
        .into_iter()
        .filter_map(|folder| {
            let record = load(space, &folder).unwrap_or_default();
            let cut = record.applying.as_ref().is_some_and(|a| !a.finished);
            if !cut && !is_candidate(&space.join(&folder)) {
                return None;
            }
            let (done, total) = counts(&record);
            Some(MigrationOffer {
                title: offered_title(space, &folder, &record),
                stage: stage_of(&record, running.contains(&folder)),
                at: record.applying.as_ref().map(|a| a.started_at.clone()),
                done,
                total,
                folder,
            })
        })
        .collect()
}

/// Everything the interface draws of one folder.
pub(crate) fn view(
    space: &Path,
    folder: &str,
    kit: &Kit,
    running: &BTreeSet<String>,
) -> Result<Migration, EngineError> {
    let dir = folder_dir(space, folder)?;
    let record = load(space, folder)?;
    let scan = scan::scan(&dir, kit)?;
    let (done, total) = counts(&record);
    let applying = record.applying.as_ref();
    let name = space
        .file_name()
        .map_or_else(String::new, |name| name.to_string_lossy().into_owned());
    Ok(Migration {
        folder: folder.to_owned(),
        title: match applying {
            Some(applying) if !applying.title.is_empty() => applying.title.clone(),
            _ => plan::title_of(&scan, &record, folder),
        },
        titled: record.title.is_some(),
        location: format!("{name}/{folder}/"),
        stage: stage_of(&record, running.contains(folder)),
        inventory: plan::inventory(&scan),
        plan: plan::plan(&scan, &record, kit),
        groups: if record.proposed && applying.is_none() {
            plan::groups(&scan, &record, kit)
        } else {
            Vec::new()
        },
        unreadable: unreadable_files(&scan, &record),
        conflicts: if applying.is_none() {
            conflicts_to_decide(space, folder, &scan, &record, kit)
        } else {
            Vec::new()
        },
        done,
        total,
        current: applying.and_then(|a| a.current.clone()),
        version_saved: applying.is_some_and(|a| a.version.is_some()),
        at: applying.map(|a| a.started_at.clone()),
        problem: applying.and_then(|a| a.problem),
        report: applying.and_then(|a| a.report.clone()),
    })
}

/// The files that cannot be read, each with what the author decided about it.
fn unreadable_files(scan: &scan::Scan, record: &Record) -> Vec<UnreadableFile> {
    scan.of(Role::Unreadable)
        .map(|found| UnreadableFile {
            path: found.rel.clone(),
            transcript: vivarium_core::CanonFormat::of(&found.rel).is_some(),
            decision: record.unreadable_decision(&found.rel),
        })
        .collect()
}

/// The record as the conversion would read it if every group still to decide were accepted: the
/// files that are in the way show before the author has gone through the groups.
fn as_if_accepted(record: &Record, groups: &[GroupKind]) -> Record {
    let mut assumed = record.clone();
    for kind in groups {
        if record.decision(*kind) == GroupDecision::Pending {
            assumed.decide(*kind, GroupDecision::Accepted);
        }
    }
    assumed
}

/// The files already in the tree that the conversion would make otherwise, with what was decided.
fn conflicts_to_decide(
    space: &Path,
    folder: &str,
    scan: &scan::Scan,
    record: &Record,
    kit: &Kit,
) -> Vec<MigrationConflict> {
    let groups = required_groups(scan, kit);
    build(space, folder, scan, &as_if_accepted(record, &groups), kit)
        .conflicts
        .into_iter()
        .map(|found| found.conflict)
        .collect()
}

/// What the author decided about a file that cannot be read.
pub(crate) fn decide_file(
    store: &mut Store,
    space: &Path,
    folder: &str,
    kit: &Kit,
    path: &str,
    decision: Option<FileDecision>,
) -> Result<(), EngineError> {
    let dir = folder_dir(space, folder)?;
    let mut record = load(space, folder)?;
    if record.applying.is_some()
        || scan::scan(&dir, kit)?
            .of(Role::Unreadable)
            .all(|f| f.rel != path)
    {
        return Err(invalid("there is no such file to decide"));
    }
    if decision == Some(FileDecision::Canon) && vivarium_core::CanonFormat::of(path).is_none() {
        return Err(invalid("only an HTML page or a text can be made canon"));
    }
    record.decide_unreadable(path, decision);
    save(store, space, folder, &record)
}

/// What the author decided about a file that is already in the tree.
pub(crate) fn decide_conflict(
    store: &mut Store,
    space: &Path,
    folder: &str,
    kit: &Kit,
    path: &str,
    choice: Option<ConflictChoice>,
) -> Result<(), EngineError> {
    let mut record = load(space, folder)?;
    let dir = folder_dir(space, folder)?;
    let scan = scan::scan(&dir, kit)?;
    if record.applying.is_some()
        || conflicts_to_decide(space, folder, &scan, &record, kit)
            .iter()
            .all(|conflict| conflict.path != path)
    {
        return Err(invalid("there is no such file in the way"));
    }
    record.choose_conflict(path, choice);
    save(store, space, folder, &record)
}

/// The file in the tree and what the conversion would make in its place, to show side by side.
pub(crate) fn conflict_texts(
    space: &Path,
    folder: &str,
    kit: &Kit,
    path: &str,
) -> Result<ConflictTexts, EngineError> {
    let dir = folder_dir(space, folder)?;
    let scan = scan::scan(&dir, kit)?;
    let record = as_if_accepted(&load(space, folder)?, &required_groups(&scan, kit));
    let built = build(space, folder, &scan, &record, kit);
    conflicts::texts(space, folder, &built.units, &built.conflicts, path)
        .ok_or_else(|| EngineError::NotFound(path.to_owned()))
}

/// What the author decided about a group.
pub(crate) fn decide(
    store: &mut Store,
    space: &Path,
    folder: &str,
    kind: GroupKind,
    decision: GroupDecision,
) -> Result<(), EngineError> {
    folder_dir(space, folder)?;
    let mut record = load(space, folder)?;
    if !record.proposed || record.applying.is_some() {
        return Err(invalid("there is no proposal to decide"));
    }
    record.decide(kind, decision);
    save(store, space, folder, &record)
}

/// A name, and the label of a relationship, the author corrected in the proposal.
pub(crate) fn correct(
    store: &mut Store,
    space: &Path,
    folder: &str,
    kit: &Kit,
    id: &str,
    name: &str,
    label: Option<String>,
) -> Result<(), EngineError> {
    let dir = folder_dir(space, folder)?;
    let mut record = load(space, folder)?;
    let name = name.trim();
    if name.is_empty() || !record.proposed || record.applying.is_some() {
        return Err(invalid("there is nothing to correct"));
    }
    let scan = scan::scan(&dir, kit)?;
    if !plan::groups(&scan, &record, kit)
        .iter()
        .flat_map(|group| &group.items)
        .any(|item| item.id == id)
    {
        return Err(EngineError::NotFound(id.to_owned()));
    }
    record.corrections.retain(|item| item.id != id);
    record.corrections.push(Correction {
        id: id.to_owned(),
        name: name.to_owned(),
        label: label
            .map(|label| label.trim().to_owned())
            .filter(|label| !label.is_empty()),
    });
    save(store, space, folder, &record)
}

/// Clears an earlier proposal before the AI makes another.
pub(crate) fn start_proposal(
    store: &mut Store,
    space: &Path,
    folder: &str,
    kit: &Kit,
) -> Result<Vec<(String, &'static str)>, EngineError> {
    let dir = folder_dir(space, folder)?;
    let mut record = load(space, folder)?;
    if record.applying.is_some() {
        return Err(invalid("the conversion already started"));
    }
    record.ai.clear();
    record.proposed = false;
    record.decisions.clear();
    record.corrections.clear();
    save(store, space, folder, &record)?;
    Ok(scan::scan(&dir, kit)?
        .files
        .iter()
        .map(|found| (found.rel.clone(), role_name(found.role)))
        .collect())
}

/// What the AI is told each kind of file is.
const ROLE_NAMES: [(Role, &str); 11] = [
    (Role::Character, "character"),
    (Role::Relationships, "relationships"),
    (Role::Secrets, "secrets"),
    (Role::Part, "part"),
    (Role::Tone, "tone"),
    (Role::Guide, "guide"),
    (Role::Graph, "graph"),
    (Role::Skill, "skill"),
    (Role::InTree, "in-tree"),
    (Role::Unrecognized, "unrecognized"),
    (Role::Unreadable, "unreadable"),
];

fn role_name(role: Role) -> &'static str {
    ROLE_NAMES
        .iter()
        .find(|(known, _)| *known == role)
        .map_or("unrecognized", |(_, name)| name)
}

/// Whether a character of the bible's profiles, or of the notes of its graph, has this name.
fn is_character(scan: &scan::Scan, record: &Record, kit: &Kit, name: &str) -> bool {
    let name = name.to_lowercase();
    plan::profiles(scan, record, kit)
        .iter()
        .any(|item| plan::character_name(item, record).to_lowercase() == name)
        || plan::graph_notes(scan, record, kit)
            .iter()
            .filter(|note| note.kind == BibleKind::Character)
            .any(|note| {
                note.title.to_lowercase() == name
                    || note
                        .aliases
                        .iter()
                        .any(|alias| alias.to_lowercase() == name)
            })
}

/// Whether a path is a part of the manuscript: a file of it, or a place in a file that holds many.
fn is_part(scan: &scan::Scan, path: &str) -> bool {
    let file = path.split('#').next().unwrap_or(path);
    scan.find(file)
        .is_some_and(|found| found.role == Role::Part)
}

/// Whether an item is made of what the bible says and of what the folder holds.
fn check_item(
    scan: &scan::Scan,
    record: &Record,
    kit: &Kit,
    kind: GroupKind,
    text: &str,
    item: &ai::Item,
) -> Result<(), EngineError> {
    if item.name.trim().is_empty() || item.quote.trim().is_empty() {
        return Err(invalid("every item needs a name and the bible's words"));
    }
    if !text.contains(&item.quote) {
        return Err(invalid("the quote is not in that file of the bible"));
    }
    if let Some(path) = &item.draft_from
        && !is_part(scan, path)
    {
        return Err(invalid("draft_from is not a part of the manuscript"));
    }
    if kind == GroupKind::Relationships {
        check_relationship(scan, record, kit, item)
    } else {
        check_secret(scan, record, kit, item)
    }
}

fn check_relationship(
    scan: &scan::Scan,
    record: &Record,
    kit: &Kit,
    item: &ai::Item,
) -> Result<(), EngineError> {
    let between = item.between.as_deref().unwrap_or_default();
    if between.len() == 2
        && between
            .iter()
            .all(|name| is_character(scan, record, kit, name))
    {
        Ok(())
    } else {
        Err(invalid(
            "a relationship is between two characters of the bible's profiles",
        ))
    }
}

fn check_secret(
    scan: &scan::Scan,
    record: &Record,
    kit: &Kit,
    item: &ai::Item,
) -> Result<(), EngineError> {
    let since_ok = |since: &Option<String>| {
        since
            .as_deref()
            .is_none_or(|since| since == "always" || is_part(scan, since))
    };
    let valid = item
        .known_by
        .iter()
        .flatten()
        .all(|who| is_character(scan, record, kit, &who.who) && since_ok(&who.since));
    if valid {
        Ok(())
    } else {
        Err(invalid(
            "a secret is known by characters of the bible's profiles, since a part",
        ))
    }
}

fn kept_item(kind: GroupKind, source: &str, n: usize, item: &ai::Item) -> AiItem {
    AiItem {
        id: format!("{kind:?}:{source}:{n}").to_lowercase(),
        name: item.name.trim().to_owned(),
        between: item.between.clone().unwrap_or_default(),
        label: item.label.clone().filter(|label| !label.trim().is_empty()),
        known_by: item
            .known_by
            .iter()
            .flatten()
            .map(|who| KnownBy {
                who: who.who.clone(),
                since: who.since.clone(),
            })
            .collect(),
        quote: item.quote.clone(),
        draft_from: item.draft_from.clone(),
    }
}

/// Keeps what the AI proposed for one file of the bible, when it is made of what the bible says.
pub(crate) fn propose(
    store: &mut Store,
    space: &Path,
    folder: &str,
    kit: &Kit,
    proposal: ai::Proposal,
) -> Result<String, EngineError> {
    let dir = folder_dir(space, folder)?;
    let scan = scan::scan(&dir, kit)?;
    let record = load(space, folder)?;
    let (kind, role) = match proposal.group {
        ai::Group::Relationships => (GroupKind::Relationships, Role::Relationships),
        ai::Group::Secrets => (GroupKind::Secrets, Role::Secrets),
    };
    let source = scan
        .find(&proposal.source)
        .filter(|found| found.role == role)
        .ok_or_else(|| invalid("that file is not a file of this group in the bible"))?;
    if proposal.items.is_empty() {
        return Err(invalid("a group needs at least one item"));
    }
    let text = source.text.as_deref().unwrap_or_default();
    let mut items = Vec::new();
    for (n, item) in proposal.items.iter().enumerate() {
        check_item(&scan, &record, kit, kind, text, item)?;
        items.push(kept_item(kind, &source.rel, n, item));
    }
    keep_group(store, space, folder, kind, source.rel.clone(), items)
}

/// Keeps the items of one file of the bible, in place of what the AI proposed for it before.
fn keep_group(
    store: &mut Store,
    space: &Path,
    folder: &str,
    kind: GroupKind,
    source: String,
    items: Vec<AiItem>,
) -> Result<String, EngineError> {
    let mut record = load(space, folder)?;
    record
        .ai
        .retain(|group| !(group.kind == kind && group.source == source));
    let said = format!("{} items of {source}", items.len());
    record.ai.push(AiGroup {
        kind,
        source,
        items,
    });
    save(store, space, folder, &record)?;
    Ok(said)
}

/// The proposal arrived whole.
pub(crate) fn finish_proposal(
    store: &mut Store,
    space: &Path,
    folder: &str,
) -> Result<(), EngineError> {
    let mut record = load(space, folder)?;
    record.proposed = true;
    save(store, space, folder, &record)
}

/// The folder of the space a version covers: the folder being brought in. The author's skills are written
/// to the space's `skills/` as new files only, and never enter a version.
pub(crate) fn scope_of(folder: &str, source: Option<&str>) -> Vec<String> {
    let mut scope = vec![format!("{folder}/")];
    // A work made of a folder somewhere else in the space covers that folder too.
    scope.extend(source.map(|source| {
        if source.ends_with(".md") {
            source.to_owned()
        } else {
            format!("{}/", source.trim_end_matches('/'))
        }
    }));
    scope
}

/// The scope of the version of the converted work: the folder and what the conversion made beside it, which
/// are new files in the space's `skills/`, `voice/` and `practice/`.
pub(crate) fn after_scope(folder: &str, source: Option<&str>, created: &[String]) -> Vec<String> {
    let mut scope = scope_of(folder, source);
    scope.extend(
        created
            .iter()
            .filter(|path| {
                ["skills/", "voice/", "practice/"]
                    .iter()
                    .any(|dir| path.starts_with(dir))
            })
            .cloned(),
    );
    scope
}

/// Every file inside the scope that git would track: the space's own ignore rules are honoured, links are
/// never followed and no dot-folder or dot-file is entered.
pub(crate) fn files_of(space: &Path, scope: &[String]) -> Vec<SavedFile> {
    let scope: Vec<&str> = scope.iter().map(String::as_str).collect();
    let Some(listed) = store::tracked_files(space, &scope) else {
        return Vec::new();
    };
    listed
        .into_iter()
        .filter(|rel| {
            Path::new(rel).components().all(|part| {
                matches!(part, std::path::Component::Normal(name)
                    if !name.as_encoded_bytes().starts_with(b"."))
            })
        })
        .filter_map(|rel| {
            let path = space.join(&rel);
            let meta = fs::symlink_metadata(&path).ok()?;
            let bytes = if meta.is_file() {
                fs::read(&path).ok()?
            } else {
                return None;
            };
            Some(SavedFile::new(&path, bytes))
        })
        .collect()
}

/// The path of a saved file relative to the space.
pub(crate) fn relative_to(space: &Path, file: &SavedFile) -> Option<String> {
    file.path
        .strip_prefix(space)
        .ok()
        .and_then(|rel| rel.to_str())
        .map(str::to_owned)
}

/// Whether the author said what happens to every file that cannot be read.
pub(crate) fn files_decided(scan: &scan::Scan, record: &Record) -> bool {
    scan.of(Role::Unreadable)
        .all(|found| record.unreadable_decision(&found.rel).is_some())
}

/// Whether the folder is ready for its conversion: proposed and decided in every group it asks about.
pub(crate) fn decided(record: &Record, groups: &[GroupKind]) -> bool {
    record.proposed
        && groups
            .iter()
            .all(|kind| record.decision(*kind) != GroupDecision::Pending)
}

/// What the author chose a file of the bible, a section of one or a type of graph notes to be.
pub(crate) fn set_kind(
    store: &mut Store,
    space: &Path,
    folder: &str,
    kit: &Kit,
    id: &str,
    kind: BibleKind,
) -> Result<(), EngineError> {
    let dir = folder_dir(space, folder)?;
    let mut record = load(space, folder)?;
    let scan = scan::scan(&dir, kit)?;
    if record.applying.is_some()
        || !plan::groups(&scan, &record, kit)
            .iter()
            .flat_map(|group| &group.items)
            .any(|item| item.id == id && item.kinds.contains(&kind))
    {
        return Err(invalid("there is nothing to choose that for"));
    }
    record.set_kind(id, kind);
    save(store, space, folder, &record)
}

/// The day the author said a branch was published, or that it is a draft. `None` takes the word back.
pub(crate) fn set_published(
    store: &mut Store,
    space: &Path,
    folder: &str,
    kit: &Kit,
    id: &str,
    day: Option<Option<String>>,
) -> Result<(), EngineError> {
    let dir = folder_dir(space, folder)?;
    let mut record = load(space, folder)?;
    let scan = scan::scan(&dir, kit)?;
    let day = day.map(|day| {
        day.map(|day| day.trim().to_owned())
            .filter(|day| !day.is_empty())
    });
    if record.applying.is_some()
        || day
            .as_ref()
            .and_then(Option::as_ref)
            .is_some_and(|day| !is_iso_date(day))
        || !plan::branches(&scan, &record, kit)
            .iter()
            .any(|branch| format!("branches:{}", branch.legacy) == id)
    {
        return Err(invalid("there is no such branch to date"));
    }
    let key = id.strip_prefix("branches:").unwrap_or(id);
    record.say_published(key, day);
    save(store, space, folder, &record)
}

/// The name the author gave the work. An empty name takes the choice back.
pub(crate) fn set_title(
    store: &mut Store,
    space: &Path,
    folder: &str,
    title: &str,
) -> Result<(), EngineError> {
    folder_dir(space, folder)?;
    let mut record = load(space, folder)?;
    if record.applying.is_some() {
        return Err(invalid("the conversion already started"));
    }
    let title = title.trim();
    if title.chars().any(char::is_control) || title.len() > 200 {
        return Err(invalid("that is not a title"));
    }
    record.title = (!title.is_empty()).then(|| title.to_owned());
    save(store, space, folder, &record)
}
