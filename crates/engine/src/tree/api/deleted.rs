//! The branches and roots the author deleted, which the version history still holds, and bringing
//! one back to the place it had.

use std::path::Path;

use super::tree_actions::tree_now;
use crate::base::error::EngineError;
use crate::engine::Engine;
use crate::store;
use crate::tree;
use crate::tree::deleted::{
    LISTED, deleted_bytes, describe, held_before, held_with, in_place, removed_in,
};
use crate::tree::payload::{DeletedFile, DeletedKind, TreeEdit};

impl Engine {
    /// The branches and roots deleted from the work, newest first, that the version history can give
    /// back. A file that something else has taken the place of is still listed: asking for it back
    /// says so then. Nothing is written.
    ///
    /// # Errors
    /// When the work is not there or the space's history cannot be read.
    pub fn deleted_files(&self, work_id: &str) -> Result<Vec<DeletedFile>, EngineError> {
        let root = self.root()?;
        let work = self.work(work_id)?;
        let removed = removed_in(&root, work_id)?;
        let directory = store::Directory::open(&work)?;
        let kit = self.work_kit(&work);
        let nodes = tree::scan_open(&directory, &kit);
        Ok(removed
            .chunks(LISTED)
            .flat_map(|some| held_before(&root, some))
            .filter_map(|(removed, relative, bytes)| {
                let mut file = describe(removed, relative, &bytes, &directory, &nodes, &kit)?;
                if file.kind == DeletedKind::Branch {
                    file.name = in_place(&nodes, relative, &file.name);
                }
                Some(file)
            })
            .take(LISTED)
            .collect())
    }

    /// Brings a deleted branch or root back, as its last saved text, to the path it had, and a container with everything that
    /// went with it. Each is made as a new file: nothing that is there now is replaced, and a path that is taken refuses the
    /// request.
    ///
    /// # Errors
    /// When the file is not among the deleted ones, when something is at its path now (nothing is
    /// written), or when the store cannot complete it.
    pub fn restore_deleted(&self, work_id: &str, id: &str) -> Result<TreeEdit, EngineError> {
        let relative = Path::new(id);
        let root = self.root()?;
        let bytes = deleted_bytes(&root, work_id, relative)
            .ok_or_else(|| EngineError::NotFound(id.to_owned()))?;
        let held = held_with(
            &root,
            &store::Directory::open(&self.work(work_id)?)?,
            work_id,
            relative,
        )?;
        let mut hold = self.hold(work_id)?;
        let (state, directory) = hold.parts();
        // Made as a new file: a path that is taken stays as it is and the request is refused.
        state
            .store
            .create_inside(directory, relative, &bytes, true)?;
        state.store.reorder(directory, &held)?;
        let kit = self.work_kit(directory.path());
        let edit = tree_now(directory, &kit);
        let directory = directory.clone();
        drop(hold);
        self.refresh_mentions(directory.path(), work_id);
        Ok(edit)
    }
}
