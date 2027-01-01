//! The phone's AI entry points that are not a chat: «Pulir mi voz» and «Atribuir con la IA», with the decisions on what the
//! attribution proposed. Each is answered with the very engine functions the desktop's commands call (`set_voice_polish`,
//! `attribute_canon`'s run, `confirm_canon_line`, `dismiss_canon_proposal`).

use std::collections::BTreeMap;
use std::sync::{Arc, Condvar, Mutex};

use crate::base::error::EngineError;
use crate::engine::Engine;
use crate::phone::ai::{WATCH, guard, json, refusal, remember, seen};
use crate::phone::host::ai::{AiCall, AiContext, AiReply, LineChoice};
use crate::team::payload::ReviewStage;
use crate::voice;

/// How a canon document's attribution stands on the Mac.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct Attributing {
    version: u64,
    pub(crate) running: bool,
    pub(crate) stage: Option<ReviewStage>,
}

/// The attributions and the closes the Mac runs for phones, by work and document, and the news a phone waits for.
#[derive(Default)]
pub(crate) struct Attributions {
    runs: Mutex<BTreeMap<String, Attributing>>,
    news: Condvar,
}

fn key_of(work_id: &str, document: &str) -> String {
    format!("{work_id}\n{document}")
}

impl Attributions {
    fn change(&self, key: &str, running: bool, stage: Option<ReviewStage>) {
        let mut runs = guard(&self.runs);
        let known = runs.entry(key.to_owned()).or_default();
        *known = Attributing {
            version: known.version + 1,
            running,
            stage: stage.or(known.stage),
        };
        drop(runs);
        self.news.notify_all();
    }

    pub(crate) fn now(&self, key: &str) -> Attributing {
        guard(&self.runs).get(key).copied().unwrap_or_default()
    }

    /// Waits a few seconds while the run goes on and the phone has seen its last news.
    pub(crate) fn wait(&self, work_id: &str, document: &str, seen: u64) {
        let key = key_of(work_id, document);
        let _ = self
            .news
            .wait_timeout_while(guard(&self.runs), WATCH, |runs| {
                runs.get(&key)
                    .is_some_and(|run| run.running && run.version <= seen)
            });
    }
}

impl Engine {
    /// Answers one of the entry points that are not a chat.
    pub(crate) fn serve_entry(&self, context: &AiContext<'_>, call: AiCall) -> AiReply {
        match call {
            AiCall::Polish { id, polish } => self.phone_polish(context, &id, polish),
            AiCall::Attribute {
                id,
                work_id,
                document,
            } => self.phone_attribute(context, &id, &work_id, &document),
            AiCall::Attribution {
                work_id, document, ..
            } => {
                let run = self.phone_ai.attributions.now(&key_of(&work_id, &document));
                self.attribution_reply(&work_id, &document, run)
            }
            AiCall::DecideLine {
                work_id,
                document,
                line,
                action,
            } => self.phone_decide_line(&work_id, &document, &line, action),
            AiCall::RecordTree { id, record } => self.phone_record_tree(context, &id, &record),
            AiCall::Record { id, record } => self.phone_record(context, &id, record),
            AiCall::Close {
                id,
                work_id,
                branch_id,
                step,
            } => self.phone_close(context, &id, (&work_id, &branch_id), step),
            setting @ (AiCall::Models { .. } | AiCall::Spelling { .. }) => {
                self.serve_setting(context, setting)
            }
            _ => AiReply::refused("invalid"),
        }
    }

    fn polish_now(&self) -> Result<bool, EngineError> {
        voice::polish(&self.root()?)
    }

    /// Turns «Pulir mi voz» on or off as the desktop's switch does, once for each request, or says how it is.
    fn phone_polish(&self, context: &AiContext<'_>, id: &str, polish: Option<bool>) -> AiReply {
        let _starting = guard(&self.phone_ai.starting);
        // A request the Mac already carried out is not carried out again: she may have changed it on the Mac since.
        let asked = polish.filter(|_| seen(context.folder, id).is_none());
        let result = match asked {
            Some(next) => self
                .set_voice_polish(next)
                .inspect(|_| remember(context.folder, id, "polish")),
            None => self.polish_now(),
        };
        match result {
            Ok(polish) => self.polish_reply(polish),
            Err(error) => refusal(&error),
        }
    }

