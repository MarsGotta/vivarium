//! «Deshacer» of a level put on top of a tree, or taken away (P28): the files go back byte for byte,
//! and only while nothing has been written since.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use crate::base::error::EngineError;
use crate::engine::Engine;
use crate::kit::species::SpeciesView;
use crate::store::branch_records::{self, BranchRecord};
use crate::store::{self, Change, Directory, layout};
use crate::tree;

/// Where a change of levels may write, beside the work's own documents and what a moved branch takes with it: the tree, the
/// settings of the work and the notebook, which takes the note.
const WRITTEN: [&str; 6] = [
    "branches",
    "index.md",
    "species.md",
    "notebook",
    layout::WORK_TYPES,
    layout::LOCATIONS,
];

/// What each file of those places holds, without the file being kept: words by their hash, anything else by its size and date.
type Seen = BTreeMap<PathBuf, String>;

/// The last change of levels: what it wrote, and every file it could have written as it left it.
pub(crate) struct LevelUndo {
    work_id: String,
    files: Vec<Change>,
    left: Seen,
    /// Where each file goes back to, in the order it does.
    back: Vec<(String, String)>,
}

impl LevelUndo {
    pub(crate) fn of(
        work_id: &str,
        work: &Directory,
        files: Vec<Change>,
        moved: &[(String, String)],
    ) -> Result<Self, EngineError> {
        let back = moved
            .iter()
            .rev()
            .map(|(from, to)| (to.clone(), from.clone()));
        Ok(Self {
            work_id: work_id.to_owned(),
            files,
            left: seen(work),
            back: back.collect(),
        })
    }
}

fn seen(work: &Directory) -> Seen {
    let mut found = Seen::new();
    let documents = layout::DOCUMENTS.iter().map(|(name, _)| *name);
    let records = BranchRecord::ALL.iter().map(|record| record.directory());
    let places = WRITTEN.into_iter().chain(documents).map(PathBuf::from);
    let named = branch_records::naming_branches();
    for place in places.chain(records).chain(named) {
        see(work, &place, &mut found);
    }
    found
}

/// Takes in the file at `path`, or every one below the folder there, hidden ones left out.
fn see(work: &Directory, path: &Path, found: &mut Seen) {
    let Ok(entries) = work.entries(path) else {
        if let Some(mark) = mark(work, path) {
            found.insert(path.to_path_buf(), mark);
        }
        return;
    };
    for (name, _) in entries {
        if !name.to_string_lossy().starts_with('.') {
            see(work, &path.join(name), found);
        }
    }
}

fn mark(work: &Directory, path: &Path) -> Option<String> {
    if path
        .extension()
        .is_some_and(|kind| kind == "md" || kind == "json")
    {
        return work.read(path).ok().map(|bytes| store::hash(&bytes));
    }
    let found = work.open_regular(path).ok()?.metadata().ok()?;
    Some(format!("{} {:?}", found.len(), found.modified().ok()?))
}

impl Engine {
    /// Takes back the last level put on top or taken away: the branches return to their order and
    /// names, and every file to its bytes.
    ///
    /// # Errors
    /// When there is nothing to take back, or something was written since: then nothing changes.
    pub fn undo_level(&self, work_id: &str) -> Result<SpeciesView, EngineError> {
        let moved;
        {
            let mut hold = self.hold(work_id)?;
            let (state, work) = hold.parts();
            let undo = state
                .level_undo
                .as_ref()
                .filter(|undo| undo.work_id == work_id)
                .ok_or_else(|| EngineError::Invalid("there is nothing to take back".to_owned()))?;
            if seen(work) != undo.left {
                return Err(EngineError::ExternalEditConflict);
            }
            let back: Vec<Change> = undo.files.iter().rev().map(Change::reversed).collect();
            state.write_files(work, &back)?;
            // Forgotten only once written: a refused undo can be asked again.
            moved = state.level_undo.take().map(|undo| undo.back);
            tree::clear_left(work.path(), &back);
        }
        self.follow_her_moves(work_id, &moved.unwrap_or_default());
        self.species(work_id)
    }
}
