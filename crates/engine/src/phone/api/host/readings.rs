//! «Que la lea la IA» asked from a paired phone: the Mac makes the readings the desktop makes, over its own copy of the part,
//! and tells the phone how each goes. What they find are comments, which reach the phone with its next sync.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use crate::base::assistants::{Connected, Model};
use crate::base::locks::lock;
use crate::engine::Engine;
use crate::phone::ai::{guard, refusal, remember, seen};
use crate::phone::host::ai::{AiCall, AiContext, AiReply};
use crate::store::Directory;
use crate::team::assistants::Task;
use crate::team::payload::{ReviewProgress, ReviewStage};
use crate::team::review::{ReadingRequest, RunWatch};

/// How many parts the Mac keeps the last readings of.
const KEPT: usize = 24;

/// The readings the Mac makes for phones, by work and part.
#[derive(Default)]
pub(crate) struct Readings {
    parts: Arc<Mutex<BTreeMap<(String, String), Asked>>>,
}

#[derive(Default)]
struct Asked {
    readings: Vec<String>,
    progress: Vec<ReviewProgress>,
}

impl Asked {
    /// Whether the readings asked for are still to end.
    fn under_way(&self) -> bool {
        self.progress.last().is_none_or(|latest| {
            matches!(
                latest.stage,
                ReviewStage::ReadingBranch | ReviewStage::ReadingContext | ReviewStage::Reviewing
            ) || latest.stage == ReviewStage::Done
                && latest.reading != self.readings.last().cloned()
        })
    }

    /// Keeps the latest report of each reading.
    fn heard(&mut self, report: &ReviewProgress) {
        self.progress.retain(|one| one.reading != report.reading);
        self.progress.push(report.clone());
    }
}

impl Engine {
    pub(crate) fn serve_reading(&self, context: &AiContext<'_>, call: AiCall) -> AiReply {
        match call {
            AiCall::SecondReading {
                id,
                work_id,
                claude,
                codex,
                ask,
            } => {
                let connected = Connected { claude, codex };
                self.phone_second_reading(context, &id, &work_id, connected, ask)
            }
            AiCall::Read {
                id,
                work_id,
                branch_id,
                request,
            } => self.phone_read(context, &id, (work_id, branch_id), *request),
            AiCall::Reading { work_id, branch_id } => self.phone_reading(&work_id, &branch_id),
            AiCall::StopReading { work_id, branch_id } => {
                self.phone_stop_reading(work_id, branch_id)
            }
            _ => AiReply::refused("bad"),
        }
    }

    fn phone_read(
        &self,
        context: &AiContext<'_>,
        id: &str,
        part: (String, String),
        mut request: ReadingRequest,
    ) -> AiReply {
        let _starting = guard(&self.phone_ai.starting);
        let started = |repeated| AiReply::Started {
            conversation_id: "reading".to_owned(),
            repeated,
        };
        if seen(context.folder, id).is_some() {
            return started(true);
        }
        let (work_id, branch_id) = part.clone();
        if let Err(reply) = self.serving(&work_id, Some(&branch_id), true) {
            return reply;
        }
        if let Some(selection) = &mut request.selection
            && let Err(error) = self.found_here(selection)
        {
            return self.refusal_here(&error, &work_id, Some(&branch_id));
        }
        let watch = self.follow_reading(part, request.readings.clone());
        match self.start_readings_watched(work_id.clone(), branch_id.clone(), request, Some(watch))
        {
            Ok(()) => {
                remember(context.folder, id, "reading");
                started(false)
            }
            Err(error) => {
                lock(&self.phone_ai.readings.parts).remove(&(work_id.clone(), branch_id.clone()));
                self.refusal_here(&error, &work_id, Some(&branch_id))
            }
        }
    }

    /// Begins the record of what a part was asked to have read, and returns what writes each report in it.
    fn follow_reading(&self, part: (String, String), readings: Vec<String>) -> RunWatch {
        let parts = Arc::clone(&self.phone_ai.readings.parts);
        {
            let mut kept = lock(&parts);
            while kept.len() >= KEPT {
                kept.pop_first();
            }
            kept.insert(
                part.clone(),
                Asked {
                    readings,
                    progress: Vec::new(),
                },
            );
        }
        Arc::new(move |report| {
            if let Some(asked) = lock(&parts).get_mut(&part) {
                asked.heard(report);
            }
        })
    }

    fn phone_reading(&self, work_id: &str, branch_id: &str) -> AiReply {
        let last = match self.last_reading_of_file(work_id, branch_id) {
            Ok(last) => last,
            Err(error) => return refusal(&error),
        };
        let active = lock(&self.server).runs.active();
        let parts = lock(&self.phone_ai.readings.parts);
        let asked = parts.get(&(work_id.to_owned(), branch_id.to_owned()));
        let writers = self.writers_of(work_id);
        let value = |made: Result<serde_json::Value, serde_json::Error>| made.unwrap_or_default();
        AiReply::Reading {
            running: active && asked.is_some_and(Asked::under_way),
            asked: asked.map(|one| one.readings.clone()).unwrap_or_default(),
            progress: value(serde_json::to_value(
                asked.map(|one| one.progress.as_slice()).unwrap_or_default(),
            )),
            last: value(serde_json::to_value(last)),
            writers: value(serde_json::to_value(writers)),
        }
    }

    /// The models that draft and chat in a work.
    fn writers_of(&self, work_id: &str) -> Vec<Model> {
        let work = self
            .work(work_id)
            .ok()
            .and_then(|work| Directory::open(&work).ok());
        let Some(work) = work else {
            return Vec::new();
        };
        [Task::Draft, Task::Chat]
            .into_iter()
            .filter_map(|task| self.model_for_work(task, &work).ok())
            .collect()
    }

    /// Stops the readings the phone asked for, and no other run.
    fn phone_stop_reading(&self, work_id: String, branch_id: String) -> AiReply {
        let ours = lock(&self.phone_ai.readings.parts)
            .get(&(work_id, branch_id))
            .is_some_and(Asked::under_way);
        if ours {
            self.cancel_review();
        }
        AiReply::Stopped
    }
}
