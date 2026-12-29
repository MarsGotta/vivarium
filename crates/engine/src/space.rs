//! The author space: a folder with `vivarium.yml` at its root, the works inside it and its settings.

use crate::trouble_log::Heeded;
use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use ts_rs::TS;
use vivarium_core::{Kit, Status, TreeArchived, field, split};

use crate::kit::form_name;
use crate::store::{self, Directory, Store};
use crate::tree::{self, Node};

use crate::error::EngineError;
use crate::payload::{Followed, WorkSummary};

/// The appearance the space is shown in.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum Appearance {
    /// Always light.
    Light,
    /// Always dark.
    Dark,
    /// Whatever macOS uses, followed as it changes. The default.
    #[default]
    System,
}

/// Whether the space keeps versions: the answer the library's card waits for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum VersionsState {
    /// A repository is there: every save is recorded.
    Kept,
    /// There is none, and the author was not asked yet or has not answered.
    Ask,
    /// There is none, and the author said not now: nothing asks again.
    Declined,
}

/// A planned delivery of one branch of a work: the day, kept as it was written.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct PlannedDelivery {
    /// The branch it belongs to.
    pub branch_id: String,
    /// The branch's label with its chapter, such as «Capítulo 5 · Parte (II)».
    pub label: String,
    /// The day, as `YYYY-MM-DD`.
    pub date: String,
    /// The state the part is in: still a draft, approved or scheduled.
    pub status: crate::payload::BranchStatus,
    /// The gender of the part's noun, which its state agrees with.
    pub gender: crate::payload::Gender,
}

/// What the app was pointed at.
#[derive(Debug, Clone)]
pub(crate) enum Launch {
    None,
    NotASpace {
        /// The folder's name.
        name: String,
        /// The folder.
        path: PathBuf,
    },
    Space(PathBuf),
}

impl Launch {
    /// The folder of the space, when the app was launched on one.
    pub(crate) fn space(&self) -> Result<&Path, EngineError> {
        match self {
            Launch::Space(root) => Ok(root),
            _ => Err(EngineError::NotASpace),
        }
    }
}

pub(crate) fn folder_name(path: &Path) -> String {
    path.file_name().map_or_else(
        || path.display().to_string(),
        |name| name.to_string_lossy().into_owned(),
    )
}

/// The name the author gave the space in `vivarium.yml` (`name: Ria Lenta`), when she gave one.
pub(crate) fn display_name(root: &Path) -> Option<String> {
    let source = fs::read_to_string(root.join("vivarium.yml")).ok()?;
    name_in(&source)
}

/// The value of `name:` at the top level of the text of a `vivarium.yml`.
pub(crate) fn name_in(source: &str) -> Option<String> {
    source.lines().find_map(|line| {
        let value = line.strip_prefix("name:")?.trim();
        let value = match value.chars().next() {
            Some(quote @ ('"' | '\'')) => value[1..].strip_suffix(quote)?.replace("\\\"", "\""),
            _ => value.to_owned(),
        };
        (!value.trim().is_empty()).then(|| value.trim().to_owned())
    })
}

/// The text of a `vivarium.yml` with the name the author gave the space: the line is replaced when there
/// is one and added when there is not, and every other line stays as it was.
pub(crate) fn with_name(source: &str, name: &str) -> String {
    let line = format!("name: {}", vivarium_core::quote(name));
    let mut out = String::new();
    let mut done = false;
    for held in source.split_inclusive('\n') {
        if held.starts_with("name:") && !done {
            out.push_str(&line);
            out.push_str(if held.ends_with('\n') { "\n" } else { "" });
            done = true;
        } else {
            out.push_str(held);
        }
    }
    if !done {
        if !out.is_empty() && !out.ends_with('\n') {
            out.push('\n');
        }
        out.push_str(&line);
        out.push('\n');
    }
    out
}

