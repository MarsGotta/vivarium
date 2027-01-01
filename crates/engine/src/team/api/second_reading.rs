//! The independent second reading: made before a part is approved and after an AI draft is accepted, in a fresh
//! context by the other model when it is connected, and written to the part's history. It is the kit's readings one
//! after another, and it leaves comments and nothing else.

use std::path::Path;
use std::sync::Arc;

use vivarium_core::Document;

use crate::base::assistants::{Connected, Model};
use crate::base::error::EngineError;
use crate::base::locks::lock;
use crate::base::trouble_log::Heeded;
use crate::engine::{Engine, State, lock_state};
use crate::store::{self, Action, Decision, Directory, read_setting, write_setting};
use crate::team::api::drafts::accepted_passage;
use crate::team::api::readings::kind_of;
use crate::team::api::runs::RunRequest;
use crate::team::assistants::Task;
use crate::team::payload::ReviewSelection;
use crate::team::review::{
    Asked, HeldReading, SecondReading, SecondReadingDone, SecondReadingRequest, SecondReadingRun,
    SecondReadingSkip, SecondReadingState, SecondReadingTrigger, TakenText, choose_reader,
    lenses_of, marks_of, model_id, readings_changed as changed, record_of,
};
use crate::tree;
use crate::writing::comments::prose_revision;

const SETTING: &str = "secondReading";

/// What a line of the log says about a reading.
struct Entry<'a> {
    trigger: SecondReadingTrigger,
    writer: Option<Model>,
    /// None when it was not made at all.
    reader: Option<Model>,
    comments: u32,
    /// Why there is none, or none when it ran.
    reason: Option<SecondReadingSkip>,
    revision: &'a str,
}

/// The open part, as a reading takes it.
struct Target {
    pub(crate) work: Directory,
    /// The revision of the whole file.
    pub(crate) file: String,
    document: Arc<Document>,
}

impl Target {
    /// The revision of the prose: a day or a state in the front matter is not another text.
    fn prose(&self) -> String {
        prose_revision(self.document.body())
    }
}

impl Engine {
    /// «Segunda lectura antes de aprobar»: whether another model reads before a part is approved, or changes it. Until the author
    /// chooses, it is on when two models are connected.
    ///
    /// # Errors
    /// When the app was not launched on a space, or its settings cannot be read or written.
    pub fn second_reading_setting(
        &self,
        next: Option<bool>,
        Connected { claude, codex }: Connected,
    ) -> Result<bool, EngineError> {
        let mut state = self.state();
        let root = state.root()?.to_path_buf();
        let Some(next) = next else {
            let kept = read_setting(&root, SETTING)?;
            return Ok(kept.unwrap_or(claude && codex));
        };
        write_setting(&root, &mut state.store, SETTING, Some(&next))?;
        Ok(next)
    }

    /// What a part offers before it is approved: whether the reading is on, which model would read it, who
    /// wrote its accepted draft, and what the log says of it since its text last changed.
    ///
    /// # Errors
    /// When the work is not there, or the part or the setting cannot be read.
    pub fn second_reading_state(
        &self,
        work_id: &str,
        branch_id: &str,
        connected: Connected,
    ) -> Result<SecondReadingState, EngineError> {
        let enabled = self.second_reading_setting(None, connected)?;
        let (work, document) = part_text(&self.state(), work_id, branch_id)?;
        let writer = crate::team::api::drafts::accepted_writer(&work, branch_id);
        let review = self.model_for_work(Task::Review, &work)?;
        let reader = choose_reader(writer, connected, review);
        Ok(SecondReadingState {
            enabled,
            connected: [
                (Model::Claude, connected.claude),
                (Model::Codex, connected.codex),
            ]
            .into_iter()
            .filter_map(|(model, is)| is.then_some(model))
            .collect(),
            reader: reader.map(|(model, _)| model),
            writer,
            same_model: reader.is_some_and(|(_, same)| same),
            record: record_of(
                &tree::decision_journal(&work),
                branch_id,
                &prose_revision(document.body()),
            ),
        })
    }

    /// The second reading of a part under way, or the last one since the app opened, with how much of the text is another now.
    ///
    /// # Errors
    /// When the work is not there, or the part cannot be read.
    pub fn second_reading_run(
        &self,
        work_id: &str,
        branch_id: &str,
    ) -> Result<Option<SecondReadingRun>, EngineError> {
        let state = self.state();
        let key = (work_id.to_owned(), branch_id.to_owned());
        let Some(held) = state.second_readings.get(&key) else {
            return Ok(None);
        };
        let now = marks_of(&part_text(&state, work_id, branch_id)?.1);
        Ok(Some(held.view(changed(&held.text.marks, &now))))
    }

