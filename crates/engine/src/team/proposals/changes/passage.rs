//! The changes to the scenes of a part and to the notebook, as data.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::notebook::decisions::DecisionMark;

/// Something of the scenes of one part: where they are cut, what each says and who is in it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum SceneEdit {
    /// A new one after the paragraph that says `after`.
    Split { after: String },
    /// Joined to the one before it; `scene` counts from 0.
    Join { scene: u32 },
    /// When it happens, where and of what sort: what is not given stays.
    Set {
        scene: u32,
        #[serde(default)]
        #[ts(optional)]
        when: Option<String>,
        #[serde(default)]
        #[ts(optional)]
        place: Option<String>,
        #[serde(default)]
        #[ts(optional)]
        sort: Option<String>,
    },
    /// Whether a root is in it, over what the names show; none lets the names say.
    Who {
        scene: u32,
        root: String,
        #[serde(default)]
        #[ts(optional)]
        there: Option<bool>,
    },
}

/// Something of the notebook: a note or an entry made, or one changed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum NoteEdit {
    New {
        title: String,
        text: String,
    },
    /// An entry of one of the sorts the work's notebook has.
    Entry {
        sort: String,
        title: String,
        #[serde(default)]
        #[ts(optional)]
        about: Option<String>,
    },
    Decide {
        text: String,
    },
    /// Its title, its text or both; what is not given stays.
    Change {
        #[serde(default)]
        #[ts(optional)]
        title: Option<String>,
        #[serde(default)]
        #[ts(optional)]
        text: Option<String>,
    },
    Mark {
        mark: DecisionMark,
    },
}

impl SceneEdit {
    pub(super) fn words(&mut self) -> Option<&mut String> {
        match self {
            Self::Set { when, place, .. } => when.as_mut().or(place.as_mut()),
            _ => None,
        }
    }
}

impl NoteEdit {
    pub(super) fn words(&mut self) -> Option<&mut String> {
        match self {
            Self::New { text, .. } | Self::Decide { text } => Some(text),
            Self::Entry { title, .. } => Some(title),
            Self::Change { title, text } => text.as_mut().or(title.as_mut()),
            Self::Mark { .. } => None,
        }
    }
}
