use crate::base::error::EngineError;
use crate::engine::Engine;
use crate::kit;
use crate::kit::templates::{self, root_type, root_types_of};
use crate::roots;
use crate::roots::payload::{RootCatalogue, RootSummary, RootView};

impl Engine {
    /// Lists the work's roots and the types provided by its kit.
    ///
    /// # Errors
    /// When the work or its roots directory cannot be read.
    pub fn list_roots(&self, work_id: &str) -> Result<RootCatalogue, EngineError> {
        let work = self.work(work_id)?;
        let mut catalogue = roots::catalogue(&work, &root_types_of(&work))?;
        if let Some(kit) = kit::of_work(&work).filter(|kit| !kit.proposes_templates) {
            templates::offer_blank(&mut catalogue.types, &kit.root_types);
        }
        Ok(catalogue)
    }

    /// Creates a draft from a kit template. The root whose page is open stays the open one.
    ///
    /// # Errors
    /// When the type is absent from the work's kit, or the new file cannot be created.
    pub fn create_root(
        &self,
        work_id: &str,
        type_id: &str,
        name: &str,
        group: Option<&str>,
    ) -> Result<RootView, EngineError> {
        self.create_root_at(work_id, type_id, name, &self.today(), group)
    }

    /// The same, saying it was made at `date`.
    pub(crate) fn create_root_at(
        &self,
        work_id: &str,
        type_id: &str,
        name: &str,
        date: &str,
        group: Option<&str>,
    ) -> Result<RootView, EngineError> {
        let mut hold = self.hold(work_id)?;
        let (state, work) = hold.parts();
        let kind = root_type(work.path(), type_id)?;
        let root = roots::create(&mut state.store, work.path(), &kind, group, name, date)?;
        let view = root.view(&root_types_of(work.path()));
        let work = work.clone();
        drop(hold);
        self.refresh_mentions(work.path(), work_id);
        Ok(view)
    }

    /// Changes only the selected root's title and name history.
    ///
    /// # Errors
    /// If the root no longer holds the selected revision or its header cannot be edited safely.
    pub fn rename_root(
        &self,
        work_id: &str,
        id: &str,
        base: &str,
        name: &str,
    ) -> Result<RootView, EngineError> {
        let mut hold = self.hold(work_id)?;
        let (state, work) = hold.parts();
        let mut root = state.read_root(work.path(), id)?;
        if !root.matches(work.path(), id) {
            return Err(EngineError::ExternalEditConflict);
        }
        let view = root.rename(&mut state.store, &root_types_of(work.path()), base, name)?;
        let work = work.clone();
        drop(hold);
        self.refresh_mentions(work.path(), work_id);
        Ok(view)
    }

    /// Makes a named folder within the selected type.
    ///
    /// # Errors
    /// If the type or name is invalid or the directory cannot be created.
    pub fn create_root_group(
        &self,
        work_id: &str,
        type_id: &str,
        name: &str,
    ) -> Result<(), EngineError> {
        let mut hold = self.hold(work_id)?;
        let (state, work) = hold.parts();
        roots::create_group(
            &mut state.store,
            work,
            &root_type(work.path(), type_id)?,
            name,
        )?;
        let work = work.clone();
        drop(hold);
        self.refresh_mentions(work.path(), work_id);
        Ok(())
    }

    /// Saves the selected order of roots sharing one folder and type.
    ///
    /// # Errors
    /// If the sibling set has changed or any of its metadata cannot be edited safely.
    pub fn reorder_roots(
        &self,
        work_id: &str,
        order: &[(String, String)],
    ) -> Result<Vec<RootSummary>, EngineError> {
        let mut hold = self.hold(work_id)?;
        let (state, work) = hold.parts();
        let changed = roots::reorder(&mut state.store, work, &root_types_of(work.path()), order)?;
        let work = work.clone();
        drop(hold);
        self.refresh_mentions(work.path(), work_id);
        Ok(changed)
    }

    /// Moves a root to a folder of its type and leaves an OKF redirect.
    ///
    /// # Errors
    /// If the revisions, type or target do not match, or the move cannot be saved.
    pub fn move_root_to_group(
        &self,
        work_id: &str,
        type_id: &str,
        root_id: &str,
        group_id: &str,
        base: &str,
    ) -> Result<RootView, EngineError> {
        let mut hold = self.hold(work_id)?;
        let (state, work) = hold.parts();
        state.store.recover_root_move(work)?;
        let root = roots::move_to_group(
            &mut state.store,
            work,
            &root_type(work.path(), type_id)?,
            root_id,
            group_id,
            base,
        )?;
        let view = root.view(&root_types_of(work.path()));
        if state
            .open_root
            .as_ref()
            .is_some_and(|open| open.matches(work.path(), root_id))
        {
            state.open_root = Some(root);
        }
        let work = work.clone();
        drop(hold);
        self.refresh_mentions(work.path(), work_id);
        Ok(view)
    }
}
