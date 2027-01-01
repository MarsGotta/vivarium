//! How a kit keeps the work's notebook, and the decisions that are written in it.

use serde::Deserialize;
use vivarium_core::Kit;

use crate::kit::file_of;

/// How the kit keeps what the author decided about the plot: the type of those roots and the keys of
/// their fields, so that nothing in the code names a field of fiction.
#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct DecisionsConfig {
    pub(crate) decision_type: String,
    pub(crate) decided_on: String,
    pub(crate) decided_by: String,
    /// The key of what was decided and of what it replaces.
    pub(crate) decision: String,
    pub(crate) replaces: String,
    /// The key of the list of phrases that told the replaced version.
    pub(crate) retired_phrases: String,
    /// The key of the state, and the words that say the decision itself was retired.
    pub(crate) state: String,
    pub(crate) retired_states: Vec<String>,
    /// How the notebook that holds the decisions keeps its entries.
    #[serde(skip)]
    pub(crate) notebook: NotebookConfig,
}

pub(crate) fn decisions(kit: &Kit) -> Option<DecisionsConfig> {
    let file = file_of(kit)?;
    let mut config = file.decisions.clone()?;
    config.notebook = file.notebook.clone().unwrap_or_default();
    Some(config)
}

/// How the kit keeps the work's notebook: the keys every entry shares and the kinds it adds to the two
/// every work has, decisions and revisions.
#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct NotebookConfig {
    /// The key of the day an entry is about.
    pub(crate) date: String,
    /// The key of the branch an entry is about.
    pub(crate) about: String,
    /// The key of where an entry came from, when it was brought in from somewhere.
    #[serde(default = "default_origin")]
    pub(crate) origin: String,
    /// The key of who an entry about what somebody knows is about.
    #[serde(default = "default_who")]
    pub(crate) who: String,
    /// The key of until when what such an entry says holds.
    #[serde(default = "default_until")]
    pub(crate) until: String,
    /// The labels a brought-in entry says them with in its text, as «Quién» and «Hasta» (read when the keys are missing).
    #[serde(default)]
    pub(crate) told: ToldLabels,
    /// The kinds the kit adds.
    pub(crate) kinds: Vec<NotebookKindFile>,
}

/// A kind of notebook entry a kit adds.
#[derive(Clone, Deserialize)]
pub(crate) struct NotebookKindFile {
    pub(crate) id: String,
    /// The OKF type of its entries.
    #[serde(rename = "type")]
    pub(crate) type_id: String,
    /// The folder under `notebook/`.
    pub(crate) folder: String,
    /// The name of the section, in the author's language.
    pub(crate) label: String,
    /// What the section keeps, in a line.
    pub(crate) hint: String,
    /// Whether the kind is kept in the roots' own view, not in the notebook: its old entries show there.
    #[serde(default, rename = "inRoots")]
    pub(crate) in_roots: bool,
}

fn default_origin() -> String {
    "x-vivarium-origin".to_owned()
}

fn default_who() -> String {
    "x-vivarium-who".to_owned()
}

fn default_until() -> String {
    "x-vivarium-until".to_owned()
}

/// The words a brought-in entry names who and until when with, in bold at the start of a line of its text.
#[derive(Clone, Deserialize)]
pub(crate) struct ToldLabels {
    pub(crate) who: String,
    pub(crate) until: String,
}

impl Default for ToldLabels {
    fn default() -> Self {
        Self {
            who: "Quién".to_owned(),
            until: "Hasta".to_owned(),
        }
    }
}

impl Default for NotebookConfig {
    fn default() -> Self {
        Self {
            date: "x-vivarium-date".to_owned(),
            about: "x-vivarium-about".to_owned(),
            origin: default_origin(),
            who: default_who(),
            until: default_until(),
            told: ToldLabels::default(),
            kinds: Vec::new(),
        }
    }
}
