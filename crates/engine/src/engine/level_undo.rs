//! «Deshacer» of a level put on top of a tree, or taken away (P28): the files go back byte for byte,
//! and only while nothing has been written since.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use super::{Engine, lock};
use crate::error::EngineError;
use crate::store::{self, Change, Directory};
use crate::templates::SpeciesView;

/// The hidden files a moved branch takes with it.
const BESIDE: [&str; 4] = [
    ".vivarium/branch-locations.json",
    ".vivarium/leaves",
    ".vivarium/comment-anchors",
    ".vivarium/comment-decisions",
];

/// The files of a work a change of levels may touch.
pub(super) type Snapshot = BTreeMap<PathBuf, Vec<u8>>;

/// The last change of levels: the files before it and the files it left.
pub(super) struct LevelUndo {
    work_id: String,
    before: Snapshot,
    after: Snapshot,
}

/// Whether a file or folder is one a change of levels may touch: no hidden one but those a branch takes with it.
fn touched(child: &Path) -> bool {
    let hidden = child
        .file_name()
        .is_some_and(|name| name.to_string_lossy().starts_with('.'));
    !hidden
        || child == Path::new(".vivarium")
        || BESIDE.iter().any(|beside| child.starts_with(beside))
}

fn walk(work: &Directory, path: &Path, files: &mut Snapshot) -> Result<(), EngineError> {
    for (name, folder) in work.entries(path)? {
        let child = path.join(&name);
        if !touched(&child) {
            continue;
        }
        if folder {
            walk(work, &child, files)?;
        } else if path != Path::new(".vivarium") || child.ends_with("branch-locations.json") {
            files.insert(child.clone(), work.read(&child)?);
        }
    }
    Ok(())
}

/// What it takes to turn `from` into `to`.
fn changes(from: &Snapshot, to: &Snapshot) -> Vec<Change> {
    let paths: BTreeSet<&PathBuf> = from.keys().chain(to.keys()).collect();
    paths
        .into_iter()
        .filter(|path| from.get(*path) != to.get(*path))
        .map(|path| Change {
            path: path.clone(),
            before: from.get(path).cloned(),
            after: to.get(path).cloned(),
            permissions: None,
        })
        .collect()
}

impl Engine {
    pub(super) fn snapshot(&self, work_id: &str) -> Result<Snapshot, EngineError> {
        let work = Directory::open(&self.work(work_id)?)?;
        let mut files = Snapshot::new();
        walk(&work, Path::new(""), &mut files)?;
        Ok(files)
    }

    /// Remembers what a change of levels did, so that it can be taken back.
    pub(super) fn keep_undo(&self, work_id: &str, before: Snapshot) -> Result<(), EngineError> {
        let after = self.snapshot(work_id)?;
        lock(&self.state).level_undo = Some(LevelUndo {
            work_id: work_id.to_owned(),
            before,
            after,
        });
        Ok(())
    }

    /// Takes back the last level put on top or taken away: the branches return to their order and
    /// names, and every file to its bytes.
    ///
    /// # Errors
    /// When there is nothing to take back, or something was written since: then nothing changes.
    pub fn undo_level(&self, work_id: &str) -> Result<SpeciesView, EngineError> {
        let now = self.snapshot(work_id)?;
        let path = self.work(work_id)?;
        let mut state = lock(&self.state);
        let undo = state
            .level_undo
            .take()
            .filter(|undo| undo.work_id == work_id)
            .ok_or_else(|| EngineError::Invalid("there is nothing to take back".to_owned()))?;
        if now != undo.after {
            return Err(EngineError::ExternalEditConflict);
        }
        let work = Directory::open(&path)?;
        let _files = store::review::lock_at(&work)?;
        let back = changes(&undo.after, &undo.before);
        state.store.reorder(&work, &back)?;
        clear_folders(&path, &back)?;
        state.open = None;
        state.reported = None;
        drop(state);
        self.species(work_id)
    }
}

/// The folders the files taken back leave empty go too.
fn clear_folders(work: &Path, back: &[Change]) -> Result<(), EngineError> {
    let mut folders: BTreeSet<&Path> = back
        .iter()
        .filter(|change| change.after.is_none())
        .flat_map(|change| change.path.ancestors().skip(1))
        .filter(|folder| !folder.as_os_str().is_empty())
        .collect();
    while let Some(folder) = folders.pop_last() {
        store::remove_empty_dir(&work.join(folder))?;
    }
    Ok(())
}