/// Opens a folder as an author space only when `vivarium.yml` is at its root. Nothing is written.
pub(crate) fn launch(folder: &Path) -> Launch {
    match fs::canonicalize(folder) {
        Ok(root) if root.join("vivarium.yml").is_file() => Launch::Space(root),
        _ => Launch::NotASpace {
            name: folder_name(folder),
            path: folder.to_path_buf(),
        },
    }
}

/// Every OKF work in the space: a folder whose `index.md` front matter has `okf_version`.
pub(crate) fn works(root: &Path, kit: &Kit) -> Vec<WorkSummary> {
    let Ok(entries) = fs::read_dir(root) else {
        return Vec::new();
    };
    let mut folders: Vec<_> = entries
        .filter_map(Result::ok)
        .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_dir()))
        .collect();
    folders.sort_by_key(fs::DirEntry::file_name);
    folders
        .iter()
        .filter_map(|entry| summary(&entry.path(), kit))
        .collect()
}

/// The title of the tree whose `index.md` this is, empty when it has none; none when it is no tree's.
pub(crate) fn tree_title(source: &str) -> Option<String> {
    let front = split(source).front;
    field(front, "okf_version")?;
    Some(field(front, "title").unwrap_or_default())
}

/// The work in `folder`, read with the kit its `index.md` names, or else with `default`.
pub(crate) fn summary(folder: &Path, default: &Kit) -> Option<WorkSummary> {
    let id = folder_name(folder);
    if id.starts_with('.') {
        return None;
    }
    let source = fs::read_to_string(folder.join("index.md")).ok()?;
    let front = split(&source).front;
    field(front, "okf_version")?;
    if id == crate::voice::FOLDER && crate::voice::is_voice_index(&source) {
        return None;
    }
    let named = crate::kit::of_work(folder).map(|data| &data.kit);
    let kit = named.unwrap_or(default);
    let kit_name = named.map(|kit| kit.name.clone());
    let form = field(front, "x-vivarium-form");
    let work_kit = crate::kit::for_work(kit, folder);
    let nodes = tree::scan(folder, &work_kit);
    let next_planned = next_planned(&nodes, &work_kit);
    let (following, followed) = resumed(folder, &nodes, &work_kit).unzip();
    let outline = outline(&nodes);
    let state = vivarium_core::TreeState::read(front);
    let archived = vivarium_core::tree_archived(front);
    Some(WorkSummary {
        title: field(front, "title").unwrap_or_else(|| id.clone()),
        id,
        kit_name,
        form_name: form.as_deref().and_then(|form| form_name(&kit.id, form)),
        where_we_are: Directory::open(folder)
            .ok()
            .and_then(|folder| crate::roots::where_we_are_prose(&folder))
            .and_then(|body| where_we_are_line(&body, &work_kit.bring_in.retired.months)),
        missing: false,
        next_planned,
        deliveries: deliveries(&nodes, &work_kit),
        begun: state.is_none() && holds_text(folder, &nodes),
        state: state.map(Into::into),
        archived: archived != TreeArchived::No,
        archived_on: match archived {
            TreeArchived::Yes(day) => day,
            TreeArchived::No => None,
        },
        branches: outermost(&work_kit),
        outline,
        following,
        followed,
        opened_at: last_opened(folder),
    })
}

/// When the author was last in the work: the time its index cache was last written, which opening the work or writing
/// in it does and nothing else. The cache is the space's own and outside the versions; none when it was never made.
fn last_opened(folder: &Path) -> Option<u32> {
    last_here(folder)
        .and_then(|time| time.duration_since(std::time::UNIX_EPOCH).ok())
        .and_then(|elapsed| u32::try_from(elapsed.as_secs()).ok())
}

/// The same moment as the file system tells it.
pub(crate) fn last_here(folder: &Path) -> Option<std::time::SystemTime> {
    ["index.sqlite", "index.sqlite-wal"]
        .iter()
        .filter_map(|name| {
            fs::metadata(folder.join(".vivarium").join(name))
                .ok()?
                .modified()
                .ok()
        })
        .max()
}

