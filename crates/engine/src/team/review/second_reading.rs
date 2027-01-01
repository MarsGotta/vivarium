//! The independent second reading before a part is approved, and after an AI draft is accepted: the kit's
//! readings in a fresh context by the other model, whose findings are comments and nothing else. What it did, or
//! why it did not run, is written to the work's decision log, one line per reading.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use crate::base::assistants::{Connected, Model};
use crate::team::payload::ReviewStage;
use crate::team::review::ReadingEnd;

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

/// A second reading, as the author or the app asks for it.
#[derive(Clone, Copy, Debug, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct SecondReadingRequest {
    pub trigger: SecondReadingTrigger,
    /// The model she asks for by name: the one that could not finish, again, or the other one. None for the one that did not
    /// write the draft.
    pub model: Option<Model>,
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
    /// «Segunda lectura antes de aprobar» is on: what the author chose or, until she does, whether two models are connected.
    pub enabled: bool,
    /// The models connected now.
    pub connected: Vec<Model>,
    /// The model that would read now; none when no model is connected.
    pub reader: Option<Model>,
    /// The model that wrote the part's accepted draft, when an AI did.
    pub writer: Option<Model>,
    pub same_model: bool,
    /// What the log says of the whole of the part's present text; none when no reading was made or skipped since it last changed.
    pub record: Option<SecondReadingRecord>,
}

/// The second reading of a part under way, or the last one since the app opened: what its card says.
#[derive(Clone, Debug, Serialize, PartialEq, Eq, TS)]
#[serde(rename_all = "camelCase")]
pub struct SecondReadingRun {
    pub trigger: SecondReadingTrigger,
    pub reader: Model,
    /// The model that wrote the part's accepted draft, when an AI did.
    pub writer: Option<Model>,
    /// The reader was the only model connected.
    pub alone: bool,
    /// It reads only what the author has just accepted, not the whole part.
    pub passage: bool,
    /// When it took the text it reads, in ISO 8601.
    pub at: String,
    /// How many paragraphs are not the ones it took.
    pub changed: u32,
    /// The kit's readings it is made of, in order; none when the kit has none.
    pub readings: Vec<String>,
    /// How many of them have ended.
    pub done: u32,
    /// How many comments say what it has found.
    pub comments: u32,
    /// How it ended; none while it goes on.
    pub ended: Option<ReviewStage>,
    /// When the usage limit that stopped it is lifted, in seconds since 1970, when the model said.
    #[ts(type = "number | null")]
    pub reset_at: Option<u64>,
}

/// The second readings since the app opened, one for each part, by its work and its identifier.
pub(crate) type Held = BTreeMap<(String, String), HeldReading>;

/// The text a reading takes: it does not change when the author goes on writing.
#[derive(Clone, Debug)]
pub(crate) struct TakenText {
    /// The revision of its prose.
    pub(crate) revision: String,
    /// The marks of its paragraphs.
    pub(crate) marks: Vec<String>,
    pub(crate) at: String,
    /// Only what she has just accepted is read.
    pub(crate) passage: bool,
}

/// Who reads and what made the app ask.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Asked {
    pub(crate) trigger: SecondReadingTrigger,
    pub(crate) reader: Model,
    pub(crate) writer: Option<Model>,
    pub(crate) alone: bool,
}

/// A second reading from its start until the app closes.
#[derive(Clone, Debug)]
pub(crate) struct HeldReading {
    /// Tells it from the ones made before of the same part.
    pub(crate) serial: u64,
    pub(crate) asked: Asked,
    pub(crate) text: TakenText,
    readings: Vec<String>,
    done: usize,
    found: BTreeSet<String>,
    ended: Option<ReviewStage>,
    reset_at: Option<u64>,
}

impl HeldReading {
    /// A reading that starts after `before`, the last one of the part. One that stopped is carried on by the same model from the
    /// reading it stopped in, when the text is still the same; what it had left counts either way.
    pub(crate) fn after(
        before: Option<&Self>,
        asked: Asked,
        text: TakenText,
        readings: Vec<String>,
    ) -> Self {
        let stopped = before.filter(|before| {
            before.asked.trigger == asked.trigger && before.ended != Some(ReviewStage::Done)
        });
        let same = stopped.filter(|before| {
            before.asked.reader == asked.reader
                && before.text.revision == text.revision
                && before.readings == readings
        });
        Self {
            serial: before.map_or(0, |before| before.serial + 1),
            done: same.map_or(0, |before| before.done),
            found: stopped
                .map(|before| before.found.clone())
                .unwrap_or_default(),
            asked,
            text,
            readings,
            ended: None,
            reset_at: None,
        }
    }

