//! The independent second reading before a part is approved, and after an AI draft is accepted: a review
//! in a fresh context by the other model, whose findings are comments and nothing else. What it did, or
//! why it did not run, is written to the work's decision log, one line per reading.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use crate::settings::Model;

/// What made the app offer the reading.
#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq, TS)]
#[serde(rename_all = "camelCase")]
pub enum SecondReadingTrigger {
    /// The author is about to approve the part.
    Approve,
    /// The author just accepted a draft an AI wrote.
    DraftAccepted,
}

impl SecondReadingTrigger {
    pub(crate) const fn id(self) -> &'static str {
        match self {
            Self::Approve => "approve",
            Self::DraftAccepted => "draftAccepted",
        }
    }
}

/// Why a part went on with no second reading.
#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq, TS)]
#[serde(rename_all = "camelCase")]
pub enum SecondReadingSkip {
    /// The author turned «Segunda lectura antes de aprobar» off.
    Off,
    /// No model is connected to do it.
    NoModel,
    /// The author went on without waiting for it, or stopped it.
    Declined,
    /// The reading could not finish.
    Failed,
}

impl SecondReadingSkip {
    pub(crate) const fn id(self) -> &'static str {
        match self {
            Self::Off => "off",
            Self::NoModel => "noModel",
            Self::Declined => "declined",
            Self::Failed => "failed",
        }
    }

    fn parse(id: &str) -> Option<Self> {
        [Self::Off, Self::NoModel, Self::Declined, Self::Failed]
            .into_iter()
            .find(|skip| skip.id() == id)
    }
}

/// Whether the reading was made.
#[derive(Clone, Copy, Debug, Serialize, PartialEq, Eq, TS)]
#[serde(rename_all = "camelCase")]
pub enum SecondReadingOutcome {
    Ran,
    Skipped,
}

/// One line of the part's history: a reading that ran, or the reason it did not.
#[derive(Clone, Debug, Serialize, PartialEq, Eq, TS)]
#[serde(rename_all = "camelCase")]
pub struct SecondReadingRecord {
    pub outcome: SecondReadingOutcome,
    pub trigger: Option<SecondReadingTrigger>,
    /// The model that read.
    pub reader: Option<Model>,
    /// The model that wrote the part's accepted draft.
    pub writer: Option<Model>,
    /// The reader is the writer: the same model, in a context that shares nothing with the writing.
    pub same_model: bool,
    /// How many comments it left.
    pub comments: u32,
    pub reason: Option<SecondReadingSkip>,
    pub date: String,
}

/// What the part offers the author before it is approved.
#[derive(Clone, Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct SecondReadingState {
    /// «Segunda lectura antes de aprobar» is on.
    pub enabled: bool,
    /// The model that would read now; none when no model is connected.
    pub reader: Option<Model>,
    /// The model that wrote the part's accepted draft, when an AI did.
    pub writer: Option<Model>,
    pub same_model: bool,
    /// What the log says of the part's present text; none when no reading was made or skipped since it last changed.
    pub record: Option<SecondReadingRecord>,
}

/// The model that reads after `writer` wrote: the other one when it is connected, otherwise the same
/// one in a fresh run; with no AI writer, the model of the review task. `None` when nothing is
/// connected. The second value says the reader is the writer.
pub(crate) fn choose_reader(
    writer: Option<Model>,
    (claude, codex): (bool, bool),
    review: Model,
) -> Option<(Model, bool)> {
    let connected = |model: Model| {
        if model == Model::Claude {
            claude
        } else {
            codex
        }
    };
    let other = |model: Model| {
        if model == Model::Claude {
            Model::Codex
        } else {
            Model::Claude
        }
    };
    let preferred = match writer {
        Some(writer) => [(other(writer), false), (writer, true)],
        None => [(review, false), (other(review), false)],
    };
    preferred.into_iter().find(|(model, _)| connected(*model))
}

pub(crate) const fn model_id(model: Model) -> &'static str {
    match model {
        Model::Claude => "claude",
        Model::Codex => "codex",
    }
}

