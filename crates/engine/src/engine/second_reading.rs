//! The independent second reading: offered before a part is approved and after an AI draft is accepted,
//! run in a fresh context by the other model when it is connected, and written to the part's history.

use std::path::Path;
use std::sync::Arc;

use serde_json::{Map, Value};

use super::{AgentRequest, Engine, lock};
use crate::ai;
use crate::error::EngineError;
use crate::payload::ReviewStage;
use crate::second_reading::{
    SecondReadingSkip, SecondReadingState, SecondReadingTrigger, choose_reader, model_id, record_of,
};
use crate::settings::{Model, Task};
use crate::store::{self, Action, Decision, Directory};

const SETTING: &str = "secondReading";
const LOG: &str = ".vivarium/decisions.jsonl";

/// What a line of the log says about a reading.
struct Entry<'a> {
    outcome: &'static str,
    trigger: SecondReadingTrigger,
    reader: Option<Model>,
    writer: Option<Model>,
    same_model: bool,
    comments: u32,
    reason: Option<SecondReadingSkip>,
    revision: &'a str,
}

/// A reading that has started: what it is about and who is reading.
struct Reading {
    work: Directory,
    branch: String,
    revision: String,
    trigger: SecondReadingTrigger,
    reader: Model,
    writer: Option<Model>,
    same_model: bool,
}

impl Engine {
    /// «Segunda lectura antes de aprobar»: whether the app runs the reading by itself (on by default),
    /// or changes it. The author can still ask for a reading with it off.
    ///
    /// # Errors
    /// When the app was not launched on a space, or its settings cannot be read or written.
    pub fn second_reading_setting(&self, next: Option<bool>) -> Result<bool, EngineError> {
        let mut state = lock(&self.state);
        let root = state.root()?.to_path_buf();
        let (_lock, mut file) = store::review::space_settings(&root)?;
        let mut data = file.decode::<Map<String, Value>>()?.unwrap_or_default();
        if let Some(next) = next {
            if data.get(SETTING).and_then(Value::as_bool) != Some(next) {
                data.insert(SETTING.to_owned(), Value::Bool(next));
                file.save(&mut state.store, &data)?;
            }
            return Ok(next);
        }
        Ok(data.get(SETTING).and_then(Value::as_bool).unwrap_or(true))
    }

    /// What the open part offers before it is approved: whether the reading is on, which model would
    /// read it, who wrote its accepted draft, and what the log says of it since its text last changed.
    ///
    /// # Errors
    /// When the branch is not the open one, or the setting cannot be read.
    pub fn second_reading_state(
        &self,
        work_id: &str,
        branch_id: &str,
        connected: (bool, bool),
    ) -> Result<SecondReadingState, EngineError> {
        let enabled = self.second_reading_setting(None)?;
        let (work, revision) = self.reading_target(work_id, branch_id)?;
        let writer = super::drafts::accepted_writer(&work, branch_id);
        let review = self.model_for_work(Task::Review, &work)?;
        let reader = choose_reader(writer, connected, review);
        let log = read_log(&work);
        Ok(SecondReadingState {
            enabled,
            reader: reader.map(|(model, _)| model),
            writer,
            same_model: reader.is_some_and(|(_, same)| same),
            record: record_of(&log, branch_id, &revision),
        })
    }

    /// Starts the second reading of the open part: a review with every lens of the work, by the model
    /// `second_reading_state` names, in a fresh context. Its findings are comments; when it ends, the
    /// part's history says it ran. With no model connected nothing starts and the history says so.
    ///
    /// # Errors
    /// When the branch is not the open one, another run is active, or the worker cannot start.
    pub fn start_second_reading(
        &self,
        work_id: &str,
        branch_id: &str,
        trigger: SecondReadingTrigger,
        connected: (bool, bool),
    ) -> Result<SecondReadingState, EngineError> {
        let (work, revision) = self.reading_target(work_id, branch_id)?;
        let writer = super::drafts::accepted_writer(&work, branch_id);
        let review = self.model_for_work(Task::Review, &work)?;
        let Some((reader, same_model)) = choose_reader(writer, connected, review) else {
            self.record_reading(
                &work,
                branch_id,
                &Entry {
                    outcome: "skipped",
                    trigger,
                    reader: None,
                    writer,
                    same_model: false,
                    comments: 0,
                    reason: Some(SecondReadingSkip::NoModel),
                    revision: &revision,
                },
            )?;
            return self.second_reading_state(work_id, branch_id, connected);
        };
        let lenses: Vec<String> = self
            .work_review_lenses(&work)
            .iter()
            .filter(|criterion| !criterion.lens.at_check)
            .map(|criterion| criterion.lens.id.clone())
            .collect();
        let reading = Reading {
            work,
            branch: branch_id.to_owned(),
            revision,
            trigger,
            reader,
            writer,
            same_model,
        };
        let done = self.recorder(reading);
        self.start_agent(
            work_id.to_owned(),
            branch_id.to_owned(),
            AgentRequest {
                lenses,
                model: Some(reader),
                second_reading: Some(ai::review::SecondReading { done }),
                ..AgentRequest::default()
            },
        )?;
        self.second_reading_state(work_id, branch_id, connected)
    }

