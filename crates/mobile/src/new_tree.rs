//! Starting a new tree on the phone, with the desktop's own engine functions: the kits and the paused conversations, keeping one,
//! discarding one and creating the tree through the phone's store (its Semilla, its documents and the roots she accepted). The new
//! work goes to the Mac with the next sync. A turn of the conversation is asked of the Mac through the queue (`ai_enqueue` with a
//! `discussTree` request), and the Mac's reply is taken into the saved conversation by the engine; the payloads are the desktop's
//! (`NewTreeOptions`, `TreeDraft`, `CreatedTree`), typed in `ui/src/engine/bindings.ts`.

use vivarium_engine::{EngineError, TreeDraft};

use super::{MobileError, Space, json};

fn draft_of(text: &str) -> Result<TreeDraft, MobileError> {
    serde_json::from_str(text).map_err(|error| MobileError::Failed {
        detail: error.to_string(),
    })
}

#[uniffi::export]
impl Space {
    /// The kits a tree can grow from and the conversations kept to take up again (`NewTreeOptions`).
    pub fn new_tree_options(&self) -> Result<String, MobileError> {
        json(&self.engine.new_tree_options()?)
    }

    /// Whether a new work of the kit starts with an outline, as `create_tree` writes it.
    pub fn new_tree_outline(&self, kit_id: String) -> bool {
        self.engine.new_tree_outline(&kit_id)
    }

    /// Keeps a conversation (`TreeDraft`) to take up again. A reply the Mac sent since the screen last read it is never taken back.
    pub fn save_tree_draft(&self, draft_json: String) -> Result<(), MobileError> {
        Ok(self.engine.save_tree_draft(&draft_of(&draft_json)?)?)
    }

    /// Discards a kept conversation and what of it still waits for the Mac.
    pub fn discard_tree_draft(&self, id: String) -> Result<(), MobileError> {
        self.engine.discard_tree_draft(&id)?;
        Ok(self.engine.drop_tree_turns(&id)?)
    }

    /// Creates the tree as the desktop does (`CreatedTree`), and drops what of its conversation still waits for the Mac. A folder
    /// that is taken says `folderTaken`.
    pub fn create_tree(&self, draft_json: String) -> Result<String, MobileError> {
        let draft = draft_of(&draft_json)?;
        let created = self
            .engine
            .create_tree(&draft)
            .map_err(|error| match error {
                EngineError::FolderTaken => MobileError::Failed {
                    detail: "folderTaken".to_owned(),
                },
                other => other.into(),
            })?;
        self.engine.drop_tree_turns(&draft.id)?;
        json(&created)
    }
}
