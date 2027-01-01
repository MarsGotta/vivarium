//! «Que la lea la IA» (P8): the readings the author asks for, each a group of the kit's lenses under one
//! name. The kit says which there are; the engine makes the ones she marked one after another, and writes to the
//! part's history when a whole part was read and what it held then, so that «desde entonces has cambiado 2 párrafos»
//! can be told.

use std::path::Path;
use std::sync::Arc;

use vivarium_core::{Document, Kit};

use crate::base::error::EngineError;
use crate::base::trouble_log::Heeded;
use crate::engine::{Engine, lock_state};
use crate::kit::files::KitFiles;
use crate::kit::payload::{ReviewLens, ReviewReading};
use crate::phone::rounds;
use crate::store::{self, Action, Decision, Directory, read_setting, write_setting};
use crate::team::api::runs::{RunKind, RunRequest};
use crate::team::payload::ReviewStage;
use crate::team::review::{
    self, LastReading, ReadingRequest, RunJournal, RunWatch, SETTING, last_of, lenses_of, marks_of,
};
use crate::tree;

/// «otros temas», «otras secciones»: the other texts of the work, in the words of its levels.
fn other_units(kit: &Kit) -> String {
    match kit.publishable_type() {
        Some(kind) if kind.gender == vivarium_core::Gender::Feminine => {
            format!("otras {}", kind.plural)
        }
        Some(kind) => format!("otros {}", kind.plural),
        None => "otros textos".to_owned(),
    }
}

impl Engine {
    /// The readings this work offers: its kit's, each with the lenses that apply now. The lens that
    /// polishes the voice counts only while «Pulir mi voz» is on.
    pub(crate) fn work_readings(&self, work: &Path) -> Vec<ReviewReading> {
        let lenses = lenses_of(work);
        let offered = |id: &String| lenses.iter().any(|criterion| criterion.lens.id == *id);
        let files = KitFiles::new(work);
        let others = other_units(&self.kit_in(&files));
        files
            .data()
            .map(|data| data.readings.clone())
            .unwrap_or_default()
            .into_iter()
            .map(|mut reading| {
                reading.about = reading.about.replace("{others}", &others);
                reading.lenses.retain(offered);
                reading.labels = lenses
                    .iter()
                    .filter(|criterion| reading.lenses.contains(&criterion.lens.id))
                    .flat_map(|criterion| criterion.labels.iter().copied())
                    .fold(Vec::new(), |mut labels, label| {
                        if !labels.contains(&label) {
                            labels.push(label);
                        }
                        labels
                    });
                reading
            })
            .filter(|reading| !reading.lenses.is_empty())
            .collect()
    }

    /// Starts the readings of the open part, or of a passage of it, one after another over the text it has
    /// now: what she writes meanwhile waits for the next time. Progress and comments arrive through the event
    /// channel; the first reading that does not end well is the last. `named_can_answer` is what
    /// [`Engine::named_can_answer`] said of the request's model: she is told before anything starts.
    ///
    /// # Errors
    /// When the model named is away, the kit has no such reading, the text is no longer the one the author
    /// sees, another run is active or the worker cannot start.
    pub fn start_readings(
        &self,
        work_id: String,
        branch_id: String,
        request: ReadingRequest,
        named_can_answer: bool,
    ) -> Result<(), EngineError> {
        if !named_can_answer {
            return Err(EngineError::Invalid("Codex is not connected".to_owned()));
        }
        self.start_readings_watched(work_id, branch_id, request, None)
    }

    /// The same readings, with `watch` told how each goes besides the window.
    pub(crate) fn start_readings_watched(
        &self,
        work_id: String,
        branch_id: String,
        request: ReadingRequest,
        watch: Option<RunWatch>,
    ) -> Result<(), EngineError> {
        let work = self.work(&work_id)?;
        let offered = self.work_readings(&work);
        let requests = request
            .readings
            .iter()
            .enumerate()
            .map(|(at, id)| {
                let reading = offered
                    .iter()
                    .find(|reading| reading.id == *id)
                    .filter(|_| !request.readings[..at].contains(id))
                    .ok_or_else(|| {
                        EngineError::Invalid("the work has no such reading".to_owned())
                    })?;
                Ok(RunRequest {
                    lenses: reading.lenses.clone(),
                    reading: Some(reading.id.clone()),
                    revision: Some(request.revision.clone()),
                    selection: request.selection.clone(),
                    model: request.model,
                    // Only the reading that stopped had left comments of its own.
                    resumed: at == 0 && request.model.is_some(),
                    kind: kind_of(&work, reading),
                    second_reading: None,
                    watch: watch.clone(),
                })
            })
            .collect::<Result<Vec<_>, EngineError>>()?;
        self.start_agent(work_id, branch_id, requests)
    }