    /// Starts the second reading of the open part, or of what she has just accepted into it: the kit's readings one after
    /// another, by the model asked for or the one `second_reading_state` names, in a fresh context. What it finds are comments;
    /// when it ends, the part's history says it ran. With no model connected nothing starts and the history says so.
    ///
    /// # Errors
    /// When the branch is not the open one, another run is active, or the worker cannot start.
    pub fn start_second_reading(
        &self,
        work_id: &str,
        branch_id: &str,
        request: SecondReadingRequest,
        connected: Connected,
    ) -> Result<SecondReadingState, EngineError> {
        let target = self.reading_target(work_id, branch_id)?;
        let writer = crate::team::api::drafts::accepted_writer(&target.work, branch_id);
        let review = self.model_for_work(Task::Review, &target.work)?;
        let reader = request
            .model
            .or_else(|| choose_reader(writer, connected, review).map(|(model, _)| model));
        let Some(reader) = reader else {
            self.record_none(
                &target,
                branch_id,
                (request.trigger, writer),
                SecondReadingSkip::NoModel,
            )?;
            return self.second_reading_state(work_id, branch_id, connected);
        };
        let asked = Asked {
            trigger: request.trigger,
            reader,
            writer,
            alone: connected.claude != connected.codex,
        };
        self.read_again(&target, (work_id, branch_id), asked)?;
        self.second_reading_state(work_id, branch_id, connected)
    }

    /// Holds the reading and starts its runs. One that cannot start leaves the last one as it was.
    fn read_again(
        &self,
        target: &Target,
        (work_id, branch_id): (&str, &str),
        asked: Asked,
    ) -> Result<(), EngineError> {
        let passage = (asked.trigger == SecondReadingTrigger::DraftAccepted)
            .then(|| accepted_passage(&target.work, branch_id, &target.document))
            .flatten();
        let text = TakenText {
            revision: target.prose(),
            marks: marks_of(&target.document),
            at: (self.now)(),
            passage: passage.is_some(),
        };
        let readings = self.work_readings(target.work.path());
        let ids = readings.iter().map(|reading| reading.id.clone()).collect();
        let key = (work_id.to_owned(), branch_id.to_owned());
        let (before, held) = {
            let mut state = self.state();
            let before = state.second_readings.remove(&key);
            let held = HeldReading::after(before.as_ref(), asked, text, ids);
            state.second_readings.insert(key.clone(), held.clone());
            (before, held)
        };
        let done = self.recorder(target.work.clone(), key.clone(), held.serial);
        let selection = passage.map(|ranges| ReviewSelection {
            revision: target.file.clone(),
            ranges,
        });
        let requests = self
            .runs_of(target, &held)
            .into_iter()
            .map(|request| RunRequest {
                selection: selection.clone(),
                model: Some(asked.reader),
                second_reading: Some(SecondReading {
                    trigger: asked.trigger,
                    done: done.clone(),
                }),
                ..request
            })
            .collect();
        let started = self.start_agent(work_id.to_owned(), branch_id.to_owned(), requests);
        if started.is_err() {
            let mut state = self.state();
            state.second_readings.remove(&key);
            state
                .second_readings
                .extend(before.map(|before| (key, before)));
        }
        started
    }

    /// The runs a reading is made of: the kit's readings still to be made, or every lens at once for a kit with none.
    fn runs_of(&self, target: &Target, held: &HeldReading) -> Vec<RunRequest> {
        let work = target.work.path();
        let runs: Vec<RunRequest> = self
            .work_readings(work)
            .into_iter()
            .filter(|reading| held.left().contains(&reading.id))
            .map(|reading| RunRequest {
                kind: kind_of(work, &reading),
                lenses: reading.lenses,
                reading: Some(reading.id),
                ..RunRequest::default()
            })
            .collect();
        if !runs.is_empty() {
            return runs;
        }
        let lenses = lenses_of(work)
            .into_iter()
            .filter(|criterion| !criterion.lens.at_check)
            .map(|criterion| criterion.lens.id)
            .collect();
        vec![RunRequest {
            lenses,
            ..RunRequest::default()
        }]
    }

