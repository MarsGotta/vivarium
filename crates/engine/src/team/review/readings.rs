//! The readings the author asks for: what she asks and what each one left.

use std::path::Path;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};
use ts_rs::TS;
use vivarium_core::{BlockKind, Document};

use crate::base::assistants::Model;
use crate::base::error::EngineError;
use crate::kit::{self, ReviewCriterion};
use crate::team::payload::ReviewSelection;
use crate::voice;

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

/// The author's last choice of readings, in the space's settings.
pub(crate) const SETTING: &str = "readings";

/// How much of a paragraph's digest tells it from the others of its part.
pub(crate) const MARK: usize = 6;

/// A short mark of each paragraph of a part: enough to know which ones are still the same.
pub(crate) fn marks_of(document: &Document) -> Vec<String> {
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
pub(crate) fn last_of(log: &str, branch: &str, now: &[String]) -> Option<LastReading> {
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

pub(crate) fn done_of(entry: &Value) -> Option<ReadingDone> {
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
pub(crate) fn changed(read: &[String], now: &[String]) -> u32 {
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

/// The lenses the author can choose in this work: those of its kit, and the one that polishes the
/// voice only while «Pulir mi voz» is on.
pub(crate) fn lenses_of(work: &Path) -> Vec<ReviewCriterion> {
    let Some(data) = kit::of_work(work) else {
        return Vec::new();
    };
    let polish = work
        .parent()
        .is_some_and(|space| voice::polish(space).unwrap_or(false));
    data.review_lenses
        .iter()
        .filter(|criterion| polish || !criterion.needs_polish)
        .cloned()
        .collect()
}

pub(crate) fn select_review_lenses(
    work: &Path,
    ids: &[String],
) -> Result<Vec<ReviewCriterion>, EngineError> {
    let available = lenses_of(work);
    ids.iter()
        .enumerate()
        .map(|(index, id)| {
            available
                .iter()
                .find(|criterion| criterion.lens.id == *id)
                .filter(|_| !ids[..index].contains(id))
                .cloned()
                .ok_or_else(|| EngineError::Invalid("invalid review lens for this work".to_owned()))
        })
        .collect()
}
