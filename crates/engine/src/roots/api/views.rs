//! The roots a view inside a text shows (P20): each read as it is, without opening it, and the fields
//! the author changes there written through the same save a root's page uses.

use crate::base::error::EngineError;
use crate::engine::Engine;
use crate::kit::templates::root_types_of;
use crate::roots::payload::{RootEdits, RootFieldEdit, RootView};

impl Engine {
    /// A root as its file reads now. The root the editor holds open stays the open one.
    ///
    /// # Errors
    /// When the file or work is missing or the path leaves the work.
    pub fn peek_root(&self, work_id: &str, id: &str) -> Result<RootView, EngineError> {
        let state = self.state();
        let work = state.work(work_id)?;
        let root = state
            .read_root(&work, id)?
            .or_good(|id, now| state.good_text(work_id, id, now));
        drop(state);
        Ok(root.view(&root_types_of(&work)))
    }

    /// Changes fields of a root's card from somewhere other than its page. Every other byte of the file stays.
    ///
    /// # Errors
    /// If the root no longer holds the revision `base`, or a field cannot be edited safely.
    pub fn set_root_fields(
        &self,
        work_id: &str,
        id: &str,
        base: &str,
        fields: Vec<RootFieldEdit>,
    ) -> Result<RootView, EngineError> {
        let mut hold = self.hold(work_id)?;
        let (state, work) = hold.parts();
        let mut root = state.read_root(work.path(), id)?;
        if root.revision() != base {
            return Err(EngineError::ExternalEditConflict);
        }
        let changes = RootEdits {
            fields,
            ..RootEdits::default()
        };
        let types = &root_types_of(work.path());
        let view = root.save(&mut state.store, types, changes, (None, false))?;
        let work = work.clone();
        drop(hold);
        self.refresh_mentions(work.path(), work_id);
        Ok(view)
    }
}
