//! The agent layer's `settings.json`: strict, versioned, and merged key by key from the app's layer
//! to the space's and the work's. A file that does not validate is not used, and the author is told;
//! the layer runs on the defaults instead.

use serde::Deserialize;
use serde_json::{Map, Value};

use crate::base::trouble_log::{Level, Line, note};
use crate::team::assistants::RawModels;
use crate::team::memory::events::RawEvents;

/// The smallest and the largest cap a file may set, in characters.
const MIN_CAP: usize = 100;
const MAX_CAP: usize = 100_000;

/// How many characters of each piece go to the model in every turn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Caps {
    pub(crate) identity: usize,
    pub(crate) author: usize,
    pub(crate) work: usize,
    pub(crate) memory_index: usize,
    pub(crate) skills_index: usize,
    pub(crate) turn_context: usize,
}

impl Default for Caps {
    fn default() -> Self {
        Self {
            identity: 2_500,
            author: 2_500,
            work: 2_500,
            memory_index: 2_500,
            skills_index: 1_500,
            turn_context: 3_000,
        }
    }
}

/// What a file of settings holds: only the caps it changes.
#[derive(Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct Raw {
    #[serde(default)]
    caps: RawCaps,
    #[serde(default)]
    events: RawEvents,
    #[serde(default)]
    models: RawModels,
}

#[derive(Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct RawCaps {
    identity: Option<usize>,
    author: Option<usize>,
    work: Option<usize>,
    memory_index: Option<usize>,
    skills_index: Option<usize>,
    turn_context: Option<usize>,
}

impl RawCaps {
    fn values(&self) -> [Option<usize>; 6] {
        [
            self.identity,
            self.author,
            self.work,
            self.memory_index,
            self.skills_index,
            self.turn_context,
        ]
    }
}

/// The settings one layer holds.
#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct Settings(RawCaps, RawEvents, RawModels);

impl Settings {
    /// What the file says of the engine's events.
    pub(crate) fn events(&self) -> &RawEvents {
        &self.1
    }

    /// The `models` block of this layer.
    pub(crate) fn models(&self) -> &RawModels {
        &self.2
    }
}

/// Why a file of settings was not used.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Fault {
    /// It is not valid JSON, has a key or a value this version does not know, or a cap out of range.
    Invalid,
    /// A newer Vivarium wrote it: this one reads nothing of it and never rewrites it.
    Newer,
}

/// One step of the ladder: it brings a file from the version at its index to the next one.
type Step = fn(&mut Map<String, Value>);

/// The first shape of the file had no version.
fn from_unversioned(_: &mut Map<String, Value>) {}

const LADDER: &[Step] = &[from_unversioned];

/// Brings a file up to the last version, in memory. A file of a newer version is never touched.
fn migrate(mut data: Map<String, Value>, ladder: &[Step]) -> Result<Map<String, Value>, Fault> {
    let version = match data.get("version") {
        None => 0,
        Some(value) => value.as_u64().ok_or(Fault::Invalid)?,
    };
    let current = u64::try_from(ladder.len()).map_err(|_| Fault::Invalid)?;
    if version > current {
        return Err(Fault::Newer);
    }
    let from = usize::try_from(version).map_err(|_| Fault::Invalid)?;
    if from < ladder.len() {
        note_updated(from, ladder.len());
    }
    for (index, step) in ladder.iter().enumerate().skip(from) {
        step(&mut data);
        data.insert("version".to_owned(), Value::from(index + 1));
    }
    Ok(data)
}

fn note_updated(from: usize, to: usize) {
    let line = Line::new("format", "agent-settings");
    let line = line.num("from", u32::try_from(from).unwrap_or(u32::MAX));
    note(
        Level::Info,
        line.num("to", u32::try_from(to).unwrap_or(u32::MAX)),
    );
}

/// Reads the text of a `settings.json`.
pub(crate) fn read(text: &str) -> Result<Settings, Fault> {
    read_with(text, LADDER)
}

fn read_with(text: &str, ladder: &[Step]) -> Result<Settings, Fault> {
    let Ok(Value::Object(data)) = serde_json::from_str::<Value>(text) else {
        return Err(Fault::Invalid);
    };
    let mut data = migrate(data, ladder)?;
    data.remove("version");
    let raw: Raw = serde_json::from_value(Value::Object(data)).map_err(|_| Fault::Invalid)?;
    let in_range = raw
        .caps
        .values()
        .into_iter()
        .flatten()
        .all(|cap| (MIN_CAP..=MAX_CAP).contains(&cap));
    if in_range && raw.events.valid() && raw.models.valid() {
        Ok(Settings(raw.caps, raw.events, raw.models))
    } else {
        Err(Fault::Invalid)
    }
}

