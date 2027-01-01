//! The settings of a tree that its species decides: `species.md` is written when the author changes
//! one of them, and the names the work kept in `.vivarium/types.json` and in its outline move into it.

use std::path::Path;

use crate::base::error::EngineError;
use crate::base::locks::lock;
use crate::engine::Engine;
use crate::kit::species::{SpeciesEdit, SpeciesLevel, SpeciesView};
use crate::library::species::{changed_file, checked, moved};
use crate::roots::templates::{Held, rewrite, text_of};
use crate::store::version_names::BEFORE_SPECIES;
use crate::store::{Change, Directory};
use crate::tree::types::{species_of, without_outline_name};
use crate::writing::event::WritingEvent;

impl Engine {
    /// Changes settings of the tree, keeping them in `species.md`. The first time, and whenever the
    /// species or the levels change, a version is saved before.
    ///
    /// # Errors
    /// When the work is not there, two levels share a name, or the file cannot be written.
    pub fn set_species(
        &self,
        work_id: &str,
        edit: &SpeciesEdit,
    ) -> Result<SpeciesView, EngineError> {
        let current = self.species(work_id)?;
        let levels = edit
            .levels
            .as_deref()
            .map(|levels| checked(levels, &current.levels))
            .transpose()?;
        let marked = edit.levels.is_some() || edit.species.is_some();
        self.write_species(work_id, &current, edit, levels.as_deref(), marked)?;
        self.species(work_id)
    }

    /// Writes `species.md`, and the Zeed when its questions moved, both or neither, over what they were worked out from.
    fn write_species(
        &self,
        work_id: &str,
        current: &SpeciesView,
        edit: &SpeciesEdit,
        levels: Option<&[SpeciesLevel]>,
        marked: bool,
    ) -> Result<(), EngineError> {
        let held = self.held(work_id)?;
        let _one_at_a_time = lock(&self.recording);
        let changes = {
            let _hold = self.hold(work_id)?;
            self.species_changes(held.directory(), (current, edit), levels)?
        };
        // A new species file is a version of its own: what was before has none.
        let new = changes.iter().any(|one| one.before.is_none());
        if marked || new {
            self.keep_before(&held, &changes)?;
        }
        if !changes.is_empty() {
            let mut hold = self.hold(work_id)?;
            let (state, directory) = hold.parts();
            state.write_files(directory, &changes)?;
        }
        self.tell(WritingEvent::VersionsChanged);
        Ok(())
    }

    /// What `edit` writes: the species file, the Zeed when its questions move, and the type settings whose name of the
    /// outline the file says from now on. Nothing when the file stays as it is. Asked with the files locked.
    pub(crate) fn species_changes(
        &self,
        work: &Directory,
        (current, edit): (&SpeciesView, &SpeciesEdit),
        levels: Option<&[SpeciesLevel]>,
    ) -> Result<Vec<Change>, EngineError> {
        let Some(file) = changed_file(work, current, edit, levels)? else {
            return Ok(Vec::new());
        };
        let aside = moved(work, current, edit)?;
        let types = without_outline_name(work)?;
        Ok(std::iter::once(file).chain(aside).chain(types).collect())
    }

    /// The version before the species or the levels change, with the Zeed when its questions move.
    pub(crate) fn keep_before(&self, held: &Held, changes: &[Change]) -> Result<(), EngineError> {
        if changes.is_empty() {
            return Ok(());
        }
        // A tree with no species.md yet keeps the version on its index.
        let index = Path::new("index.md");
        let source = text_of(held.directory(), index).ok();
        let index = rewrite(index.to_path_buf(), source.clone(), source);
        let kept: Vec<Change> = changes.iter().cloned().chain([index]).collect();
        held.keep_as(&kept, &(self.now)(), BEFORE_SPECIES)
    }

    /// What the work's species decides.
    ///
    /// # Errors
    /// When the work is not there.
    pub fn species(&self, work_id: &str) -> Result<SpeciesView, EngineError> {
        let work = self.work(work_id)?;
        let directory = Directory::open(&work)?;
        let kit = self.work_kit(&work);
        Ok(species_of(&work, &directory, &kit))
    }
}