/// What the template of "Dónde estamos" says about the file itself, which is not something the author wrote.
const GUIDE_LINE: &str = "Esto se lee lo primero";

/// What the library's card quotes of «Dónde estamos»: the newest dated entry when the author keeps them
/// (a paragraph that opens in bold with a day, such as «**13 de diciembre, por la noche.**»), else the
/// first line of her own words. `months` are the names of the months in the work's language, from its kit.
fn where_we_are_line(body: &str, months: &[String]) -> Option<String> {
    newest_dated(body, months).or_else(|| first_written_line(body))
}

/// The paragraph that opens in bold with the latest day, the first one in the text when several share it.
/// Such a day is written without its year, so when both December and January are told, the first half of
/// the year counts as the next one.
fn newest_dated(body: &str, months: &[String]) -> Option<String> {
    let dated: Vec<(u32, u32, &str)> = body
        .lines()
        .map(str::trim)
        .filter_map(|line| lead_day(line, months).map(|(month, day)| (month, day, line)))
        .collect();
    let wraps = dated.iter().any(|entry| entry.0 == 12) && dated.iter().any(|entry| entry.0 == 1);
    let order = |&(month, day, _): &(u32, u32, &str)| {
        (
            if wraps && month <= 6 {
                month + 12
            } else {
                month
            },
            day,
        )
    };
    dated
        .iter()
        .rev()
        .max_by_key(|entry| order(entry))
        .map(|&(_, _, line)| line.to_owned())
}