fn model_of(value: &Value) -> Option<Model> {
    match value.as_str()? {
        "claude" => Some(Model::Claude),
        "codex" => Some(Model::Codex),
        _ => None,
    }
}

/// The last reading the log holds for `branch` made on the text whose revision is `revision`.
pub(crate) fn record_of(log: &str, branch: &str, revision: &str) -> Option<SecondReadingRecord> {
    log.lines()
        .rev()
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
        .find(|entry| {
            entry["kind"] == "secondReading"
                && entry["branch"] == branch
                && entry["revision"] == revision
        })
        .map(|entry| SecondReadingRecord {
            outcome: if entry["outcome"] == "ran" {
                SecondReadingOutcome::Ran
            } else {
                SecondReadingOutcome::Skipped
            },
            trigger: match entry["trigger"].as_str() {
                Some("approve") => Some(SecondReadingTrigger::Approve),
                Some("draftAccepted") => Some(SecondReadingTrigger::DraftAccepted),
                _ => None,
            },
            reader: model_of(&entry["reader"]),
            writer: model_of(&entry["writer"]),
            same_model: entry["sameModel"] == true,
            comments: entry["comments"]
                .as_u64()
                .and_then(|n| u32::try_from(n).ok())
                .unwrap_or(0),
            reason: entry["reason"].as_str().and_then(SecondReadingSkip::parse),
            date: entry["date"].as_str().unwrap_or_default().to_owned(),
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_other_model_reads_when_it_is_connected() {
        assert_eq!(
            choose_reader(Some(Model::Claude), (true, true), Model::Claude),
            Some((Model::Codex, false))
        );
        assert_eq!(
            choose_reader(Some(Model::Codex), (true, true), Model::Claude),
            Some((Model::Claude, false))
        );
    }

    #[test]
    fn with_no_other_model_the_same_one_reads_in_a_fresh_run() {
        assert_eq!(
            choose_reader(Some(Model::Claude), (true, false), Model::Claude),
            Some((Model::Claude, true))
        );
        assert_eq!(
            choose_reader(Some(Model::Codex), (false, true), Model::Claude),
            Some((Model::Codex, true))
        );
    }

    #[test]
    fn nothing_connected_means_no_reader() {
        assert_eq!(
            choose_reader(Some(Model::Claude), (false, false), Model::Claude),
            None
        );
        assert_eq!(choose_reader(None, (false, false), Model::Claude), None);
        assert_eq!(
            choose_reader(Some(Model::Claude), (false, true), Model::Claude),
            Some((Model::Codex, false))
        );
    }

    #[test]
    fn with_no_ai_writer_the_review_model_reads() {
        assert_eq!(
            choose_reader(None, (true, true), Model::Codex),
            Some((Model::Codex, false))
        );
        assert_eq!(
            choose_reader(None, (true, false), Model::Codex),
            Some((Model::Claude, false))
        );
    }

    #[test]
    fn the_log_gives_back_the_last_reading_of_the_same_text_only() {
        let log = [
            r#"{"date":"2026-12-12","branch":"a.md","kind":"secondReading","outcome":"skipped","trigger":"approve","reader":null,"writer":null,"sameModel":false,"comments":0,"reason":"off","revision":"r1"}"#,
            r#"{"date":"2026-12-12","branch":"a.md","kind":"secondReading","outcome":"ran","trigger":"approve","reader":"codex","writer":"claude","sameModel":false,"comments":3,"reason":null,"revision":"r2"}"#,
        ]
        .join("\n");
        let ran = record_of(&log, "a.md", "r2")
            .map(|record| (record.outcome, record.reader, record.comments));
        assert_eq!(
            ran,
            Some((SecondReadingOutcome::Ran, Some(Model::Codex), 3))
        );
        let skipped = record_of(&log, "a.md", "r1").and_then(|record| record.reason);
        assert_eq!(skipped, Some(SecondReadingSkip::Off));
        assert_eq!(
            record_of(&log, "a.md", "r3"),
            None,
            "the text changed since"
        );
        assert_eq!(record_of(&log, "b.md", "r2"), None);
    }
}
