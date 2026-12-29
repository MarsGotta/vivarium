//! Ajustes on the phone and tablet, and «Añadir parte». The look of the app and of her text are the space's settings on the desktop
//! (`appearance` and `text_settings`, in `.vivarium/space.json`), read and changed here by the same engine functions; that file does
//! not travel, so each device keeps its own. The models of the tasks are the Mac's: what it last said is read here, and a choice is
//! asked of it through the AI queue (`ai_enqueue`). Her own dictionary and the norm rules are the Mac's too, but the phone's spelling
//! needs them: a change is made on the phone at once and asked of the Mac (`change_spelling`).

use vivarium_engine::{Appearance, SpellingEdit, TextSettings};

use super::review::{Reviewed, decoded, reviewed};
use super::{MobileError, Space, json};

#[uniffi::export]
impl Space {
    /// The look the space is shown in (`Appearance`: `light`, `dark` or `system`), or the same after a change, as the desktop's
    /// `appearance` command reads and keeps it.
    pub fn appearance(&self, next: Option<String>) -> Result<String, MobileError> {
        let next: Option<Appearance> = next
            .map(|word| serde_json::from_value(serde_json::Value::String(word)))
            .transpose()
            .map_err(|error| MobileError::Failed {
                detail: error.to_string(),
            })?;
        json(&self.engine.appearance(next)?)
    }

    /// How her text looks (`TextSettings` as JSON: font, width and size), or the same after a change, as the desktop's
    /// `text_settings` command reads and keeps it.
    pub fn text_settings(&self, next_json: Option<String>) -> Result<String, MobileError> {
        let next: Option<TextSettings> = next_json.as_deref().map(decoded).transpose()?;
        json(&self.engine.text_settings(next)?)
    }

    /// Whether the list of conversations stands beside the whole-screen chat, or the same after she folded or unfolded it: the
    /// desktop's layout setting, which each device keeps for itself.
    pub fn conversations_beside(&self, next: Option<bool>) -> Result<bool, MobileError> {
        let mut layout = self.engine.layout_settings(None)?;
        if let Some(beside) = next {
            layout.conversations = beside;
            layout = self.engine.layout_settings(Some(layout))?;
        }
        Ok(layout.conversations)
    }

    /// The models of the tasks as the Mac last said them (`TaskRoute[]` as JSON), or none when the phone has not heard them yet.
    pub fn mac_models(&self) -> Result<Option<String>, MobileError> {
        self.engine
            .mac_models()?
            .map(|routes| json(&routes))
            .transpose()
    }

    /// The models each tool offers on the Mac, as it last said (`ModelCatalogue` as JSON), or none when it has not.
    pub fn mac_model_list(&self) -> Result<Option<String>, MobileError> {
        self.engine
            .mac_model_list()?
            .map(|list| json(&list))
            .transpose()
    }

    /// A change of hers to the dictionary or the norm rules (`SpellingEdit` as JSON), made on the phone at once and asked of the Mac
    /// (`SpellingSettings`).
    pub fn change_spelling(&self, edit_json: String) -> Result<Reviewed, MobileError> {
        let edit: SpellingEdit = decoded(&edit_json)?;
        Ok(reviewed(self.engine.change_spelling(edit)))
    }

    /// «Añadir parte»: a new branch inside `parent_id` of the kind `type_id`, through the store, as the desktop's `add_branch`
    /// (`AddedBranch`). It travels to the Mac with the next sync.
    pub fn add_branch(
        &self,
        work_id: String,
        parent_id: Option<String>,
        type_id: Option<String>,
    ) -> Result<String, MobileError> {
        json(
            &self
                .engine
                .add_branch(&work_id, parent_id.as_deref(), type_id.as_deref())?,
        )
    }
}
