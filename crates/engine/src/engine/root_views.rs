//! The roots a view inside a text shows (P20): each read as it is, without opening it, and the fields
//! the author changes there written through the same save a root's page uses.

use super::{Engine, lock};
use crate::error::EngineError;
use crate::roots::OpenRoot;
use crate::store;
use crate::{RootEdits, RootFieldEdit, RootView};

impl Engine {
    /// A root as its file reads now. The root the editor holds open stays the open one.
    ///
    /// # Errors
    /// When the file or work is missing or the path leaves the work.
    pub fn peek_root(&self, work_id: &str, id: &str) -> Result<RootView, EngineError> {
        let work = self.work(work_id)?;
        let root = OpenRoot::read(&work, id)?.or_good(|id, now| self.good_text(work_id, id, now));
        Ok(root.view(&self.root_types_for(&work)))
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
        let mut state = lock(&self.state);
        let work = state.work(work_id)?;
        let files = store::review::lock(&work)?;
        let open = state
            .open_root
            .as_ref()
            .filter(|open| open.matches(&work, id));
        let is_open = open.is_some();
        let mut root = match open {
            Some(open) => open.clone(),
            None => OpenRoot::read(&work, id)?,
        };
        let changes = RootEdits {
            fields,
            ..RootEdits::default()
        };
        let types = &self.root_types_for(&work);
        let view = root.save(&mut state.store, types, base, changes, None)?;
        if is_open {
            state.open_root = Some(root);
        }
        drop(files);
        drop(state);
        self.refresh_mentions(&work, work_id);
        Ok(view)
    }
}
