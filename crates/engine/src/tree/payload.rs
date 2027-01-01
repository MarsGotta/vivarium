//! What the interface is told of this domain: the types it receives and sends.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::kit::payload::{InsertWords, ReviewReading, TypeInfo};
use crate::store::layout::DocumentKind;

/// What a navigator row says about its branch.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum NodeStatus {
    /// Still being written.
    Draft,
    /// Approved: its text is locked until the author unlocks it.
    Approved,
    /// Approved and given a day to be delivered.
    Scheduled,
    /// Published.
    Published,
    /// Holds no branches yet.
    Empty,
}

/// The status a branch file records.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum BranchStatus {
    /// Still being written.
    Draft,
    /// Approved: its text is locked until the author unlocks it.
    Approved,
    /// Approved and given a day to be delivered.
    Scheduled,
    /// Published.
    Published,
}

/// What the author says a tree is at. Vivarium never changes it by itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum TreeState {
    /// Loose notes.
    Idea,
    /// It is being written.
    Writing,
    /// The text is whole and is being polished.
    Reviewing,
    /// It was left on purpose.
    Paused,
    /// Nothing is left to write.
    Finished,
}

impl From<TreeState> for vivarium_core::TreeState {
    fn from(state: TreeState) -> Self {
        match state {
            TreeState::Idea => Self::Idea,
            TreeState::Writing => Self::Writing,
            TreeState::Reviewing => Self::Reviewing,
            TreeState::Paused => Self::Paused,
            TreeState::Finished => Self::Finished,
        }
    }
}

impl From<vivarium_core::TreeState> for TreeState {
    fn from(state: vivarium_core::TreeState) -> Self {
        match state {
            vivarium_core::TreeState::Idea => Self::Idea,
            vivarium_core::TreeState::Writing => Self::Writing,
            vivarium_core::TreeState::Reviewing => Self::Reviewing,
            vivarium_core::TreeState::Paused => Self::Paused,
            vivarium_core::TreeState::Finished => Self::Finished,
        }
    }
}

/// One row of the navigator.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct BranchNode {
    /// The branch's identifier, opaque to the UI.
    pub id: String,
    /// The identifier of the branch it sits in.
    pub parent_id: Option<String>,
    /// How many branches it sits inside.
    pub depth: u32,
    /// Its level.
    pub level: TypeInfo,
    /// Its label, such as «Parte (II)».
    pub label: String,
    /// How a line names it in short, «8 · Aida (III)», «Víspera · Kelly»: a numbered branch with no title of its own
    /// goes with the label of the branch it sits in.
    pub short: String,
    /// The same with less room, «8 (III)»: numbers where the levels have them.
    pub code: String,
    /// What the row says about it.
    pub status: Option<NodeStatus>,
    /// Whether what it says is settled, so that its facts are firm: published, or approved where the
    /// work comes out together.
    pub firm: bool,
    /// Whether it holds other branches.
    pub container: bool,
    /// A draft leaf that can be reordered.
    pub movable: bool,
    /// The day it is planned to be delivered, as `YYYY-MM-DD`: only for a branch of the publishable
    /// level that is not published.
    pub planned: Option<String>,
    /// The name the author gave it (`x-vivarium-name`); none when it has not been named.
    pub name: Option<String>,
    /// Its title, as the author wrote it: her name for it, a title of its own, or a label of its own.
    pub title: Option<String>,
    /// Its number as it is written («7», «II»), when its type numbers: the quiet prefix of its title.
    pub number_text: Option<String>,
    /// Whether it has a type of its own. A branch with none is a group when it holds others, a text
    /// when it does not.
    pub typed: bool,
    /// Whether its type is publishable: what is drafted, reviewed and published.
    pub publishable: bool,
    /// A folder with no `branch.md` of its own: a group with no text to open. Its file is made when
    /// the author names it or gives it a type.
    pub headless: bool,
    /// Whether it lives in a folder, so it can hold branches: its label keeps the place of the arrow
    /// whether or not something is inside it now.
    pub folder: bool,
}

/// A branch the author archived: its file stays where it is, out of the tree.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ArchivedBranch {
    /// The branch's identifier, as it was in the tree.
    pub id: String,
    /// Its level.
    pub level: TypeInfo,
    /// Its label, such as «Parte (II)».
    pub label: String,
    /// The name the author gave it, when it has one.
    pub name: Option<String>,
    /// The day it was archived, as `YYYY-MM-DD`, when the file says one.
    pub archived_on: Option<String>,
    /// Whether it holds other branches.
    pub container: bool,
}

/// What a deleted file was: a branch of the tree or a root.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum DeletedKind {
    /// A branch, with its text.
    Branch,
    /// A root: a character, a place, an object, a secret or another thing the work keeps.
    Root,
}

/// A branch or a root the author deleted: its last text stays in the version history, and the app can
/// bring it back to the place it had.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct DeletedFile {
    /// Where the file was, from the work's folder: the identifier it had.
    pub id: String,
    /// Whether it was a branch or a root.
    pub kind: DeletedKind,
    /// What it was called: its title, the name the author gave it, or its file's name.
    pub name: String,
    /// When it was deleted, in seconds since 1970.
    pub at: u32,
}

