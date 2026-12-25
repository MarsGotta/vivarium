//! What the view shows.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::notebook::NotebookEntry;

/// The end of a part, the moment the view can stand on.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct KnowsMoment {
    pub id: String,
    /// «8 (III)».
    pub label: String,
    /// The outermost branch it sits in, and its number or name, for the bar.
    pub group_id: String,
    pub group: String,
    pub published: bool,
}

/// Someone a column stands for.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct KnowsPerson {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum KnowsState {
    Unaware,
    Suspects,
    Knows,
}

/// Something planned after the moment: the part that is not published where they learn it.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct LaterKnows {
    pub label: String,
    pub suspects: bool,
}

/// One cross of a secret and a person.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct KnowsCell {
    pub who: String,
    pub state: KnowsState,
    /// The part since when, and its name; none from the start.
    pub since_id: Option<String>,
    pub since: Option<String>,
    /// Whether it comes from a part that is not published.
    pub draft: bool,
    /// The sentence it comes from, when the secret keeps it.
    pub sentence: Option<String>,
    pub later: Option<LaterKnows>,
}

#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct KnowsSecret {
    pub id: String,
    pub name: String,
    /// The first words of its text.
    pub summary: String,
    /// One per person, in the columns' order.
    pub cells: Vec<KnowsCell>,
}

#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct WhoKnows {
    pub moments: Vec<KnowsMoment>,
    /// The part it stands at the end of; none in a work with no parts yet.
    pub moment: Option<String>,
    pub people: Vec<KnowsPerson>,
    pub secrets: Vec<KnowsSecret>,
    /// Old notebook entries about it, shown read-only until the author removes them.
    pub notes: Vec<NotebookEntry>,
}

pub(crate) fn declarations(config: &ts_rs::Config) -> [String; 7] {
    [
        KnowsMoment::decl(config),
        KnowsPerson::decl(config),
        KnowsState::decl(config),
        LaterKnows::decl(config),
        KnowsCell::decl(config),
        KnowsSecret::decl(config),
        WhoKnows::decl(config),
    ]
}
