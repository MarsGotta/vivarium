//! What the Escaleta's views ask to change (P19), and what a change gives back.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::tree::payload::BranchMove;

/// A change the Recorrido or the Tablero asks of the work. Everything it says is kept in the outline's file, or in
/// the branches the tree already keeps; no prose is rewritten.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum OutlineChange {
    /// What happens in a unit: its line's sentence.
    Summary {
        /// The unit.
        branch: String,
        /// The sentence.
        text: String,
    },
    /// Who tells a unit, as its line says it.
    Narrator {
        /// The unit.
        branch: String,
        /// Their name.
        name: String,
    },
    /// A branch to another place, with the numbers its line and the ones after it say.
    Move {
        /// The branch.
        branch: String,
        /// Where to.
        action: BranchMove,
    },
    /// The story day of a unit, kept in its own «Cuándo.» line when it has one, else in its front matter. With
    /// `after` it is part of the move just made, and is undone with it.
    Day {
        /// The unit.
        branch: String,
        /// The day, as `YYYY-MM-DD`.
        day: String,
        /// The move it belongs to.
        after: Option<String>,
    },
    /// A new unit inside `parent`, before another one or at the end.
    AddUnit {
        /// The group or station it goes into.
        parent: String,
        /// The unit it goes before.
        before: Option<String>,
    },
    /// A new station at the end of the work.
    AddStation,
    /// A station's name, what it tells and the day it starts; only what is given is written.
    Station {
        /// The station.
        station: String,
        /// Its name; empty takes it away.
        name: Option<String>,
        /// What it tells; empty takes the paragraph away.
        summary: Option<String>,
        /// The day it starts on, as `YYYY-MM-DD`.
        day: Option<String>,
    },
    /// The station again, at the end: its name, its groups and its units, with their lines and no prose.
    Duplicate {
        /// The station.
        station: String,
    },
    /// Takes a station out, as the navigator deletes a branch, with its lines of the outline.
    Remove {
        /// The station.
        station: String,
    },
    /// A thread placed at the stations where it is.
    Thread {
        /// Its name.
        name: String,
        /// Where it is.
        marks: Vec<ThreadAt>,
    },
    /// A pasted scheme: the stations and their units.
    Scheme {
        /// The stations.
        stations: Vec<SchemeStation>,
    },
}

/// A thread at one station: 1 it shows, 2 it weighs, 3 a key moment.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ThreadAt {
    /// The station.
    pub station: String,
    /// How much.
    pub strength: u8,
}

/// A station of a pasted scheme.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct SchemeStation {
    /// Its name.
    pub name: String,
    /// What happens in each of its units.
    pub units: Vec<String>,
}

/// What a change gives back.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct OutlineReceipt {
    /// The branch the change made or moved.
    pub id: Option<String>,
    /// What «Deshacer» takes back, when the change can be.
    pub undo: Option<String>,
}
