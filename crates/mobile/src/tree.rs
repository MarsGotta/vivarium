//! What a tree's species decides («Ajustes del árbol») and the publishing of a whole work, through the bridge. Each call is the
//! engine function the desktop's command calls, with the same payload (`SpeciesView`, `BookSummary`, `BookReceipt` in
//! `ui/src/engine/bindings.ts`). Changing the levels or the species rewrites the author's folder: the engine saves a version
//! first, and what it refuses it leaves untouched.

use std::path::Path;

use vivarium_engine::{BookChoice, BranchMove, EngineError, SpeciesEdit, SpeciesLevel};

use super::review::{decoded, reviewed};
use super::{MobileError, Reviewed, Space, json};

#[uniffi::export]
impl Space {
    /// Changes settings of the tree (`SpeciesEdit` as JSON); answers the `SpeciesView` that results.
    pub fn set_species(&self, work_id: String, edit_json: String) -> Result<Reviewed, MobileError> {
        let edit: SpeciesEdit = decoded(&edit_json)?;
        Ok(reviewed(self.engine.set_species(&work_id, &edit)))
    }

    /// Names a level (`SpeciesLevel` as JSON) above the others, with what the tree held inside one branch of it.
    pub fn add_level(&self, work_id: String, level_json: String) -> Result<Reviewed, MobileError> {
        let level: SpeciesLevel = decoded(&level_json)?;
        Ok(reviewed(self.engine.add_level(&work_id, &level)))
    }

    /// Takes a level away, keeping the names of its branches in a note called `note_title`.
    pub fn remove_level(&self, work_id: String, level_id: String, note_title: String) -> Reviewed {
        reviewed(self.engine.remove_level(&work_id, &level_id, &note_title))
    }

    /// Takes back the last level put on or taken away, unless something was written since.
    pub fn undo_level(&self, work_id: String) -> Reviewed {
        reviewed(self.engine.undo_level(&work_id))
    }

    /// Moves an unpublished branch (`BranchMove` as JSON) before, after or inside another; answers the `MovedBranch`.
    pub fn move_branch(
        &self,
        work_id: String,
        branch_id: String,
        action_json: String,
    ) -> Result<Reviewed, MobileError> {
        let action: BranchMove = decoded(&action_json)?;
        Ok(reviewed(
            self.engine.move_branch(&work_id, &branch_id, &action),
        ))
    }

    /// Stops the saving of a whole work that is under way: it writes nothing.
    pub fn cancel_book(&self) {
        self.engine.cancel_book();
    }

    /// Records that she published the work on `day`, with a version of each text.
    pub fn mark_book_published(&self, work_id: String, day: String) -> Reviewed {
        reviewed(self.engine.mark_book_published(&work_id, &day))
    }
}

#[uniffi::export]
impl Space {
    /// What publishing the whole work would take and leave (`BookSummary`).
    pub async fn book_summary(&self, work_id: String) -> Result<String, MobileError> {
        let summary = self
            .away(move |engine| engine.book_summary(&work_id))
            .await?;
        json(&summary)
    }

    /// The texts that say something else since the work was published (`BookChange[]`).
    pub async fn book_changes(&self, work_id: String) -> Result<String, MobileError> {
        let changes = self
            .away(move |engine| engine.book_changes(&work_id))
            .await?;
        json(&changes)
    }

    /// Writes the HTML and the PDF of the work (`BookChoice` as JSON) into `folder`, which she chose in Files, or into the one
    /// chosen before when none is given (`BookReceipt`). A folder inside the work is answered with `inside`.
    pub async fn save_book(
        &self,
        work_id: String,
        choice_json: String,
        folder: Option<String>,
    ) -> Result<String, MobileError> {
        let choice: BookChoice = decoded(&choice_json)?;
        if let Some(folder) = folder {
            self.keep_outputs_folder(&work_id, &folder)?;
        }
        let receipt = self
            .away(move |engine| engine.save_book(&work_id, &choice))
            .await?;
        json(&receipt)
    }
}

impl Space {
    /// Keeps the folder she chose; one inside the work is `inside`, as the writing screen says it for one text.
    fn keep_outputs_folder(&self, work_id: &str, folder: &str) -> Result<(), MobileError> {
        self.engine
            .choose_outputs_folder(work_id, Path::new(folder))
            .map(|_| ())
            .map_err(|error| MobileError::Failed {
                detail: match error {
                    EngineError::Invalid(_) => "inside".to_owned(),
                    _ => "failed".to_owned(),
                },
            })
    }
}
