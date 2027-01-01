//! The Escaleta's views (P19): what the Vista of the outline shows, what a move on its Tablero would do to the story's
//! chronology, and the name the author gives the outline in Ajustes de la obra, kept in the work's own settings file
//! through the store.

use crate::base::error::EngineError;
use crate::documents::outline::{OutlineMoveCheck, OutlineNaming};
use crate::documents::outline_views::{config_of, input, naming, outline_document};
use crate::documents::{outline as outline_view, views};
use crate::engine::Engine;
use crate::kit;
use crate::kit::species::SpeciesEdit;
use crate::kit::templates::root_types_of;
use crate::roots;
use crate::store::Directory;
use crate::tree::payload::BranchMove;
use crate::tree::{self, types};

impl Engine {
    /// What the work calls its outline: the author's name for it, or its kit's. None when the kit has no outline.
    ///
    /// # Errors
    /// When the work is not there.
    pub fn outline_naming(&self, work_id: &str) -> Result<Option<OutlineNaming>, EngineError> {
        let work = self.work(work_id)?;
        Ok(naming(&work, &self.work_kit(&work)))
    }

    /// Gives the work's outline a name of the author's own, or gives it back its kit's when `name` is empty: kept in
    /// the work's `species.md`, where the settings of the tree are.
    ///
    /// # Errors
    /// When the work is not there, its kit has no outline, the name is too long, or the file cannot be written.
    pub fn set_outline_name(
        &self,
        work_id: &str,
        name: Option<&str>,
    ) -> Result<OutlineNaming, EngineError> {
        let none = || EngineError::Invalid("the work's kit has no outline".to_owned());
        let current = self.outline_naming(work_id)?.ok_or_else(none)?;
        let name = types::outline_words(name)?.unwrap_or(current.kit_name);
        if name != current.name {
            let edit = SpeciesEdit {
                outline_name: Some(name),
                ..SpeciesEdit::default()
            };
            self.set_species(work_id, &edit)?;
        }
        self.outline_naming(work_id)?.ok_or_else(none)
    }

    /// Whether moving a unit of the work as `action` says would break the story's chronology, from the days the text
    /// already says: what the Tablero asks before a part lands. Nothing is written.
    ///
    /// # Errors
    /// When the work or the branch is not there, or the move is not one the tree allows.
    pub fn outline_move_check(
        &self,
        work_id: &str,
        branch_id: &str,
        action: &BranchMove,
    ) -> Result<OutlineMoveCheck, EngineError> {
        let work = self.work(work_id)?;
        let directory = Directory::open(&work)?;
        let kit = self.work_kit(&work);
        let placed = tree::landing(&directory, &kit, branch_id, action)?;
        let not_there = || EngineError::NotFound(branch_id.to_owned());
        let Some(config) = config_of(&work, &kit) else {
            return Err(not_there());
        };
        let words = kit::view_words(&kit);
        let catalogue = roots::catalogue(&work, &root_types_of(&work))?;
        let names = views::names_of(&catalogue);
        let document = outline_document(&work, |id, now| self.good_text(work_id, id, now));
        let input = input(&work, &kit, &config, &words, &names, &catalogue, None);
        outline_view::move_check(&document, &input, branch_id, placed).ok_or_else(not_there)
    }
}