/// The month and day the bold lead of a line names, «**A 9 de diciembre.**» as (12, 9).
pub(crate) fn lead_day(line: &str, months: &[String]) -> Option<(u32, u32)> {
    let lead = line.strip_prefix("**")?.split("**").next()?.to_lowercase();
    let words: Vec<&str> = lead
        .split(|c: char| !c.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .collect();
    words.windows(3).find_map(|window| {
        let [day, de, month] = window else {
            return None;
        };
        let day = day
            .parse::<u32>()
            .ok()
            .filter(|day| (1..=31).contains(day))?;
        let month = months
            .iter()
            .position(|name| name.to_lowercase() == *month)?;
        (*de == "de").then(|| (u32::try_from(month).unwrap_or(0) + 1, day))
    })
}

/// The first line of the author's own words: not a blank, a heading, a line of a comment or the template's
/// own explanation of what the file is for.
fn first_written_line(body: &str) -> Option<String> {
    let mut in_comment = false;
    for line in body.lines() {
        let line = line.trim();
        if in_comment {
            in_comment = !line.contains("-->");
            continue;
        }
        if let Some(rest) = line.strip_prefix("<!--") {
            in_comment = !rest.contains("-->");
            continue;
        }
        if line.is_empty() || line.starts_with('#') || line.starts_with(GUIDE_LINE) {
            continue;
        }
        return Some(line.to_owned());
    }
    None
}

/// Whether one of the branches holds text of the author's.
fn holds_text(folder: &Path, nodes: &[Node]) -> bool {
    nodes.iter().filter(|node| node.dir.is_none()).any(|node| {
        fs::read_to_string(folder.join(&node.id))
            .is_ok_and(|source| !split(&source).body.trim().is_empty())
    })
}

/// What the outermost branches of a tree of this kit and form are called, in the plural.
fn outermost(kit: &Kit) -> Option<String> {
    let id = kit.top_types.first()?;
    kit.node_type(id).map(|kind| kind.plural.clone())
}

/// How many texts the tree holds, with the noun of the branches that hold them: «2 partes».
pub(crate) fn texts_line(nodes: &[Node]) -> Option<String> {
    let leaves: Vec<_> = nodes.iter().filter(|node| node.dir.is_none()).collect();
    let first = leaves.first()?;
    let noun = if leaves.len() == 1 {
        &first.level.noun
    } else {
        &first.level.plural
    };
    Some(format!("{} {noun}", leaves.len()))
}

/// The count of branches in the outermost level, with that level's noun.
fn outline(nodes: &[Node]) -> Option<String> {
    let top: Vec<_> = nodes.iter().filter(|node| node.parent.is_none()).collect();
    let first = top.first()?;
    let noun = if top.len() == 1 {
        &first.level.noun
    } else {
        &first.level.plural
    };
    Some(format!("{} {noun}", top.len()))
}

/// The labels of the branch whose file changed last and of those around it.
#[cfg(test)]
fn following(work: &Path, nodes: &[Node], kit: &Kit) -> Option<String> {
    resumed(work, nodes, kit).map(|(trail, _)| trail)
}

/// Where the author last wrote: the labels of that branch and of those around it, and the branch as the
/// library names it and goes back to it.
fn resumed(work: &Path, nodes: &[Node], kit: &Kit) -> Option<(String, Followed)> {
    let (at, seconds) = tree::last_changed(work, nodes, kit)?;
    let node = &nodes[at];
    let followed = Followed {
        short: tree::short_label(nodes, at),
        title: node.title.clone(),
        numbered: node
            .number
            .map(|number| lower_first(&node.level.label_for(number))),
        gender: crate::payload::TypeInfo::from(&node.level).gender,
        at: seconds,
    };
    Some((tree::trail(nodes, at).join(" › "), followed))
}

/// A label as it reads inside a sentence: «Parte (III)» becomes «parte (III)».
fn lower_first(label: &str) -> String {
    let mut chars = label.chars();
    chars.next().map_or_else(String::new, |first| {
        first.to_lowercase().chain(chars).collect()
    })
}

/// The day of the work's next planned delivery: the earliest one among the branches that are not
/// published. A day that has passed is kept as it is.
fn next_planned(nodes: &[Node], kit: &Kit) -> Option<String> {
    nodes
        .iter()
        .filter(|node| {
            node.saved_status != Some(Status::Stable) && kit.is_publishable(&node.level.id)
        })
        .filter_map(|node| node.planned.as_deref())
        .min()
        .map(str::to_owned)
}

/// Every planned delivery of a branch that is not published, earliest first. A day that has passed
/// stays in the list exactly as the others: nothing here knows what day it is.
fn deliveries(nodes: &[Node], kit: &Kit) -> Vec<PlannedDelivery> {
    let mut found: Vec<PlannedDelivery> = nodes
        .iter()
        .enumerate()
        .filter(|(_, node)| {
            node.saved_status != Some(Status::Stable) && kit.is_publishable(&node.level.id)
        })
        .filter_map(|(at, node)| {
            let date = node.planned.clone()?;
            let labels = tree::trail(nodes, at);
            let from = labels.len().saturating_sub(2);
            Some(PlannedDelivery {
                branch_id: node.id.clone(),
                label: labels[from..].join(" · "),
                date,
                gender: crate::payload::TypeInfo::from(&node.level).gender,
                status: node.saved_status.map_or(
                    crate::payload::BranchStatus::Draft,
                    crate::engine::branch_status,
                ),
            })
        })
        .collect();
    found.sort_by(|a, b| {
        a.date
            .cmp(&b.date)
            .then_with(|| a.branch_id.cmp(&b.branch_id))
    });
    found
}

/// The folder of a work, which must be a direct child of the space.
pub(crate) fn work_dir(root: &Path, work_id: &str) -> Option<PathBuf> {
    if work_id.is_empty() || work_id.starts_with('.') || work_id.contains(['/', '\\']) {
        return None;
    }
    let dir = fs::canonicalize(root.join(work_id)).ok()?;
    let own_voice = work_id == crate::voice::FOLDER
        && fs::read_to_string(dir.join("index.md"))
            .is_ok_and(|source| crate::voice::is_voice_index(&source));
    (dir.parent() == Some(root) && dir.join("index.md").is_file() && !own_voice).then_some(dir)
}

/// Reads the space's appearance, or changes it through the store.
pub(crate) fn appearance(
    root: &Path,
    store: &mut Store,
    next: Option<Appearance>,
) -> Result<Appearance, EngineError> {
    let (_lock, mut file) = store::review::space_settings(root)?;
    let mut data = file.decode::<Map<String, Value>>()?.unwrap_or_default();
    if let Some(next) = next {
        let value = serde_json::to_value(next).map_err(std::io::Error::other)?;
        if data.get("appearance") != Some(&value) {
            data.insert("appearance".into(), value);
            file.save(store, &data)?;
        }
        return Ok(next);
    }
    Ok(data
        .remove("appearance")
        .and_then(|value| {
            serde_json::from_value::<Appearance>(value).noted("settings", "appearance-unreadable")
        })
        .unwrap_or_default())
}

/// Where the author space keeps its id, in a folder of its own that git passes over: it is no text of hers, so it is in no version and
/// her repository does not show it as something left to record.
const ID: &str = ".vivarium/space/id";
const ID_IGNORED: &str = ".vivarium/space/.gitignore";

/// Whether a text can be the id of an author space.
pub(crate) fn is_id(text: &str) -> bool {
    (8..=64).contains(&text.len()) && text.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
}

/// The lasting id of the author space, when it has one: it goes with the folder wherever it is copied or moved.
pub(crate) fn id(root: &Path) -> Option<String> {
    let kept = store::Directory::open(root)
        .ok()?
        .read(Path::new(ID))
        .ok()?;
    String::from_utf8(kept).ok().filter(|id| is_id(id))
}

/// Gives the space its id, once: the one it has stays, and otherwise it takes `wanted` or a new one.
pub(crate) fn keep_id(root: &Path, wanted: Option<&str>) -> std::io::Result<String> {
    let made = match wanted.filter(|id| is_id(id)) {
        Some(wanted) => wanted.to_owned(),
        None => crate::random::uuid()?,
    };
    let space = store::Directory::open(root)?;
    store::create_in(&space, Path::new(ID_IGNORED), b"*\n")?;
    store::create_in(&space, Path::new(ID), made.as_bytes())?;
    id(root).ok_or_else(|| std::io::Error::other("the space has no readable id"))
}

const VERSIONS_KEY: &str = "versions";
const DECLINED: &str = "declined";

/// Whether the author said «Ahora no» to keeping versions here, as the space's settings record it.
/// Read without a lock: the settings are replaced whole, never edited in place.
pub(crate) fn versions_declined(root: &Path) -> bool {
    fs::read(root.join(".vivarium/space.json"))
        .ok()
        .and_then(|bytes| serde_json::from_slice::<Map<String, Value>>(&bytes).ok())
        .is_some_and(|data| data.get(VERSIONS_KEY).and_then(Value::as_str) == Some(DECLINED))
}

/// Records, through the store, that the author does not want versions here for now.
pub(crate) fn decline_versions(root: &Path, store: &mut Store) -> Result<(), EngineError> {
    let (_lock, mut file) = store::review::space_settings(root)?;
    let mut data = file.decode::<Map<String, Value>>()?.unwrap_or_default();
    if data.get(VERSIONS_KEY).and_then(Value::as_str) != Some(DECLINED) {
        data.insert(VERSIONS_KEY.into(), Value::String(DECLINED.into()));
        file.save(store, &data)?;
    }
    Ok(())
}

/// Where the space stands about versions. `chosen_no` is the answer given when the folder was chosen.
pub(crate) fn versions_state(root: &Path, chosen_no: bool) -> VersionsState {
    if store::keeps(root) {
        VersionsState::Kept
    } else if chosen_no || versions_declined(root) {
        VersionsState::Declined
    } else {
        VersionsState::Ask
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_card_takes_the_first_line_the_author_wrote_not_the_templates() {
        let body = "# Dónde estamos\n\n<!-- una nota\nde varias líneas -->\n<!-- otra -->\nEsto se lee lo primero al volver. Última actualización: 12 de diciembre.\n\n**Publicado.** El capítulo 5 está entero.\n";
        assert_eq!(
            super::first_written_line(body).as_deref(),
            Some("**Publicado.** El capítulo 5 está entero.")
        );
        assert_eq!(super::first_written_line("<!-- nada -->\n\n"), None);
        assert_eq!(
            super::first_written_line("Nora no suelta las cartas.").as_deref(),
            Some("Nora no suelta las cartas.")
        );
    }

    #[test]
    fn the_name_of_a_space_is_read_and_written_in_its_marker() {
        assert_eq!(
            super::name_in("vivarium: 1\nname: \"Ria Lenta\"\n").as_deref(),
            Some("Ria Lenta")
        );
        assert_eq!(super::name_in("vivarium: 1\n"), None);
        assert_eq!(super::name_in(""), None);
        assert_eq!(super::with_name("", "Ria Lenta"), "name: \"Ria Lenta\"\n");
        assert_eq!(
            super::with_name("vivarium: 1\nkind: author-space\n", "Ria \"B\""),
            "vivarium: 1\nkind: author-space\nname: \"Ria \\\"B\\\"\"\n"
        );
        let renamed = super::with_name("vivarium: 1\nname: Viejo\nkind: x\n", "Nuevo");
        assert_eq!(renamed, "vivarium: 1\nname: \"Nuevo\"\nkind: x\n");
        assert_eq!(super::name_in(&renamed).as_deref(), Some("Nuevo"));
    }

    use vivarium_core::{Gender, NodeType, Numbering, NumberingMode, Numerals};

    use super::*;

    fn kit() -> Kit {
        Kit {
            id: "test".to_owned(),
            name: "Test".to_owned(),
            types: vec![NodeType {
                label: "Parte".to_owned(),
                noun: "parte".to_owned(),
                plural: "partes".to_owned(),
                gender: Gender::Feminine,
                numbering: Numbering {
                    mode: NumberingMode::Siblings,
                    numerals: Numerals::RomanParenthesized,
                },
                publishable: true,
                ..NodeType::generic("part")
            }],
            top_types: vec!["part".to_owned()],
            publishes: true,
            bring_in: vivarium_core::BringIn::default(),
        }
    }

    fn branch(level: &str, status: &str, planned: Option<&str>) -> String {
        let planned =
            planned.map_or_else(String::new, |date| format!("x-vivarium-planned: {date}\n"));
        format!(
            "---\ntype: Branch\nx-vivarium-level: {level}\nstatus: {status}\n{planned}---\n\nProse.\n"
        )
    }

    /// A space with one work whose branches are the given files, and the folder it is in.
    fn space_with(
        branches: &[(&str, String)],
    ) -> Result<(tempfile::TempDir, PathBuf), Box<dyn std::error::Error>> {
        let space = tempfile::tempdir()?;
        let work = space.path().join("work");
        fs::create_dir_all(work.join("branches"))?;
        fs::write(space.path().join("vivarium.yml"), "")?;
        fs::write(work.join("index.md"), "---\nokf_version: \"0.3\"\n---\n")?;
        for (name, source) in branches {
            fs::write(work.join("branches").join(name), source)?;
        }
        Ok((space, work))
    }

    #[test]
    fn the_next_delivery_is_the_earliest_planned_day_of_a_branch_that_is_not_published()
    -> Result<(), Box<dyn std::error::Error>> {
        let (_space, work) = space_with(&[
            ("part-1.md", branch("part", "stable", Some("2026-12-05"))),
            ("part-2.md", branch("part", "draft", Some("2026-12-19"))),
            ("part-3.md", branch("part", "draft", Some("2026-12-12"))),
        ])?;
        let kit = kit();
        let nodes = tree::scan(&work, &kit);
        assert_eq!(next_planned(&nodes, &kit).as_deref(), Some("2026-12-12"));
        Ok(())
    }

    /// A chapter named «Aida» with one part, and an eve with a label of its own, in the shipped narrative kit.
    fn chapter_and_eve() -> Result<(tempfile::TempDir, PathBuf), Box<dyn std::error::Error>> {
        let (space, work) = space_with(&[(
            "eve-kelly.md",
            "---\ntype: Branch\nx-vivarium-level: eve\nx-vivarium-label: \"Víspera · Kelly\"\nstatus: stable\nx-vivarium-order: 1\n---\n\nKelly.\n".to_owned(),
        )])?;
        let chapter = work.join("branches/ch-08");
        fs::create_dir_all(&chapter)?;
        fs::write(
            chapter.join("branch.md"),
            "---\ntype: Branch\nx-vivarium-level: chapter\nx-vivarium-name: Aida\nx-vivarium-order: 2\n---\n",
        )?;
        fs::write(chapter.join("part-1.md"), branch("part", "draft", None))?;
        Ok((space, work))
    }

    #[test]
    fn the_card_quotes_the_newest_dated_entry_of_where_we_are_or_else_its_first_line() {
        let months = crate::kit::default_kit()
            .map(|data| data.kit.bring_in.retired.months)
            .unwrap_or_default();
        let body = "Esto se lee lo primero.\n\n**Publicado.** Todo lo de antes.\n\n**A 9 de diciembre.** Antes.\n\n- [ ] **Repaso del 14 de diciembre.** Una tarea.\n\n**13 de diciembre, por la noche.** Lo último.\n\n**13 de diciembre, por la tarde.** Lo de esa tarde.\n\n**12 de diciembre.** Antes aún.\n";
        assert_eq!(
            where_we_are_line(body, &months).as_deref(),
            Some("**13 de diciembre, por la noche.** Lo último.")
        );
        let turn = "**30 de diciembre.** Fin de año.\n\n**2 de enero.** Año nuevo.\n";
        assert_eq!(
            where_we_are_line(turn, &months).as_deref(),
            Some("**2 de enero.** Año nuevo.")
        );
        assert_eq!(
            where_we_are_line("**Publicado.** El capítulo 5.\n", &months).as_deref(),
            Some("**Publicado.** El capítulo 5.")
        );
    }

    #[test]
    fn a_part_is_named_short_with_its_chapter_and_a_titled_branch_by_its_own_label()
    -> Result<(), Box<dyn std::error::Error>> {
        let (_space, work) = chapter_and_eve()?;
        let kit = crate::kit::default_kit()?.kit;
        let work = fs::canonicalize(work)?;
        let nodes = tree::scan(&work, &kit);
        let at = |label: &str| nodes.iter().position(|node| node.label.ends_with(label));
        let part = at("Parte (I)").ok_or("the part")?;
        let chapter = nodes[part].parent.ok_or("the chapter")?;
        assert_eq!(
            tree::short_label(&nodes, part),
            format!("{} (I)", nodes[chapter].label)
        );
        let eve = at("Víspera · Kelly").ok_or("the eve")?;
        assert_eq!(tree::short_label(&nodes, eve), "Víspera · Kelly");
        let (_, followed) = resumed(&work, &nodes, &kit).ok_or("no branch was followed")?;
        assert_eq!(followed.short, format!("{} (I)", nodes[chapter].label));
        assert_eq!(followed.numbered.as_deref(), Some("parte (I)"));
        assert_eq!(followed.title, None);
        assert_eq!(followed.gender, crate::payload::Gender::Feminine);
        Ok(())
    }

    #[test]
    fn a_work_lists_how_many_branches_it_has_and_where_the_author_last_wrote()
    -> Result<(), Box<dyn std::error::Error>> {
        let (_space, work) = space_with(&[
            ("part-1.md", branch("part", "stable", None)),
            ("part-2.md", branch("part", "draft", None)),
        ])?;
        let kit = kit();
        let work = fs::canonicalize(work)?;
        let nodes = tree::scan(&work, &kit);
        assert_eq!(outline(&nodes).as_deref(), Some("2 partes"));
        let last = following(&work, &nodes, &kit).ok_or("no branch was followed")?;
        assert!(last.starts_with("Parte ("), "{last}");
        assert_eq!(outline(&[]), None);
        assert_eq!(following(&work, &[], &kit), None);
        Ok(())
    }

    #[test]
    fn a_work_without_a_planned_day_has_no_next_delivery() -> Result<(), Box<dyn std::error::Error>>
    {
        let (_space, work) = space_with(&[
            ("part-1.md", branch("part", "draft", None)),
            ("part-2.md", branch("part", "draft", Some("2026-13-01"))),
        ])?;
        let kit = kit();
        assert_eq!(next_planned(&tree::scan(&work, &kit), &kit), None);
        Ok(())
    }

    #[test]
    fn the_appearance_is_kept_in_the_space_settings_and_defaults_to_the_system()
    -> Result<(), Box<dyn std::error::Error>> {
        let (space, _work) = space_with(&[])?;
        let mut store = Store::default();
        assert_eq!(
            appearance(space.path(), &mut store, None)?,
            Appearance::System
        );
        assert_eq!(
            appearance(space.path(), &mut store, Some(Appearance::Dark))?,
            Appearance::Dark
        );
        assert_eq!(
            appearance(space.path(), &mut store, None)?,
            Appearance::Dark
        );
        let saved = fs::read_to_string(space.path().join(".vivarium/space.json"))?;
        assert_eq!(saved.trim(), r#"{"appearance":"dark"}"#);
        Ok(())
    }

    #[test]
    fn the_deliveries_of_a_work_are_every_planned_day_not_yet_published_earliest_first()
    -> Result<(), Box<dyn std::error::Error>> {
        let (_space, work) = space_with(&[
            ("part-1.md", branch("part", "stable", Some("2026-12-05"))),
            ("part-2.md", branch("part", "draft", Some("2031-12-19"))),
            ("part-3.md", branch("part", "draft", Some("2020-12-05"))),
            ("part-4.md", branch("part", "draft", None)),
        ])?;
        let kit = kit();
        let found = deliveries(&tree::scan(&work, &kit), &kit);
        let seen: Vec<(&str, &str)> = found
            .iter()
            .map(|delivery| (delivery.label.as_str(), delivery.date.as_str()))
            .collect();
        assert_eq!(
            seen,
            [("Parte (III)", "2020-12-05"), ("Parte (II)", "2031-12-19")],
            "a day that has passed stays in the list, and the published part is not in it"
        );
        Ok(())
    }

    #[test]
    fn saying_not_now_to_versions_is_kept_in_the_space_settings_and_survives_a_restart()
    -> Result<(), Box<dyn std::error::Error>> {
        let (space, _work) = space_with(&[])?;
        assert_eq!(versions_state(space.path(), false), VersionsState::Ask);
        assert_eq!(versions_state(space.path(), true), VersionsState::Declined);
        decline_versions(space.path(), &mut Store::default())?;
        assert_eq!(versions_state(space.path(), false), VersionsState::Declined);
        let saved = fs::read_to_string(space.path().join(".vivarium/space.json"))?;
        assert_eq!(saved.trim(), r#"{"versions":"declined"}"#);
        store::creation::initialize_versions(space.path())?;
        assert_eq!(
            versions_state(space.path(), false),
            VersionsState::Kept,
            "a repository that exists wins over an earlier «Ahora no»"
        );
        Ok(())
    }
}
