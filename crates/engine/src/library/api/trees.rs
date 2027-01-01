//! What the author does with a whole tree from the library: what it is at, putting it away, its name and the Trash.

use std::path::{Path, PathBuf};

use vivarium_core::{is_iso_date, with_title, with_tree_archived, with_tree_state};

use crate::base::error::EngineError;
use crate::base::locks::lock;
use crate::engine::Engine;
use crate::library::payload::SpaceStatus;
use crate::store::{self, Directory, Moment, whole_tree};
use crate::tree::payload::TreeState;

const INDEX: &str = "index.md";
const LONGEST_NAME: usize = 200;

/// The tree the author sent to the Trash last, while they may still take it back in this run of the app.
pub(crate) struct TrashedTree {
    id: String,
    at: PathBuf,
}

impl Engine {
    /// Writes what the author says the tree is at, or takes it back to saying nothing.
    ///
    /// # Errors
    /// If the tree is not there, its `index.md` changed meanwhile or cannot be written.
    pub fn set_tree_state(
        &self,
        id: &str,
        state: Option<TreeState>,
    ) -> Result<SpaceStatus, EngineError> {
        self.edit_index(id, |source| with_tree_state(source, state.map(Into::into)))
    }

    /// Puts the tree away, or takes it back to the library. Its folder does not move and what it is at stays.
    /// `on` is the day it had been archived, when this takes a recovery back.
    ///
    /// # Errors
    /// If the tree is not there, its `index.md` changed meanwhile or cannot be written.
    pub fn archive_tree(
        &self,
        id: &str,
        archived: bool,
        on: Option<&str>,
    ) -> Result<SpaceStatus, EngineError> {
        let today = self.today();
        let day = on.filter(|day| is_iso_date(day)).unwrap_or(&today);
        self.edit_index(id, |source| {
            with_tree_archived(source, archived.then_some(day))
        })
    }

    /// Gives the tree another name. Its folder keeps the one it has, so nothing that points to it breaks.
    ///
    /// # Errors
    /// If the name is not one, the tree is not there, or its `index.md` changed meanwhile or cannot be written.
    pub fn rename_tree(&self, id: &str, name: &str) -> Result<SpaceStatus, EngineError> {
        let name = name.trim();
        if name.is_empty() || name.len() > LONGEST_NAME || name.chars().any(char::is_control) {
            return Err(EngineError::Invalid("that is not a name".to_owned()));
        }
        self.edit_index(id, |source| with_title(source, Some(name)))
    }

    fn edit_index(
        &self,
        id: &str,
        change: impl FnOnce(&str) -> Option<String>,
    ) -> Result<SpaceStatus, EngineError> {
        let mut state = self.state();
        let root = state.root()?.to_path_buf();
        let tree = Directory::open(&state.work(id)?)?;
        {
            let _files = store::review::lock_at(&tree)?;
            let before = tree.read(Path::new(INDEX))?;
            let after = std::str::from_utf8(&before)
                .ok()
                .and_then(change)
                .ok_or_else(|| EngineError::Invalid("its index cannot be edited".to_owned()))?;
            if after.as_bytes() != before {
                state.store.reorder(
                    &tree,
                    &[store::Change {
                        path: INDEX.into(),
                        before: Some(before),
                        after: Some(after.into_bytes()),
                        permissions: None,
                    }],
                )?;
            }
        }
        let status = self.library_status(&mut state, &root);
        drop(state);
        self.version(Moment::Now);
        Ok(status)
    }

    /// Sends the whole folder of a tree to the Trash. Its texts go into a version first. The folder goes whole or stays as
    /// it was.
    ///
    /// # Errors
    /// If there is no Trash, the tree is not there, the AI is working on it, or the folder could not go.
    pub fn trash_tree(&self, id: &str) -> Result<SpaceStatus, EngineError> {
        let take = self
            .trash
            .get()
            .ok_or_else(|| EngineError::Io("there is no Trash".to_owned()))?;
        self.leave_tree(id)?;
        self.keep_for_the_copy();
        let tree = Directory::open(&self.work(id)?)?;
        let texts = whole_tree::texts(&tree)?;
        self.state().store.keep_copies(&tree, &texts);
        self.version(Moment::Now);

        let mut state = self.state();
        let root = state.root()?.to_path_buf();
        let at = state.store.take_out(&tree, &texts, take)?;
        state.library.forget(id);
        state.library.trashed = Some(TrashedTree {
            id: id.to_owned(),
            at,
        });
        let status = self.library_status(&mut state, &root);
        drop(state);
        self.version(Moment::Now);
        self.keep_for_the_copy();
        Ok(status)
    }

    /// Brings back the tree the author sent to the Trash last, to the place it had.
    ///
    /// # Errors
    /// If there is none, something took its place, or it cannot be taken out of the Trash.
    pub fn restore_trashed_tree(&self) -> Result<SpaceStatus, EngineError> {
        let mut state = self.state();
        let root = state.root()?.to_path_buf();
        let trashed = state
            .library
            .trashed
            .take()
            .ok_or_else(|| EngineError::NotFound("a tree in the Trash".to_owned()))?;
        let space = Directory::open(&root)?;
        if let Err(error) = state.store.bring_in_whole(&space, &trashed.at, &trashed.id) {
            state.library.trashed = Some(trashed);
            return Err(error.into());
        }
        state.library.adopt(&trashed.id);
        let status = self.library_status(&mut state, &root);
        drop(state);
        self.version(Moment::Now);
        Ok(status)
    }

    /// Follows in the library a tree whose folder got another name in a sync.
    pub(crate) fn tree_is_called(&self, was: &str, now: &str) {
        self.state().library.follow(was, now);
    }

    /// Lets go of whatever the engine holds of a tree that is about to move.
    fn leave_tree(&self, id: &str) -> Result<(), EngineError> {
        let held = lock(&self.server).has(id);
        if held {
            // A preference run does not count: closing the work ends it.
            self.will_have_room()?;
        }
        if held
            || self
                .state()
                .open
                .as_ref()
                .is_some_and(|open| open.work_id() == id)
        {
            self.close_work();
        }
        Ok(())
    }
}
