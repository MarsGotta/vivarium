//! The author space: a folder with `vivarium.yml` at its root, the works inside it and its settings.

use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use ts_rs::TS;
use vivarium_core::{Kit, Status, field, split};

use crate::kit::{for_form, form_name, matches_kit};
use crate::store::{self, Directory, Store};
use crate::tree::{self, Node};

use crate::error::EngineError;
use crate::payload::WorkSummary;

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

/// What the app was pointed at.
#[derive(Debug, Clone)]
pub(crate) enum Launch {
    None,
    NotASpace(String),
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

/// Opens a folder as an author space only when `vivarium.yml` is at its root. Nothing is written.
pub(crate) fn launch(folder: &Path) -> Launch {
    match fs::canonicalize(folder) {
        Ok(root) if root.join("vivarium.yml").is_file() => Launch::Space(root),
        _ => Launch::NotASpace(folder_name(folder)),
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

pub(crate) fn summary(folder: &Path, kit: &Kit) -> Option<WorkSummary> {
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
    let kit_name = matches_kit(front, kit).then(|| kit.name.clone());
    let form = field(front, "x-vivarium-form");
    let work_kit = for_form(kit, form.as_deref().unwrap_or_default());
    let nodes = tree::scan(folder, &work_kit);
    let next_planned = next_planned(&nodes, &work_kit);
    let (outline, following) = (outline(&nodes), following(folder, &nodes));
    Some(WorkSummary {
        title: field(front, "title").unwrap_or_else(|| id.clone()),
        id,
        kit_name,
        form_name: form.as_deref().and_then(form_name),
        where_we_are: Directory::open(folder)
            .ok()
            .and_then(|folder| crate::roots::where_we_are_prose(&folder))
            .and_then(|body| {
                body.lines()
                    .find(|line| !line.trim().is_empty())
                    .map(str::to_owned)
            }),
        missing: false,
        changed_outside: false,
        next_planned,
        outline,
        following,
    })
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
fn following(work: &Path, nodes: &[Node]) -> Option<String> {
    let (at, _) = tree::last_changed(work, nodes)?;
    Some(tree::trail(nodes, at).join(" · "))
}

/// The day of the work's next planned delivery: the earliest one among the branches that are not
/// published. A day that has passed is kept as it is.
fn next_planned(nodes: &[Node], kit: &Kit) -> Option<String> {
    nodes
        .iter()
        .filter(|node| {
            node.saved_status != Some(Status::Stable)
                && kit.publishable_level.as_ref() == Some(&node.level.id)
        })
        .filter_map(|node| node.planned.as_deref())
        .min()
        .map(str::to_owned)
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
        .and_then(|value| serde_json::from_value::<Appearance>(value).ok())
        .unwrap_or_default())
}

#[cfg(test)]
mod tests {
    use vivarium_core::{Gender, Level, Numerals};

    use super::*;

    fn kit() -> Kit {
        Kit {
            id: "test".to_owned(),
            name: "Test".to_owned(),
            levels: vec![Level {
                id: "part".to_owned(),
                label: "Parte".to_owned(),
                compact_label: None,
                noun: "parte".to_owned(),
                plural: "partes".to_owned(),
                gender: Gender::Feminine,
                numerals: Numerals::RomanParenthesized,
            }],
            publishable_level: Some("part".to_owned()),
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
        let last = following(&work, &nodes).ok_or("no branch was followed")?;
        assert!(last.starts_with("Parte ("), "{last}");
        assert_eq!(outline(&[]), None);
        assert_eq!(following(&work, &[]), None);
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
}
