//! What is open on her screen, the text in the editor and the root on its page, beside what the engine writes in their files.

use std::path::Path;

use crate::base::error::EngineError;
use crate::base::trouble_log::Heeded;
use crate::engine::{Engine, State};
use crate::roots::OpenRoot;
use crate::store::undo::Written;
use crate::store::{self, Change, Directory};
use crate::tree::{self, Planned};
use crate::writing::open_part::Open;
use crate::writing::payload::BranchView;

impl State {
    /// Writes `changes` in the folder of a work, all of them or none. The text in the editor goes along: it stays open where its
    /// file is now, and takes what she writes next.
    pub(crate) fn write_files(
        &mut self,
        work: &Directory,
        changes: &[Change],
    ) -> Result<(), EngineError> {
        match changes {
            // One new file has nothing to put back if it cannot be made, so it goes without the journal of several.
            [
                Change {
                    path,
                    before: None,
                    after: Some(bytes),
                    ..
                },
            ] => self.store.create_inside(work, path, bytes, true)?,
            _ => self.store.reorder(work, changes)?,
        }
        let stays = |open: &mut Open| open.follow(work, changes);
        self.open.take_if(|open| !stays(open));
        let left = |root: &mut OpenRoot| {
            let own = |change: &Change| work.path().join(&change.path) == root.path();
            changes.iter().any(|one| one.after.is_none() && own(one))
        };
        self.open_root.take_if(left);
        Ok(())
    }

    /// Writes one step of a change made of several, and adds it to what the steps before it wrote.
    pub(crate) fn write_step(
        &mut self,
        work: &Directory,
        changes: &[Change],
        done: &mut Vec<Change>,
    ) -> Result<(), EngineError> {
        self.write_files(work, changes)?;
        store::follow_on(done, changes);
        Ok(())
    }

    /// Puts back what the steps of a change wrote, after one of them failed.
    pub(crate) fn take_back_steps(&mut self, work: &Directory, done: &[Change]) {
        let back: Vec<Change> = done.iter().rev().map(Change::reversed).collect();
        self.write_files(work, &back)
            .noted("work", "steps-not-taken-back");
        tree::clear_left(work.path(), &back);
    }

    /// Writes a change of the tree that was worked out, all of it or nothing.
    pub(crate) fn change_tree(
        &mut self,
        work: &Directory,
        planned: &Planned,
    ) -> Result<(), EngineError> {
        self.write_files(work, &planned.changes)?;
        planned.tidy(work);
        Ok(())
    }

    /// Refuses to write over the open part when its file is no longer what the editor read.
    pub(crate) fn held_as_read(
        &self,
        work: &Directory,
        files: &[Written],
    ) -> Result<(), EngineError> {
        let changed = files.iter().any(|file| {
            self.open.as_ref().is_some_and(|open| {
                open.path() == work.path().join(&file.path)
                    && file
                        .before
                        .as_ref()
                        .is_none_or(|bytes| store::hash(bytes) != open.hash())
            })
        });
        if changed {
            return Err(EngineError::ExternalEditConflict);
        }
        Ok(())
    }

    /// Takes in what Vivarium has just written in the file at `path`, when it is the one of the text that is open; nothing when it
    /// wrote nothing there. The page of an open root is told instead ([`Engine::tell_the_page`]), for it holds what the author typed
    /// in it.
    pub(crate) fn take_in(&mut self, work: &Directory, path: &Path) {
        let file = work.path().join(path);
        if let Some(open) = self.open.as_mut().filter(|open| open.path() == file) {
            open.take_in(&self.store);
        }
    }
}

impl Engine {
    /// The text in the editor once the work changed around it: where its file is now, with the blocks the editor has when nothing
    /// was written in it. None when no text of the work is open any more.
    ///
    /// # Errors
    /// When the work is not there, or the file cannot be read.
    pub fn open_text(&self, work_id: &str) -> Result<Option<BranchView>, EngineError> {
        let mut state = self.state();
        let Some(branch) = state
            .open
            .as_ref()
            .filter(|open| open.work_id() == work_id && !open.for_phone)
            .map(|open| open.branch_id().to_owned())
        else {
            return Ok(None);
        };
        self.open_branch_in(&mut state, work_id, &branch, false)
            .map(Some)
    }
}
