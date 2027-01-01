//! The settings of Ajustes that are the Mac's, asked from the phone: «Qué modelo hace cada tarea» and «Ortografía y
//! norma». Each is answered with the very engine functions the desktop's commands call (`agent_models`, `choose_agent_model`,
//! `spelling_settings`).

use crate::engine::Engine;
use crate::language::SpellingEdit;
use crate::phone::ai::{guard, json, refusal, remember, seen};
use crate::phone::host::ai::{AiCall, AiContext, AiReply, ModelChoice};

impl Engine {
    /// Answers a request about a setting of Ajustes that the Mac keeps.
    pub(crate) fn serve_setting(&self, context: &AiContext<'_>, call: AiCall) -> AiReply {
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
        self.waited(async |engine| engine.codex_connected().await) == Some(true)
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
        let codex = self.codex_here();
        let _starting = guard(&self.phone_ai.starting);
        // A request the Mac already carried out is not carried out again: she may have changed it on the Mac since.
        let asked = choice.filter(|_| seen(context.folder, id).is_none());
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
