//! What the phone keeps of the settings that are the Mac's, since no sync carries them.
//!
//! Both live in the Mac's own files of the author space (`.vivarium/agent/settings.json` and `.vivarium/space.json`), which do not
//! travel. The models of the tasks are shown on the phone as the Mac last said them, kept in `.vivarium/phone/mac-models.json`, and a
//! choice waits in the queue for the Mac. Her own dictionary and the norm rules also decide what the phone's own spelling marks, so the
//! phone keeps the Mac's answer in its own `.vivarium/space.json` through the store, with what she changed on the phone and the Mac
//! has not taken yet laid over it. A change of hers is made on the phone at once (her spelling follows it) and waits, as one request,
//! for the Mac. Every change of the dictionary says what the list becomes, so carrying one out twice changes nothing.

use std::path::Path;

use crate::base::error::EngineError;
use crate::engine::Engine;
use crate::language::{self, SpellingEdit, SpellingSettings};
use crate::phone::ai::QueuedKind;
use crate::phone::host::ai::{AiCall, AiReply};
use crate::store::{self, Directory};

/// What the phone last heard from the Mac about the models of the tasks: the Mac's `TaskRoute[]`, as it answered.
const MAC_MODELS: &str = ".vivarium/phone/mac-models.json";
/// And the models each tool offers on the Mac (`ModelCatalogue`), or null when it did not say.
const MAC_MODEL_LIST: &str = ".vivarium/phone/mac-model-list.json";

impl Engine {
    /// Keeps what an answer of the Mac says of a setting that no sync carries. Only the phone keeps it.
    pub(crate) fn keep_setting_from_mac(&self, reply: &AiReply) {
        if !self.phone {
            return;
        }
        // What cannot be written is shown as it was before: the next answer brings it again.
        let _ = match reply {
            AiReply::Models { routes, catalogue } => self
                .keep_mac_file(MAC_MODELS, routes)
                .and_then(|()| self.keep_mac_file(MAC_MODEL_LIST, catalogue)),
            AiReply::Spelling { settings } => self.keep_mac_spelling(settings),
            _ => Ok(()),
        };
    }

    fn keep_mac_file(&self, file: &str, value: &serde_json::Value) -> Result<(), EngineError> {
        let root = self.root()?;
        let space = Directory::open(&root)?;
        let path = Path::new(file);
        let bytes = serde_json::to_vec_pretty(value).map_err(|e| EngineError::Io(e.to_string()))?;
        let held = space.read(path).ok();
        if held.as_deref() == Some(bytes.as_slice()) {
            return Ok(());
        }
        space.parent_of(path, true)?;
        let base = held.map(|bytes| store::hash(&bytes));
        self.state()
            .store
            .write_proposal(&space, path, &bytes, base.as_deref())?;
        Ok(())
    }

    /// The Mac's settings, with what she changed here that waits for the Mac laid over them, become the phone's own.
    fn keep_mac_spelling(&self, settings: &serde_json::Value) -> Result<(), EngineError> {
        let theirs: SpellingSettings = serde_json::from_value(settings.clone())
            .map_err(|error| EngineError::Invalid(error.to_string()))?;
        let next = self
            .waiting_spelling()
            .into_iter()
            .try_fold(theirs, language::apply_edit)?;
        let mut state = self.state();
        let root = state.root()?.to_path_buf();
        language::replace(&root, &mut state.store, &next)?;
        Ok(())
    }

    /// What she changed of the dictionary and the norm rules on the phone that the Mac has not taken, oldest first.
    fn waiting_spelling(&self) -> Vec<SpellingEdit> {
        self.ai_queue()
            .unwrap_or_default()
            .into_iter()
            .filter(|item| item.state == "waiting")
            .filter_map(|item| match item.call {
                AiCall::Spelling { edits, .. } => Some(edits),
                _ => None,
            })
            .flatten()
            .collect()
    }

    /// The models of the tasks as the Mac last said them (`TaskRoute[]`), or none when the phone has not heard them yet.
    ///
    /// # Errors
    /// When the app was not launched on a space.
    pub fn mac_models(&self) -> Result<Option<serde_json::Value>, EngineError> {
        self.mac_file(MAC_MODELS)
    }

    /// The models each tool offers on the Mac, as it last said (`ModelCatalogue`), or none when it has not.
    ///
    /// # Errors
    /// When the app was not launched on a space.
    pub fn mac_model_list(&self) -> Result<Option<serde_json::Value>, EngineError> {
        self.mac_file(MAC_MODEL_LIST)
    }

    fn mac_file(&self, file: &str) -> Result<Option<serde_json::Value>, EngineError> {
        let space = Directory::open(&self.root()?)?;
        Ok(space
            .read(Path::new(file))
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .filter(|value: &serde_json::Value| !value.is_null()))
    }

    /// A change of hers to the dictionary or the norm rules, made on the phone: kept at once through the store, so the phone's own
    /// spelling follows it, and asked of the Mac. What waits for the Mac is one request holding every change in order; a newer one
    /// takes its place under a new id, so a request the Mac is taking just now is never changed under it.
    ///
    /// # Errors
    /// When the change is not one the desktop makes (a word that is not one word), or the settings or the queue cannot be written.
    pub fn change_spelling(&self, edit: SpellingEdit) -> Result<SpellingSettings, EngineError> {
        let settings = self.spelling_settings(Some(edit.clone()))?;
        let waiting = self
            .ai_queue()?
            .into_iter()
            .find(|item| item.kind == QueuedKind::Spelling && item.state == "waiting");
        let mut edits = match &waiting {
            Some(item) => match &item.call {
                AiCall::Spelling { edits, .. } => edits.clone(),
                _ => Vec::new(),
            },
            None => Vec::new(),
        };
        edits.push(edit);
        let call = AiCall::Spelling {
            id: String::new(),
            edits,
        };
        self.ai_enqueue(call, "")?;
        if let Some(item) = waiting {
            self.ai_dequeue(&item.id, false)?;
        }
        Ok(settings)
    }
}