    /// The kit's readings still to be made.
    pub(crate) fn left(&self) -> &[String] {
        &self.readings[self.done..]
    }

    /// Takes note of a reading that ended. Says whether the whole of it is over.
    pub(crate) fn took(&mut self, end: ReadingEnd) -> bool {
        self.found.extend(end.found);
        self.reset_at = end.reset_at;
        if end.stage == ReviewStage::Done {
            self.done = (self.done + 1).min(self.readings.len());
            if self.done < self.readings.len() {
                return false;
            }
        }
        self.ended = Some(end.stage);
        true
    }

    /// How it ended and the comments it left, for the part's history.
    pub(crate) fn outcome(&self) -> (Option<SecondReadingSkip>, u32) {
        let reason = match self.ended {
            Some(ReviewStage::Done) => None,
            Some(ReviewStage::Cancelled) => Some(SecondReadingSkip::Declined),
            _ => Some(SecondReadingSkip::Failed),
        };
        (reason, count(self.found.len()))
    }

    /// What its card says, with `changed` paragraphs that are others now.
    pub(crate) fn view(&self, changed: u32) -> SecondReadingRun {
        SecondReadingRun {
            trigger: self.asked.trigger,
            reader: self.asked.reader,
            writer: self.asked.writer,
            alone: self.asked.alone,
            passage: self.text.passage,
            at: self.text.at.clone(),
            changed,
            readings: self.readings.clone(),
            done: count(self.done),
            comments: count(self.found.len()),
            ended: self.ended,
            reset_at: self.reset_at,
        }
    }
}

fn count(items: usize) -> u32 {
    u32::try_from(items).unwrap_or(u32::MAX)
}

