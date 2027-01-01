//! What the interface is told of this domain: the types it receives and sends.

use serde::Serialize;
use ts_rs::TS;

use crate::kit::payload::Gender;
use crate::library::space::{PlannedDelivery, VersionsState};
use crate::tree::payload::TreeState;

/// A work in the library.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct WorkSummary {
    /// The work's folder name, opaque to the UI.
    pub id: String,
    /// The title in its `index.md`.
    pub title: String,
    /// The name of the work's kit.
    pub kit_name: Option<String>,
    /// The kit label of the form selected when the tree was created.
    pub form_name: Option<String>,
    /// The first line of the current state of the work.
    pub where_we_are: Option<String>,
    /// Whether a previously seen work could no longer be found.
    pub missing: bool,
    /// The day of the work's next planned delivery, as `YYYY-MM-DD`, when a branch that is not
    /// published has one. A day that has passed is kept: nothing here knows what day it is.
    pub next_planned: Option<String>,
    /// Every planned delivery of the work's branches that are not published, earliest first.
    pub deliveries: Vec<PlannedDelivery>,
    /// What the author says it is at, when they said it. A tree that says nothing is an idea.
    pub state: Option<TreeState>,
    /// Whether the author put it away.
    pub archived: bool,
    /// The day they did, as `YYYY-MM-DD`, when the file says it.
    pub archived_on: Option<String>,
    /// Whether one of its branches holds text: said only of a tree whose state nobody said.
    pub begun: bool,
    /// What its form calls its outermost branches, in the plural: «capítulos».
    pub branches: Option<String>,
    /// How many branches the outermost level holds, with its noun, such as «3 episodios».
    pub outline: Option<String>,
    /// Where the author last wrote: the labels of that branch and the ones around it, such as
    /// «Episodio 3 · Capítulo 5 · Parte (II)».
    pub following: Option<String>,
    /// The same branch as the library names it and goes back to it.
    pub followed: Option<Followed>,
    /// When the author was last in the work in Vivarium, in seconds since 1970: none when she never opened it here.
    pub opened_at: Option<u32>,
}

/// The branch where the author last wrote in a work, as the library names it: on one line, by its own title,
/// by the label its type gives its number, and when she wrote there.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Followed {
    /// The branch on one short line: «8 · Aida (III)», «Un largo invierno».
    pub short: String,
    /// The title the author gave it, when it has one.
    pub title: Option<String>,
    /// The label its type gives its number, in lower case, when its type numbers it: «parte (III)».
    pub numbered: Option<String>,
    /// The gender of its type's noun, which the article before `numbered` agrees with.
    pub gender: Gender,
    /// When she last wrote there, in seconds since 1970; 0 when nothing says.
    pub at: u32,
}

impl WorkSummary {
    pub(crate) fn missing(id: &str, title: &str) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            kit_name: None,
            form_name: None,
            where_we_are: None,
            missing: true,
            next_planned: None,
            deliveries: Vec::new(),
            state: None,
            archived: false,
            archived_on: None,
            begun: false,
            branches: None,
            outline: None,
            following: None,
            followed: None,
            opened_at: None,
        }
    }
}

/// What the app was launched on.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum SpaceStatus {
    /// No folder was given.
    None,
    /// The folder is not an author space.
    NotASpace {
        /// The folder's name.
        folder: String,
    },
    /// The folder is an author space.
    Space {
        /// The folder's name.
        folder: String,
        /// The displayed location of the author folder.
        path: String,
        /// The works it holds.
        works: Vec<WorkSummary>,
        /// Whether the space keeps versions, and whether the author was asked.
        versions: VersionsState,
    },
}
