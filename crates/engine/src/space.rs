//! The author space: a folder with `vivarium.yml` at its root, and the works inside it.

use std::fs;
use std::path::{Path, PathBuf};

use vivarium_core::{Kit, field, split};

use crate::error::EngineError;
use crate::payload::WorkSummary;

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

fn summary(folder: &Path, kit: &Kit) -> Option<WorkSummary> {
    let id = folder_name(folder);
    if id.starts_with('.') {
        return None;
    }
    let source = fs::read_to_string(folder.join("index.md")).ok()?;
    let front = split(&source).front;
    field(front, "okf_version")?;
    let kit_name = field(front, "x-vivarium-kit")
        .filter(|wanted| *wanted == kit.id)
        .map(|_| kit.name.clone());
    Some(WorkSummary {
        title: field(front, "title").unwrap_or_else(|| id.clone()),
        id,
        kit_name,
    })
}

/// The folder of a work, which must be a direct child of the space.
pub(crate) fn work_dir(root: &Path, work_id: &str) -> Option<PathBuf> {
    if work_id.is_empty() || work_id.starts_with('.') || work_id.contains(['/', '\\']) {
        return None;
    }
    let dir = fs::canonicalize(root.join(work_id)).ok()?;
    (dir.parent() == Some(root) && dir.join("index.md").is_file()).then_some(dir)
}