    /// The readings the author last chose, or changes them; none until the first choice.
    ///
    /// # Errors
    /// When the app was not launched on a space, or its settings cannot be read or written.
    pub fn reading_choice(
        &self,
        next: Option<Vec<String>>,
    ) -> Result<Option<Vec<String>>, EngineError> {
        let mut state = self.state();
        let root = state.root()?.to_path_buf();
        let Some(next) = next else {
            return Ok(read_setting(&root, SETTING)?);
        };
        write_setting(&root, &mut state.store, SETTING, Some(&next))?;
        Ok(Some(next))
    }

    /// When the open part was last read whole, by which readings, and how much of it is another text
    /// now. None when it never was.
    ///
    /// # Errors
    /// When the branch is not the open one.
    pub fn last_reading(
        &self,
        work_id: &str,
        branch_id: &str,
    ) -> Result<Option<LastReading>, EngineError> {
        let work = self.work(work_id)?;
        let marks = {
            let state = self.state();
            let open = state
                .opened(work_id, branch_id)
                .map_err(|_| EngineError::NotFound(branch_id.to_owned()))?;
            marks_of(open.document())
        };
        let log = Directory::open(&work)
            .map(|work| tree::decision_journal(&work))
            .unwrap_or_default();
        Ok(last_of(&log, branch_id, &marks))
    }

    /// The same for a part that need not be the open one, read from its file.
    pub(crate) fn last_reading_of_file(
        &self,
        work_id: &str,
        branch_id: &str,
    ) -> Result<Option<LastReading>, EngineError> {
        let work = Directory::open(&self.work(work_id)?)
            .map_err(|error| EngineError::Io(error.to_string()))?;
        if !rounds::travels(branch_id) {
            return Err(EngineError::NotFound(branch_id.to_owned()));
        }
        let bytes = work
            .read(Path::new(branch_id))
            .map_err(|_| EngineError::NotFound(branch_id.to_owned()))?;
        let document = Document::parse_as(
            String::from_utf8_lossy(&bytes).into_owned(),
            tree::is_verse(work.path(), branch_id),
        );
        let log = tree::decision_journal(&work);
        Ok(last_of(&log, branch_id, &marks_of(&document)))
    }

    /// What writes a finished reading of a whole part to its history, after `journal` has its entry.
    pub(crate) fn reading_note(
        &self,
        (work, branch): (&Directory, &str),
        reading: String,
        marks: Vec<String>,
        journal: RunJournal,
    ) -> RunJournal {
        let (state, now) = (Arc::downgrade(&self.state), self.now.clone());
        let (work, branch) = (work.clone(), branch.to_owned());
        Arc::new(move |stage, comments, ran| {
            journal(stage, comments, ran);
            let Some(state) = state.upgrade().filter(|_| stage == ReviewStage::Done) else {
                return;
            };
            let mut state = lock_state(&state);
            let Ok(_files) = store::review::lock_at(&work) else {
                return;
            };
            let at = now();
            // The comments are kept already: a log that cannot take the line loses only when it was read.
            state
                .store
                .append_decision(
                    work.path(),
                    &Decision {
                        date: at.get(..10).unwrap_or(&at),
                        branch: &branch,
                        action: Action::Reading {
                            reading: &reading,
                            tool: review::model_id(ran.tool()),
                            at: &at,
                            comments,
                            paragraphs: &marks,
                        },
                    },
                )
                .noted("decisions", "not-written");
        })
    }
}

/// What the kit's lenses make of a reading: the one against the work's facts, the copy-editing
/// one, or a review.
pub(crate) fn kind_of(work: &Path, reading: &ReviewReading) -> RunKind {
    let lenses = lenses_of(work);
    let has = |what: fn(&ReviewLens) -> bool| {
        lenses
            .iter()
            .any(|criterion| reading.lenses.contains(&criterion.lens.id) && what(&criterion.lens))
    };
    if has(|lens| lens.consistency) {
        RunKind::Consistency
    } else if has(|lens| lens.at_check) {
        RunKind::Copyedit
    } else {
        RunKind::Review
    }
}

#[cfg(test)]
mod tests;