    /// What the app does when the reading ends: it writes to the part's history that it ran, or why it did not.
    fn recorder(&self, reading: Reading) -> ai::review::SecondReadingDone {
        let state = Arc::downgrade(&self.state);
        let now = self.now.clone();
        Arc::new(move |stage, comments| {
            let Some(state) = state.upgrade() else {
                return;
            };
            let (outcome, reason) = match stage {
                ReviewStage::Done => ("ran", None),
                ReviewStage::Cancelled => ("skipped", Some(SecondReadingSkip::Declined)),
                _ => ("skipped", Some(SecondReadingSkip::Failed)),
            };
            let mut state = lock(&state);
            let Ok(_files) = store::review::lock_at(&reading.work) else {
                return;
            };
            let date = now();
            let _ = state.store.append_decision(
                reading.work.path(),
                &Decision {
                    date: date.get(..10).unwrap_or(&date),
                    branch: &reading.branch,
                    action: action(&Entry {
                        outcome,
                        trigger: reading.trigger,
                        reader: Some(reading.reader),
                        writer: reading.writer,
                        same_model: reading.same_model,
                        comments,
                        reason,
                        revision: &reading.revision,
                    }),
                },
            );
        })
    }

    /// Writes to the part's history that the author went on without the second reading, and why. A
    /// text that already has a reading in the history is left as it is.
    ///
    /// # Errors
    /// When the branch is not the open one or the decision log cannot be written.
    pub fn skip_second_reading(
        &self,
        work_id: &str,
        branch_id: &str,
        reason: SecondReadingSkip,
        trigger: SecondReadingTrigger,
    ) -> Result<(), EngineError> {
        let (work, revision) = self.reading_target(work_id, branch_id)?;
        if record_of(&read_log(&work), branch_id, &revision).is_some() {
            return Ok(());
        }
        let writer = super::drafts::accepted_writer(&work, branch_id);
        self.record_reading(
            &work,
            branch_id,
            &Entry {
                outcome: "skipped",
                trigger,
                reader: None,
                writer,
                same_model: false,
                comments: 0,
                reason: Some(reason),
                revision: &revision,
            },
        )
    }

    /// The folder of the open work and the revision of the open part, when `branch_id` is it.
    fn reading_target(
        &self,
        work_id: &str,
        branch_id: &str,
    ) -> Result<(Directory, String), EngineError> {
        let server = lock(&self.server);
        let work = server
            .vivarium
            .as_ref()
            .filter(|_| server.work_id.as_deref() == Some(work_id))
            .map(|vivarium| vivarium.directory().clone())
            .ok_or_else(|| EngineError::NotFound(work_id.to_owned()))?;
        let state = lock(&self.state);
        let revision = state
            .open
            .as_ref()
            .filter(|open| {
                open.work_id == work_id && open.branch_id == branch_id && open.publishable
            })
            .map(|open| open.hash.clone())
            .ok_or_else(|| EngineError::NotFound(branch_id.to_owned()))?;
        Ok((work, revision))
    }

    fn record_reading(
        &self,
        work: &Directory,
        branch: &str,
        entry: &Entry<'_>,
    ) -> Result<(), EngineError> {
        let mut state = lock(&self.state);
        let _files = store::review::lock_at(work)?;
        let date = (self.now)();
        state
            .store
            .append_decision(
                work.path(),
                &Decision {
                    date: date.get(..10).unwrap_or(&date),
                    branch,
                    action: action(entry),
                },
            )
            .map_err(|error| EngineError::SaveFailed(error.to_string()))
    }
}

fn action<'a>(entry: &Entry<'a>) -> Action<'a> {
    Action::SecondReading {
        outcome: entry.outcome,
        trigger: entry.trigger.id(),
        reader: entry.reader.map(model_id),
        writer: entry.writer.map(model_id),
        same_model: entry.same_model,
        comments: entry.comments,
        reason: entry.reason.map(SecondReadingSkip::id),
        revision: entry.revision,
    }
}

fn read_log(work: &Directory) -> String {
    work.read(Path::new(LOG))
        .ok()
        .and_then(|bytes| String::from_utf8(bytes).ok())
        .unwrap_or_default()
}
