//! Notas through the bridge: a note read as the blocks the editor shows and saved as the Mac saves it, each call the engine's
//! own. A payload is the Mac's JSON for it (the types in `ui/src/engine/bindings.ts`).

use vivarium_engine::{BlockEdit, Conversation, EngineError, NoteDraft};

use super::docs::parsed;
use super::{MobileError, Space, json};

#[uniffi::export]
impl Space {
    /// A note as its page opens it (`NotePage`).
    pub fn read_note(&self, work_id: String, id: String) -> Result<String, MobileError> {
        json(&self.engine.read_note(&work_id, &id)?)
    }

    /// Starts a note with her title and what she wrote first (`BlockEdit[]`), and answers its `NotePage`.
    pub fn create_note_page(
        &self,
        work_id: String,
        title: String,
        edits_json: String,
    ) -> Result<String, MobileError> {
        let edits = parsed::<Vec<BlockEdit>>(&edits_json)?;
        json(&self.engine.create_note(&work_id, &title, edits)?)
    }

    /// Saves a note (`NoteDraft`). Answers its line in the list (`NotebookEntry`), or `null` when the file is no longer the
    /// one she opened, and then nothing is written.
    pub fn save_note(
        &self,
        work_id: String,
        id: String,
        draft_json: String,
    ) -> Result<String, MobileError> {
        let draft = parsed::<NoteDraft>(&draft_json)?;
        match self.engine.save_note(&work_id, &id, draft) {
            Ok(entry) => json(&Some(entry)),
            Err(EngineError::ExternalEditConflict) => json(&()),
            Err(error) => Err(error.into()),
        }
    }

    /// Puts both texts of a note another program changed into versions, before she is asked which stays. Refused when the space
    /// keeps versions and none could be made, so that nothing is chosen over words that are nowhere else.
    pub fn keep_both_notes(
        &self,
        work_id: String,
        id: String,
        draft_json: String,
    ) -> Result<(), MobileError> {
        let draft = parsed::<NoteDraft>(&draft_json)?;
        if !self.engine.keep_both_notes(&work_id, &id, draft)? && self.engine.keeps_versions()? {
            return Err(MobileError::Failed {
                detail: "no version could be made of the note".to_owned(),
            });
        }
        Ok(())
    }

    /// «Quitar»: takes a note's file out, when it still reads as it did at `revision`.
    pub fn remove_note(
        &self,
        work_id: String,
        id: String,
        revision: String,
    ) -> Result<(), MobileError> {
        Ok(self
            .engine
            .delete_notebook_entry(&work_id, &id, &revision)?)
    }

    /// «Guardar como nota en el Cuaderno», for a `Conversation` as the Mac told it. Answers the new note with what takes it
    /// back (`MarkedEntry`).
    pub fn save_talk_as_note(
        &self,
        work_id: String,
        conversation_json: String,
    ) -> Result<String, MobileError> {
        let talk = parsed::<Conversation>(&conversation_json)?;
        json(&self.engine.save_told_conversation(&work_id, &talk)?)
    }
}
