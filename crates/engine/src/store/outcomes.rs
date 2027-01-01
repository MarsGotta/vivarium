//! What the author did with each proposal, added line by line to the work's `.vivarium/agent/outcomes.jsonl` and never rewritten.

use std::io;
use std::path::Path;

use serde::Serialize;

use crate::base::error::EngineError;
use crate::base::trouble_log::Heeded;
use crate::store::{self, Directory, Store};

pub(crate) const OUTCOMES: &str = "outcomes.jsonl";

/// The longest quote or proposed text an outcome keeps, in characters.
pub(crate) const KEPT: usize = 400;

/// What the author did with a proposal.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) enum Decided {
    Accepted,
    Rejected,
    /// Accepted after she changed the words.
    Edited,
}

/// One decided proposal.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Outcome<'a> {
    pub(crate) at: &'a str,
    /// Where the proposal came from: a comment, a chat card, a close, a memory or a skill.
    pub(crate) kind: &'a str,
    /// What it was about: a comment's label, a memory's type, `skill`.
    pub(crate) label: &'a str,
    pub(crate) outcome: Decided,
    pub(crate) id: &'a str,
    /// The part it was about, when it was about one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) part: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) quote: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) proposed: Option<String>,
}

/// A decision about a proposal, as the places that decide them tell it.
pub(crate) struct Verdict<'a> {
    pub(crate) kind: &'a str,
    pub(crate) label: &'a str,
    pub(crate) outcome: Decided,
    pub(crate) id: &'a str,
    pub(crate) part: Option<&'a str>,
    pub(crate) quote: &'a str,
    pub(crate) proposed: &'a str,
}

/// Writes down what the author decided (proposal:decided), in the layer of the work. A record is a
/// courtesy: when it cannot be written, the decision stands.
pub(crate) fn decided(store: &mut Store, work: &Directory, at: &str, decision: &Verdict<'_>) {
    let outcome = Outcome {
        at,
        kind: decision.kind,
        label: decision.label,
        outcome: decision.outcome,
        id: decision.id,
        part: decision.part,
        quote: Some(kept(decision.quote)),
        proposed: Some(kept(decision.proposed)),
    };
    record_outcome(store, work, &outcome).noted("agent", "outcome-not-recorded");
}

/// `text` cut at the most an outcome keeps.
pub(crate) fn kept(text: &str) -> String {
    text.chars().take(KEPT).collect()
}

/// Adds `text` to the end of a file below the layer's agent folder, creating it with `header` first when
/// it is not there. Nothing already in the file changes.
pub(crate) fn append(
    store: &mut Store,
    directory: &Directory,
    name: &str,
    header: &str,
    text: &str,
) -> Result<(), EngineError> {
    let relative = Path::new(FOLDER).join(name);
    match directory.read(&relative) {
        Ok(held) => {
            let mut next = held.clone();
            next.extend_from_slice(text.as_bytes());
            Ok(store.write_inside(directory, &relative, &next, &store::hash(&held))?)
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            let bytes = format!("{header}{text}");
            Ok(store.create_inside(directory, &relative, bytes.as_bytes(), true)?)
        }
        Err(error) => Err(error.into()),
    }
}

/// Writes one line to `outcomes.jsonl` of the layer, unless that proposal already has its line.
pub(crate) fn record_outcome(
    store: &mut Store,
    directory: &Directory,
    outcome: &Outcome<'_>,
) -> Result<(), EngineError> {
    let relative = Path::new(FOLDER).join(OUTCOMES);
    if let Ok(held) = directory.read(&relative) {
        let mark = format!(
            "\"id\":{}",
            serde_json::to_string(outcome.id).map_err(io::Error::other)?
        );
        if String::from_utf8_lossy(&held)
            .lines()
            .any(|line| line.contains(&mark))
        {
            return Ok(());
        }
    }
    let line = format!(
        "{}\n",
        serde_json::to_string(outcome).map_err(io::Error::other)?
    );
    append(store, directory, OUTCOMES, "", &line)
}

/// Where each layer keeps the agent's files, below its folder.
pub(crate) const FOLDER: &str = ".vivarium/agent";