/// The model that reads after `writer` wrote: the other one when it is connected, otherwise the same
/// one in a fresh run; with no AI writer, the model of the review task. `None` when nothing is
/// connected. The second value says the reader is the writer.
pub(crate) fn choose_reader(
    writer: Option<Model>,
    Connected { claude, codex }: Connected,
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

/// The last reading the log holds for `branch` made on the text whose revision is `revision`, before it was approved: the one of
/// an accepted draft read only that draft.
pub(crate) fn record_of(log: &str, branch: &str, revision: &str) -> Option<SecondReadingRecord> {
    log.lines()
        .rev()
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
        .find(|entry| {
            entry["kind"] == "secondReading"
                && entry["branch"] == branch
                && entry["revision"] == revision
                && entry["trigger"] != SecondReadingTrigger::DraftAccepted.id()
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

    fn connected(claude: bool, codex: bool) -> Connected {
        Connected { claude, codex }
    }

    const ASKED: Asked = Asked {
        trigger: SecondReadingTrigger::Approve,
        reader: Model::Codex,
        writer: Some(Model::Claude),
        alone: false,
    };

    fn text(revision: &str) -> TakenText {
        TakenText {
            revision: revision.to_owned(),
            marks: Vec::new(),
            at: "2026-12-24T16:10:00Z".to_owned(),
            passage: false,
        }
    }

    fn started(before: Option<&HeldReading>, asked: Asked, revision: &str) -> HeldReading {
        let readings = ["story", "writing", "copyedit"].map(str::to_owned);
        HeldReading::after(before, asked, text(revision), readings.to_vec())
    }

    fn ended(stage: ReviewStage, found: &[&str]) -> ReadingEnd {
        ReadingEnd {
            stage,
            found: found.iter().map(|id| (*id).to_owned()).collect(),
            reset_at: None,
        }
    }

    #[test]
    fn it_is_over_when_its_last_reading_is_and_counts_each_comment_once() {
        let mut held = started(None, ASKED, "r");
        assert!(!held.took(ended(ReviewStage::Done, &["a"])));
        assert!(!held.took(ended(ReviewStage::Done, &["a", "b"])));
        assert_eq!((held.view(0).done, held.view(0).ended), (2, None));
        assert!(held.took(ended(ReviewStage::Done, &[])));
        let view = held.view(1);
        assert_eq!(
            (view.done, view.ended, view.comments, view.changed),
            (3, Some(ReviewStage::Done), 2, 1)
        );
        assert_eq!(held.outcome(), (None, 2));
    }

    #[test]
    fn one_that_stopped_goes_on_from_the_reading_it_stopped_in() {
        let mut stopped = started(None, ASKED, "r");
        stopped.took(ended(ReviewStage::Done, &["a"]));
        assert!(stopped.took(ended(ReviewStage::Cancelled, &["b"])));
        assert_eq!(stopped.outcome(), (Some(SecondReadingSkip::Declined), 2));

        let on = started(Some(&stopped), ASKED, "r");
        assert_eq!(on.left(), ["writing", "copyedit"]);
        assert_eq!((on.view(0).comments, on.view(0).ended), (2, None));
        assert_ne!(on.serial, stopped.serial);
    }

    #[test]
    fn another_text_or_another_reader_starts_over_and_what_was_left_still_counts() {
        let mut stopped = started(None, ASKED, "r");
        stopped.took(ended(ReviewStage::Done, &["a"]));
        stopped.took(ended(ReviewStage::Error, &[]));
        let claude = Asked {
            reader: Model::Claude,
            ..ASKED
        };
        for again in [
            started(Some(&stopped), ASKED, "other"),
            started(Some(&stopped), claude, "r"),
        ] {
            assert_eq!(again.left().len(), 3);
            assert_eq!(again.view(0).comments, 1);
        }
    }

    #[test]
    fn a_whole_reading_or_one_of_a_draft_leaves_nothing_to_go_on_with() {
        let mut whole = started(None, ASKED, "r");
        for _ in 0..3 {
            whole.took(ended(ReviewStage::Done, &["a"]));
        }
        assert_eq!(started(Some(&whole), ASKED, "r").view(0).comments, 0);
        let mut draft = started(
            None,
            Asked {
                trigger: SecondReadingTrigger::DraftAccepted,
                ..ASKED
            },
            "r",
        );
        draft.took(ended(ReviewStage::Error, &["a"]));
        assert_eq!(started(Some(&draft), ASKED, "r").view(0).comments, 0);
    }

    #[test]
    fn a_kit_with_no_readings_is_read_in_one_go() {
        let mut held = HeldReading::after(None, ASKED, text("r"), Vec::new());
        assert!(held.left().is_empty());
        assert!(held.took(ended(ReviewStage::Done, &[])));
        assert_eq!(held.view(0).done, 0);
    }

    #[test]
    fn the_other_model_reads_when_it_is_connected() {
        assert_eq!(
            choose_reader(Some(Model::Claude), connected(true, true), Model::Claude),
            Some((Model::Codex, false))
        );
        assert_eq!(
            choose_reader(Some(Model::Codex), connected(true, true), Model::Claude),
            Some((Model::Claude, false))
        );
    }

    #[test]
    fn with_no_other_model_the_same_one_reads_in_a_fresh_run() {
        assert_eq!(
            choose_reader(Some(Model::Claude), connected(true, false), Model::Claude),
            Some((Model::Claude, true))
        );
        assert_eq!(
            choose_reader(Some(Model::Codex), connected(false, true), Model::Claude),
            Some((Model::Codex, true))
        );
    }

    #[test]
    fn nothing_connected_means_no_reader() {
        assert_eq!(
            choose_reader(Some(Model::Claude), connected(false, false), Model::Claude),
            None
        );
        assert_eq!(
            choose_reader(None, connected(false, false), Model::Claude),
            None
        );
        assert_eq!(
            choose_reader(Some(Model::Claude), connected(false, true), Model::Claude),
            Some((Model::Codex, false))
        );
    }

    #[test]
    fn with_no_ai_writer_the_review_model_reads() {
        assert_eq!(
            choose_reader(None, connected(true, true), Model::Codex),
            Some((Model::Codex, false))
        );
        assert_eq!(
            choose_reader(None, connected(true, false), Model::Codex),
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
