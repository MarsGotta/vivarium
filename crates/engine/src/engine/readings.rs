//! «Que la lea la IA» (P8): the readings the author asks for, each a group of the kit's lenses under one
//! name. The kit says which there are; the engine makes the ones she marked one after another, and writes to the
//! part's history when a whole part was read and what it held then, so that «desde entonces has cambiado 2 párrafos»
//! can be told.

use crate::trouble_log::Heeded;
use std::path::Path;
use std::sync::Arc;

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use sha2::{Digest, Sha256};
use ts_rs::TS;
use vivarium_core::{BlockKind, Document};

use super::{AgentRequest, Engine, RunKind, lock};
use crate::ai::review::{RunJournal, RunWatch};
use crate::error::EngineError;
use crate::payload::{ReviewReading, ReviewSelection, ReviewStage};
use crate::settings::Model;
use crate::store::{self, Action, Decision, Directory};

/// The author's last choice of readings, in the space's settings.
const SETTING: &str = "readings";
/// How much of a paragraph's digest tells it from the others of its part.
const MARK: usize = 6;

/// The readings of the open part the author asks for, made one after another.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ReadingRequest {
    /// Which of the kit's readings, in the order they are made.
    pub readings: Vec<String>,
    /// The text the author sees, so that nothing else is read.
    pub revision: String,
    /// The passage to read, or none for the whole part.
    pub selection: Option<ReviewSelection>,
    /// The model to carry on with when another one stopped, from the reading it stopped in; none for the one
    /// Settings gives each task.
    pub model: Option<Model>,
}

/// When a whole part was last read and what has changed in it since.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct LastReading {
    /// When the latest reading ended, in ISO 8601.
    pub at: String,
    /// The readings of that same text, in the order they were made.
    pub readings: Vec<ReadingDone>,
    /// How many paragraphs are not the ones that were read.
    pub changed: u32,
}

/// A reading that ended, and how many comments it left.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ReadingDone {
    pub id: String,
    pub comments: u32,
}

