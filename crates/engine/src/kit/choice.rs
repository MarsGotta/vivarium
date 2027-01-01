//! What the author chooses from to start a work.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::kit;
use crate::kit::payload::RootType;
use crate::kit::species::shipped_species;

#[derive(Clone, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct WorkForm {
    pub id: String,
    pub label: String,
    pub description: String,
}

#[derive(Clone, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct KitChoice {
    pub id: String,
    pub name: String,
    pub description: String,
    pub introduction: String,
    pub opening_question: String,
    pub default_form: String,
    pub forms: Vec<WorkForm>,
    /// The kinds of root the kit gives a work, for the conversation that starts it.
    pub root_types: Vec<RootType>,
    /// Whether the author names the levels of a work of this kit herself.
    pub own_levels: bool,
    /// What the three fields of the Zeed are called, when its species says; none keeps the usual names.
    pub zeed: Vec<String>,
    /// What a hyphen does in a text of its own: `list` or `dialogue`.
    pub dash: String,
}

/// What the species of a kit calls the three fields of the Zeed, when they are not the usual ones.
pub(crate) fn zeed_names(kit_id: &str) -> Vec<String> {
    if !kit::traits(kit_id).own_levels {
        return Vec::new();
    }
    let names = shipped_species(kit_id).zeed;
    if names.len() == 3 { names } else { Vec::new() }
}
