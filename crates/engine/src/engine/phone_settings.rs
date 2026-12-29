//! The settings of Ajustes that are the Mac's, asked from the phone: «Qué modelo hace cada tarea» and «Ortografía y norma». The Mac's
//! half answers each with the very engine functions the desktop's commands call (`agent_models`, `choose_agent_model`,
//! `spelling_settings`); the phone's half keeps what the answer says, since no sync carries it.
//!
//! Both live in the Mac's own files of the author space (`.vivarium/agent/settings.json` and `.vivarium/space.json`), which do not
//! travel. The models of the tasks are shown on the phone as the Mac last said them, kept in `.vivarium/phone/mac-models.json`, and a
//! choice waits in the queue for the Mac. Her own dictionary and the norm rules also decide what the phone's own spelling marks, so the
//! phone keeps the Mac's answer in its own `.vivarium/space.json` through the store, with what she changed on the phone and the Mac
//! has not taken yet laid over it. A change of hers is made on the phone at once (her spelling follows it) and waits, as one request,
//! for the Mac. Every change of the dictionary says what the list becomes, so carrying one out twice changes nothing.

use std::path::Path;

use super::phone_ai::{QueuedKind, guard, json, refusal, remember, seen};
use super::{Engine, lock};
use crate::error::EngineError;
use crate::language::{self, SpellingEdit, SpellingSettings};
use crate::mac_ai::{AiCall, AiContext, AiReply, ModelChoice};
use crate::store::{self, Directory};

/// What the phone last heard from the Mac about the models of the tasks: the Mac's `TaskRoute[]`, as it answered.
const MAC_MODELS: &str = ".vivarium/phone/mac-models.json";
/// And the models each tool offers on the Mac (`ModelCatalogue`), or null when it did not say.
const MAC_MODEL_LIST: &str = ".vivarium/phone/mac-model-list.json";

// ---------------------------------------------------------------------------------------------------------------------
// The Mac
// ---------------------------------------------------------------------------------------------------------------------

impl Engine {
    /// Answers a request about a setting of Ajustes that the Mac keeps.
    pub(super) fn serve_setting(&self, context: &AiContext<'_>, call: AiCall) -> AiReply {
        match call {
            AiCall::Models { id, choice } => self.phone_models(context, &id, choice),
            AiCall::Spelling { id, edits } => self.phone_spelling(context, &id, edits),
            _ => AiReply::refused("invalid"),
        }
    }

    /// Asks one of the engine's questions that waits for a tool. The hub answers on a thread of its own
    /// runtime's pool; the question gets a runtime of its own, as the app's command has.
    fn waited<F>(&self, ask: impl FnOnce(Engine) -> F + Send) -> Option<F::Output>
    where
        F: Future,
        F::Output: Send,
    {
        let engine = self.clone();
        std::thread::scope(|scope| {
            scope
                .spawn(move || {
                    let runtime = tokio::runtime::Builder::new_current_thread()
                        .enable_all()
                        .build()
                        .ok()?;
                    Some(runtime.block_on(ask(engine)))
                })
                .join()
        })
        .ok()
        .flatten()
    }

    /// Whether Codex is connected on this Mac, as its own Ajustes asks: the routes and the choices depend on it.
    fn codex_here(&self) -> bool {
        let status = self.waited(async |engine| engine.codex_connection(false).await);
        status == Some(crate::CodexStatus::Connected)
    }

    /// Changes the model or the effort of a task as the desktop's Ajustes does, once for each request, or says how they are.
    fn phone_models(
        &self,
        context: &AiContext<'_>,
        id: &str,
        choice: Option<ModelChoice>,
    ) -> AiReply {
        // Asked before the lock: a tool that does not answer must not hold the other requests.
        let catalogue = self.waited(async |engine| engine.model_catalogue().await);
        let catalogue = serde_json::to_value(catalogue).unwrap_or_default();
        let _starting = guard(&self.phone_ai.starting);
        // A request the Mac already carried out is not carried out again: she may have changed it on the Mac since.
        let asked = choice.filter(|_| seen(context.folder, id).is_none());
        let codex = self.codex_here();
        let result = match asked {
            Some(choice) => self
                .choose_agent_model(choice.task, choice.model, choice.effort, codex)
                .inspect(|_| remember(context.folder, id, "models")),
            None => self.agent_models(codex),
        };
        match result.map(|routes| json(&routes)) {
            Ok(Ok(routes)) => AiReply::Models { routes, catalogue },
            Ok(Err(reply)) => reply,
            Err(error) => refusal(&error),
        }
    }

    /// Makes her changes to the dictionary and the norm rules in order, as the desktop's Ajustes does, and says how they are.
    fn phone_spelling(
        &self,
        context: &AiContext<'_>,
        id: &str,
        edits: Vec<SpellingEdit>,
    ) -> AiReply {
        let _starting = guard(&self.phone_ai.starting);
        let asked = if seen(context.folder, id).is_some() {
            Vec::new()
        } else {
            edits
        };
        let changed = !asked.is_empty();
        let mut result = self.spelling_settings(None);
        for edit in asked {
            result = self.spelling_settings(Some(edit));
            if result.is_err() {
                break;
            }
        }
        if changed && result.is_ok() {
            remember(context.folder, id, "spelling");
        }
        match result.map(|settings| json(&settings)) {
            Ok(Ok(settings)) => AiReply::Spelling { settings },
            Ok(Err(reply)) => reply,
            Err(error) => refusal(&error),
        }
    }
}

// ---------------------------------------------------------------------------------------------------------------------
// The phone
// ---------------------------------------------------------------------------------------------------------------------

impl Engine {
    /// Keeps what an answer of the Mac says of a setting that no sync carries. Only the phone keeps it.
    pub(super) fn keep_setting_from_mac(&self, reply: &AiReply) {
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
        lock(&self.state)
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
        let mut state = lock(&self.state);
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