    /// The setting with the voice proposals that wait for her, read by the desktop's own `voice`.
    fn polish_reply(&self, polish: bool) -> AiReply {
        let pending = match self.voice().and_then(|view| {
            serde_json::to_value(&view.pending).map_err(|error| EngineError::Io(error.to_string()))
        }) {
            Ok(pending) => pending,
            Err(error) => return refusal(&error),
        };
        AiReply::Polish { polish, pending }
    }

    /// Starts the desktop's attribution of a canon document on the Mac's copy, and answers at once with the document as it is:
    /// the run goes on, and `Attribution` follows it.
    fn phone_attribute(
        &self,
        context: &AiContext<'_>,
        id: &str,
        work_id: &str,
        document: &str,
    ) -> AiReply {
        let _starting = guard(&self.phone_ai.starting);
        let key = key_of(work_id, document);
        if seen(context.folder, id).is_some() {
            return self.attribution_reply(work_id, document, self.phone_ai.attributions.now(&key));
        }
        if let Err(reply) = self.serving(work_id, None, true) {
            return reply;
        }
        let receive = match self.start_attribution(work_id, document) {
            Ok(receive) => receive,
            Err(error) => return self.refusal_here(&error, work_id, None),
        };
        remember(context.folder, id, "canon");
        self.follow_run(&key, receive);
        self.attribution_reply(work_id, document, self.phone_ai.attributions.now(&key))
    }

    /// Keeps how a run a phone asked for stands until it ends.
    pub(crate) fn follow_run(&self, key: &str, receive: std::sync::mpsc::Receiver<ReviewStage>) {
        self.phone_ai.attributions.change(key, true, None);
        let followed = Arc::clone(&self.phone_ai);
        let waits = key.to_owned();
        let spawned = std::thread::Builder::new()
            .name("vivarium-phone-run".to_owned())
            .spawn(move || {
                let stage = receive.recv().unwrap_or(ReviewStage::Error);
                followed.attributions.change(&waits, false, Some(stage));
            });
        if spawned.is_err() {
            // The run goes on; only its end will not be told.
            self.phone_ai
                .attributions
                .change(key, false, Some(ReviewStage::Error));
        }
    }

    /// The document as the Mac reads it, with what the AI proposed beside its lines, and how its attribution stands.
    fn attribution_reply(&self, work_id: &str, document: &str, run: Attributing) -> AiReply {
        let view = match self.canon_document(work_id, document) {
            Ok(view) => view,
            Err(error) => return refusal(&error),
        };
        let stage = match run.stage.map(|stage| json(&stage)).transpose() {
            Ok(stage) => stage,
            Err(reply) => return reply,
        };
        match json(&view) {
            Ok(view) => AiReply::Attribution {
                version: run.version,
                running: run.running,
                stage,
                view,
            },
            Err(reply) => reply,
        }
    }

    /// Carries out her decision on one line with the desktop's own functions.
    fn phone_decide_line(
        &self,
        work_id: &str,
        document: &str,
        line: &str,
        action: LineChoice,
    ) -> AiReply {
        let decided = match action {
            LineChoice::Confirm { speaker, addressee } => self.confirm_canon_line(
                work_id,
                document,
                line,
                speaker.as_deref(),
                addressee.as_deref(),
            ),
            LineChoice::Dismiss => self.dismiss_canon_proposal(work_id, document, line),
        };
        match decided {
            Ok(_) => {
                let run = self.phone_ai.attributions.now(&key_of(work_id, document));
                self.attribution_reply(work_id, document, run)
            }
            Err(error) => refusal(&error),
        }
    }
}