    /// What the app does when each of its readings ends: once the last one has, or one could not, the part's history says that it
    /// ran, or why it did not.
    fn recorder(&self, work: Directory, key: (String, String), serial: u64) -> SecondReadingDone {
        let state = Arc::downgrade(&self.state);
        let now = self.now.clone();
        Arc::new(move |end| {
            let Some(state) = state.upgrade() else {
                return;
            };
            let mut state = lock_state(&state);
            let State {
                second_readings,
                store,
                ..
            } = &mut *state;
            let Some(held) = second_readings
                .get_mut(&key)
                .filter(|held| held.serial == serial)
            else {
                return;
            };
            if !held.took(end) {
                return;
            }
            let Ok(_files) = store::review::lock_at(&work) else {
                return;
            };
            let (reason, comments) = held.outcome();
            let date = now();
            store
                .append_decision(
                    work.path(),
                    &Decision {
                        date: date.get(..10).unwrap_or(&date),
                        branch: &key.1,
                        action: action(&Entry {
                            trigger: held.asked.trigger,
                            writer: held.asked.writer,
                            reader: Some(held.asked.reader),
                            comments,
                            reason,
                            revision: &held.text.revision,
                        }),
                    },
                )
                .noted("decisions", "not-written");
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
        let target = self.reading_target(work_id, branch_id)?;
        if record_of(
            &tree::decision_journal(&target.work),
            branch_id,
            &target.prose(),
        )
        .is_some()
        {
            return Ok(());
        }
        let writer = crate::team::api::drafts::accepted_writer(&target.work, branch_id);
        self.record_none(&target, branch_id, (trigger, writer), reason)
    }

    /// Writes what a phone says: that the author went on without the second reading of a part, unless its history already has one
    /// for the text the part holds.
    pub(crate) fn record_unread(
        &self,
        work_id: &str,
        branch_id: &str,
        (reason, trigger): (SecondReadingSkip, SecondReadingTrigger),
    ) -> Result<(), EngineError> {
        let (work, document) = part_text(&self.state(), work_id, branch_id)?;
        let target = Target {
            work,
            file: String::new(),
            document,
        };
        if record_of(
            &tree::decision_journal(&target.work),
            branch_id,
            &target.prose(),
        )
        .is_some()
        {
            return Ok(());
        }
        let writer = crate::team::api::drafts::accepted_writer(&target.work, branch_id);
        self.record_none(&target, branch_id, (trigger, writer), reason)
    }

    /// The open work and the open part, when `branch_id` is it.
    fn reading_target(&self, work_id: &str, branch_id: &str) -> Result<Target, EngineError> {
        let server = lock(&self.server);
        let work = server
            .vivarium
            .as_ref()
            .filter(|_| server.work_id.as_deref() == Some(work_id))
            .map(|vivarium| vivarium.directory().clone())
            .ok_or_else(|| EngineError::NotFound(work_id.to_owned()))?;
        let state = self.state();
        let open = state.opened(work_id, branch_id).ok();
        open.filter(|open| open.publishable())
            .map(|open| Target {
                work,
                file: open.hash().to_owned(),
                document: open.document().clone(),
            })
            .ok_or_else(|| EngineError::NotFound(branch_id.to_owned()))
    }

    /// Writes that a text went on with no reading at all, and why.
    fn record_none(
        &self,
        target: &Target,
        branch: &str,
        (trigger, writer): (SecondReadingTrigger, Option<Model>),
        reason: SecondReadingSkip,
    ) -> Result<(), EngineError> {
        let mut state = self.state();
        let _files = store::review::lock_at(&target.work)?;
        let date = (self.now)();
        let entry = Entry {
            trigger,
            writer,
            reader: None,
            comments: 0,
            reason: Some(reason),
            revision: &target.prose(),
        };
        state
            .store
            .append_decision(
                target.work.path(),
                &Decision {
                    date: date.get(..10).unwrap_or(&date),
                    branch,
                    action: action(&entry),
                },
            )
            .map_err(|error| EngineError::SaveFailed(error.to_string()))
    }
}

/// A part's text and the work it is in: the text the editor holds when it is the open part, else its file's.
fn part_text(
    state: &State,
    work_id: &str,
    branch_id: &str,
) -> Result<(Directory, Arc<Document>), EngineError> {
    let work = Directory::open(&state.work(work_id)?)?;
    if let Ok(open) = state.opened(work_id, branch_id) {
        return Ok((work, open.document().clone()));
    }
    let source = String::from_utf8(work.read(Path::new(branch_id))?)
        .map_err(|_| EngineError::Invalid("the file is not UTF-8 text".to_owned()))?;
    let verse = tree::is_verse(work.path(), branch_id);
    Ok((work, Arc::new(Document::parse_as(source, verse))))
}

fn action<'a>(entry: &Entry<'a>) -> Action<'a> {
    Action::SecondReading {
        outcome: if entry.reason.is_none() {
            "ran"
        } else {
            "skipped"
        },
        trigger: entry.trigger.id(),
        reader: entry.reader.map(model_id),
        writer: entry.writer.map(model_id),
        same_model: entry.reader.is_some() && entry.reader == entry.writer,
        comments: entry.comments,
        reason: entry.reason.map(SecondReadingSkip::id),
        revision: entry.revision,
    }
}