/// The tree after the author named, archived or took back a branch.
#[derive(Debug, Serialize, TS)]
pub struct TreeEdit {
    /// The branches in tree order.
    pub nodes: Vec<BranchNode>,
    /// The archived branches, newest first.
    pub archived: Vec<ArchivedBranch>,
}

/// A destination relative to the branch tree.
#[derive(Debug, Serialize, Deserialize, TS, Clone, PartialEq, Eq)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum BranchMove {
    /// Move to the previous position.
    Up,
    /// Move to the next position.
    Down,
    /// Insert before a branch of the same level.
    Before { target: String },
    /// Insert after a branch of the same level.
    After { target: String },
    /// Insert inside a branch that holds other branches.
    Into { target: String },
}

/// The resulting branch identifier and refreshed navigator rows.
#[derive(Debug, Serialize, TS)]
pub struct MovedBranch {
    /// The branch at its new position.
    pub id: String,
    /// The tree in its new order.
    pub nodes: Vec<BranchNode>,
}

/// Local context for an unfinished branch.
#[derive(Debug, Serialize, TS)]
pub struct Preparation {
    /// The plan of the enclosing branch at the kit's planning level.
    pub plan: Option<String>,
    /// The plan's item for the open part, without its name, when the plan names the part in a way the outline's
    /// reader recognises («18 (I)», «Parte (II)»).
    pub part_item: Option<String>,
    /// The kit label for the plan.
    pub plan_label: String,
    /// Roots found in the plan or the branch.
    pub roots: Vec<PreparationRoot>,
    /// The author's practice guide.
    pub practice: Option<String>,
    /// What the author practises now: the first paragraph under the guide's heading for it.
    pub practice_now: Option<String>,
    /// Whether the record of where parts moved could not be read.
    pub moves_unread: bool,
}

/// One of the work's documents that exists on disk.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct WorkDocument {
    /// The identifier that opens it as a branch does: its file name in the work.
    pub id: String,
    /// Which document it is.
    pub kind: DocumentKind,
    /// What the work calls it, when its kit or the author names it (P19: the outline is «Escaleta», «Índice» or the
    /// author's own word); none for the documents the interface names in its own words.
    pub name: Option<String>,
}

/// A work opened.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct WorkView {
    /// The work's identifier.
    pub id: String,
    /// Its title.
    pub title: String,
    /// The name of its kit.
    pub kit_name: Option<String>,
    /// The types the work's nodes may have: the kit's, and the ones the work added.
    pub types: Vec<TypeInfo>,
    /// The readings this work's kit offers under «Que la lea la IA».
    pub readings: Vec<ReviewReading>,
    /// Whether the kit tells the story's own time: only then has the work a timeline to show.
    pub story_time: bool,
    /// Whether the kit says who tells each text: a book of poems has no point of view to choose.
    pub point_of_view: bool,
    /// What the menu that inserts a block says and does in a branch, when the kit says it.
    pub insert: Option<InsertWords>,
    /// Whether only its text goes out when it is published; else all but lists of tasks, views and forms.
    pub text_only: bool,
    /// Whether it comes out in installments, each published on its own; else together, each text approved.
    pub installments: bool,
    /// The states in which a text's facts are firm here.
    pub firm_statuses: Vec<BranchStatus>,
    /// Its branches in tree order.
    pub nodes: Vec<BranchNode>,
    /// The branches the author archived, newest first.
    pub archived: Vec<ArchivedBranch>,
    /// The documents at its root that exist, in the order the navigator lists them.
    pub documents: Vec<WorkDocument>,
    /// Whether the author space keeps versions: it has a repository at its root. When it does not, no
    /// version is recorded and there is nothing to list.
    pub keeps_versions: bool,
}

/// The branch a new branch goes into.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct AddParent {
    /// The branch's identifier.
    pub id: String,
    /// Its label.
    pub label: String,
    /// Its number as it is written, empty when its type does not number.
    pub number: String,
    /// Its type.
    pub level: TypeInfo,
    /// Whether it is a folder already. A branch that is a single file becomes one when something is
    /// added inside it.
    pub folder: bool,
}

/// One thing the «Añadir rama» menu offers.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct AddOption {
    /// The branch the new one goes into; none when it goes at the top of the work.
    pub parent: Option<AddParent>,
    /// The type of the new branch; none for a branch with no type.
    pub level: Option<TypeInfo>,
    /// Whether the kit suggests this type in this place.
    pub suggested: bool,
}

/// A branch just created.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct AddedBranch {
    /// Its identifier.
    pub id: String,
    /// The identifier its parent has now: it changes when the parent was a file and became a folder.
    pub parent: Option<String>,
}

/// A root in the preparation context.
#[derive(Debug, Serialize, TS)]
pub struct PreparationRoot {
    /// The root's canonical name.
    pub name: String,
    /// Whether its name or alias appears in the plan.
    pub planned: bool,
    /// Whether its name or alias appears in the prose.
    pub mentioned: bool,
    /// Relationship labels.
    pub relationships: Vec<String>,
    /// Facts this root knows by this branch.
    pub knows: Vec<String>,
    /// Facts this root does not know at this branch.
    pub unaware: Vec<String>,
}