impl Caps {
    /// These caps with the ones a layer sets laid over them.
    pub(crate) fn over(self, layer: &Settings) -> Self {
        let set = &layer.0;
        Self {
            identity: set.identity.unwrap_or(self.identity),
            author: set.author.unwrap_or(self.author),
            work: set.work.unwrap_or(self.work),
            memory_index: set.memory_index.unwrap_or(self.memory_index),
            skills_index: set.skills_index.unwrap_or(self.skills_index),
            turn_context: set.turn_context.unwrap_or(self.turn_context),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_with_only_its_version_changes_nothing() {
        let settings = read(r#"{"version":1}"#).unwrap_or_default();
        assert_eq!(Caps::default().over(&settings), Caps::default());
    }

    #[test]
    fn the_caps_a_layer_sets_are_laid_over_the_ones_below_key_by_key() {
        let space = read(r#"{"version":1,"caps":{"author":900,"work":1200}}"#).unwrap_or_default();
        let work = read(r#"{"version":1,"caps":{"work":400}}"#).unwrap_or_default();
        let caps = Caps::default().over(&space).over(&work);
        assert_eq!((caps.author, caps.work, caps.identity), (900, 400, 2_500));
    }

    #[test]
    fn a_file_that_does_not_validate_is_refused_whole() {
        for text in [
            "not json",
            "[]",
            r#"{"version":1,"caps":{"author":50}}"#,
            r#"{"version":1,"caps":{"author":"many"}}"#,
            r#"{"version":1,"caps":{"surprise":1000}}"#,
            r#"{"version":1,"surprise":true}"#,
            r#"{"version":"one"}"#,
            r#"{"version":1,"models":{"chat":"two words"}}"#,
            r#"{"version":1,"models":{"chat":{"effort":"huge"}}}"#,
            r#"{"version":1,"models":{"chat":{"surprise":1}}}"#,
            r#"{"version":1,"models":{"unknown":"opus"}}"#,
        ] {
            assert_eq!(read(text), Err(Fault::Invalid), "{text}");
        }
    }

    #[test]
    fn a_models_block_takes_a_name_or_the_model_the_effort_and_the_fallback() {
        for text in [
            r#"{"version":1,"models":{"chat":"opus"}}"#,
            r#"{"version":1,"models":{"light":{"model":"haiku","effort":"low","fallback":["sonnet"]}}}"#,
            r#"{"version":1,"models":{"close":{"effort":"high"}}}"#,
        ] {
            assert!(read(text).is_ok(), "{text}");
        }
    }

    #[test]
    fn the_events_and_the_models_live_in_one_strict_file() {
        let both = r#"{"version":1,"events":{"closeAudit":true},"models":{"light":"haiku"}}"#;
        assert!(read(both).is_ok());
        for text in [
            r#"{"version":1,"events":{"surprise":true},"models":{"light":"haiku"}}"#,
            r#"{"version":1,"events":{"closeAudit":true},"models":{"surprise":"haiku"}}"#,
        ] {
            assert_eq!(read(text), Err(Fault::Invalid), "{text}");
        }
    }

    #[test]
    fn a_file_with_no_version_is_the_first_shape_and_is_brought_up() {
        assert!(read(r#"{"caps":{"author":900}}"#).is_ok());
    }

    #[test]
    fn a_file_of_a_newer_version_is_left_alone_and_unread() {
        assert_eq!(
            read(r#"{"version":2,"caps":{"author":900}}"#),
            Err(Fault::Newer)
        );
    }

    #[test]
    fn the_ladder_runs_only_the_steps_above_the_files_version() {
        fn first(data: &mut Map<String, Value>) {
            data.insert("first".to_owned(), Value::Bool(true));
        }
        fn second(data: &mut Map<String, Value>) {
            data.insert("second".to_owned(), Value::Bool(true));
        }
        let ladder: &[Step] = &[first, second];
        let mut data = Map::new();
        data.insert("version".to_owned(), Value::from(1));
        let moved = migrate(data, ladder).unwrap_or_default();
        assert_eq!(moved.get("first"), None);
        assert_eq!(moved.get("second"), Some(&Value::Bool(true)));
        assert_eq!(moved.get("version"), Some(&Value::from(2)));
        let mut newer = Map::new();
        newer.insert("version".to_owned(), Value::from(3));
        assert_eq!(migrate(newer, ladder), Err(Fault::Newer));
    }
}
