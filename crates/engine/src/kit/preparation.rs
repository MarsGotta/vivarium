//! How a kit prepares a part and keeps the author's practice, and what it calls a plan.

use serde::Deserialize;
use vivarium_core::{Gender, Kit, NodeType};

use crate::kit::file_of;

/// How a kit prepares a part and keeps the author's practice. Only the practice is every kit's: what a
/// kit has no use for (a plan, relationships, who knows what) is left out of its file and reads empty.
#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PreparationConfig {
    #[serde(default)]
    pub(crate) plan_label: String,
    pub(crate) practice_guide: String,
    /// The heading of the guide whose first paragraph says what the author practises now.
    pub(crate) practice_now: String,
    /// The author's log of what they practised, in the same folder of the author space.
    pub(crate) practice_log: String,
    /// The title of that log, for the close's entries and for a new log.
    pub(crate) practice_log_title: String,
    /// What a new guide holds when the author asks for one.
    pub(crate) practice_seed: String,
    #[serde(default)]
    pub(crate) relationship_members: String,
    #[serde(default)]
    pub(crate) relationship_label: String,
    #[serde(default)]
    pub(crate) knowledge: String,
    #[serde(default)]
    pub(crate) unaware: String,
}

/// «Plan del episodio»: what the plan a node of this type holds is called.
pub(crate) fn plan_label(kind: &NodeType) -> String {
    let article = match kind.gender {
        Gender::Masculine => "del",
        Gender::Feminine => "de la",
    };
    format!("Plan {article} {}", kind.noun)
}

/// What «Dónde estamos» calls the run of the work's plans, when the kit names it: «La temporada».
pub(crate) fn whole_name(kit: &Kit) -> Option<String> {
    file_of(kit)?.whole.clone()
}

pub(crate) fn preparation(kit: &Kit) -> Option<PreparationConfig> {
    Some(file_of(kit)?.preparation.clone())
}