impl Engine {
    /// The readings this work offers: its kit's, each with the lenses that apply now. The lens that
    /// polishes the voice counts only while «Pulir mi voz» is on.
    pub(super) fn work_readings(&self, work: &Path) -> Vec<ReviewReading> {
        let lenses = self.work_review_lenses(work);
        let offered = |id: &String| lenses.iter().any(|criterion| criterion.lens.id == *id);
        let others = self.other_units(work);
        crate::kit::of_work(work)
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

    /// «otros temas», «otras secciones»: the other texts of the work, in the words of its levels.
    fn other_units(&self, work: &Path) -> String {
        let kit = self.work_kit(work);
        match kit.publishable_type() {
            Some(kind) if kind.gender == vivarium_core::Gender::Feminine => {
                format!("otras {}", kind.plural)
            }
            Some(kind) => format!("otros {}", kind.plural),
            None => "otros textos".to_owned(),
        }
    }

    /// Starts the readings of the open part, or of a passage of it, one after another over the text it has
    /// now: what she writes meanwhile waits for the next time. Progress and comments arrive through the event
    /// channel; the first reading that does not end well is the last.
    ///
    /// # Errors
    /// When the kit has no such reading, the text is no longer the one the author sees, another run is
    /// active or the worker cannot start.
    pub fn start_readings(
        &self,
        work_id: String,
        branch_id: String,
        request: ReadingRequest,
    ) -> Result<(), EngineError> {
        self.start_readings_watched(work_id, branch_id, request, None)
    }

    /// The same readings, with `watch` told how each goes besides the window.
    pub(super) fn start_readings_watched(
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
                Ok(AgentRequest {
                    lenses: reading.lenses.clone(),
                    reading: Some(reading.id.clone()),
                    revision: Some(request.revision.clone()),
                    selection: request.selection.clone(),
                    model: request.model,
                    // Only the reading that stopped had left comments of its own.
                    resumed: at == 0 && request.model.is_some(),
                    kind: self.kind_of(&work, reading),
                    second_reading: None,
                    watch: watch.clone(),
                })
            })
            .collect::<Result<Vec<_>, EngineError>>()?;
        self.start_agent(work_id, branch_id, requests)
    }

    /// What the kit's lenses make of a reading: the one against the work's facts, the copy-editing
    /// one, or a review.
    pub(super) fn kind_of(&self, work: &Path, reading: &ReviewReading) -> RunKind {
        let lenses = self.work_review_lenses(work);
        let has = |what: fn(&crate::payload::ReviewLens) -> bool| {
            lenses.iter().any(|criterion| {
                reading.lenses.contains(&criterion.lens.id) && what(&criterion.lens)
            })
        };
        if has(|lens| lens.consistency) {
            RunKind::Consistency
        } else if has(|lens| lens.at_check) {
            RunKind::Copyedit
        } else {
            RunKind::Review
        }
    }

    /// The readings the author last chose, or changes them; none until the first choice.
    ///
    /// # Errors
    /// When the app was not launched on a space, or its settings cannot be read or written.
    pub fn reading_choice(
        &self,
        next: Option<Vec<String>>,
    ) -> Result<Option<Vec<String>>, EngineError> {
        let mut state = lock(&self.state);
        let root = state.root()?.to_path_buf();
        let (_lock, mut file) = store::review::space_settings(&root)?;
        let mut data = file.decode::<Map<String, Value>>()?.unwrap_or_default();
        let kept = data
            .get(SETTING)
            .and_then(|value| serde_json::from_value::<Vec<String>>(value.clone()).ok());
        let Some(next) = next else {
            return Ok(kept);
        };
        if kept.as_ref() != Some(&next) {
            data.insert(SETTING.to_owned(), serde_json::json!(next));
            file.save(&mut state.store, &data)?;
        }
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
            let state = lock(&self.state);
            let open = state
                .open
                .as_ref()
                .filter(|open| open.work_id == work_id && open.branch_id == branch_id)
                .ok_or_else(|| EngineError::NotFound(branch_id.to_owned()))?;
            marks_of(&open.document)
        };
        let log = Directory::open(&work)
            .map(|work| super::second_reading::read_log(&work))
            .unwrap_or_default();
        Ok(last_of(&log, branch_id, &marks))
    }

    /// The same for a part that need not be the open one, read from its file.
    pub(super) fn last_reading_of_file(
        &self,
        work_id: &str,
        branch_id: &str,
    ) -> Result<Option<LastReading>, EngineError> {
        let work = Directory::open(&self.work(work_id)?)
            .map_err(|error| EngineError::Io(error.to_string()))?;
        if !crate::sync::travels(branch_id) {
            return Err(EngineError::NotFound(branch_id.to_owned()));
        }
        let bytes = work
            .read(Path::new(branch_id))
            .map_err(|_| EngineError::NotFound(branch_id.to_owned()))?;
        let document = Document::parse(String::from_utf8_lossy(&bytes).into_owned());
        let log = super::second_reading::read_log(&work);
        Ok(last_of(&log, branch_id, &marks_of(&document)))
    }

    /// What writes a finished reading of a whole part to its history, after `journal` has its entry.
    pub(super) fn reading_note(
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
            let mut state = lock(&state);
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
                            tool: crate::second_reading::model_id(ran.tool()),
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

/// A short mark of each paragraph of a part: enough to know which ones are still the same.
pub(super) fn marks_of(document: &Document) -> Vec<String> {
    document
        .blocks()
        .iter()
        .filter(|block| block.kind != BlockKind::Fixed { rule: true })
        .map(|block| {
            let digest = Sha256::digest(document.text_of(block).trim_end().as_bytes());
            digest[..MARK]
                .iter()
                .map(|byte| format!("{byte:02x}"))
                .collect()
        })
        .collect()
}

/// The latest reading of a part in the log, with the others of that same text.
fn last_of(log: &str, branch: &str, now: &[String]) -> Option<LastReading> {
    let mut entries = log
        .lines()
        .rev()
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
        .filter(|entry| entry["kind"] == "reading" && entry["branch"] == branch);
    let latest = entries.next()?;
    let text = latest["paragraphs"].clone();
    let mut readings = vec![done_of(&latest)?];
    for entry in entries.take_while(|entry| entry["paragraphs"] == text) {
        if let Some(done) =
            done_of(&entry).filter(|done| readings.iter().all(|other| other.id != done.id))
        {
            readings.push(done);
        }
    }
    readings.reverse();
    let read = serde_json::from_value::<Vec<String>>(text).unwrap_or_default();
    Some(LastReading {
        at: latest["at"].as_str()?.to_owned(),
        readings,
        changed: changed(&read, now),
    })
}

fn done_of(entry: &Value) -> Option<ReadingDone> {
    Some(ReadingDone {
        id: entry["reading"].as_str()?.to_owned(),
        comments: entry["comments"]
            .as_u64()
            .and_then(|count| u32::try_from(count).ok())
            .unwrap_or(0),
    })
}

/// How many paragraphs differ: those that are new, gone or somewhere else. None differs only when the text is the one that was
/// read, in its order: a part is approved by itself on that word.
pub(super) fn changed(read: &[String], now: &[String]) -> u32 {
    // The longest run both share in the same order, a row of the table at a time.
    let mut shared = vec![0_usize; now.len() + 1];
    for mark in read {
        let mut before = 0;
        for (at, other) in now.iter().enumerate() {
            let above = shared[at + 1];
            shared[at + 1] = if mark == other {
                before + 1
            } else {
                above.max(shared[at])
            };
            before = above;
        }
    }
    let kept = shared.last().copied().unwrap_or_default();
    u32::try_from(read.len().max(now.len()) - kept).unwrap_or(u32::MAX)
}

#[cfg(test)]
#[path = "readings_tests.rs"]
mod tests;
