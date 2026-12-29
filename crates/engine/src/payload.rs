//! The types that cross the boundary to the UI. They are written once here and generated for
//! TypeScript by [`crate::bindings`]; the UI never declares them again.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::comments::{Comment, CommentCard, CommentRange};

/// A stable code the UI can switch on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum ErrorCode {
    /// The folder is not an author space.
    NotASpace,
    /// A work or branch is not there.
    NotFound,
    /// The file changed outside Vivarium; nothing was written.
    ExternalEditConflict,
    /// The text could not be written; nothing was written.
    SaveFailed,
    /// The comment can no longer be applied at its original quote.
    StaleComment,
    /// The destination folder is already taken.
    FolderTaken,
    /// The branch's text is approved or published and locked; nothing was written.
    Locked,
    /// The AI is working on it; nothing changed.
    Busy,
    /// The request does not make sense.
    Invalid,
    /// A file could not be read or created.
    Io,
    /// A HEIC picture: the author can export it as JPEG.
    MediaHeic,
    /// A file that is not a picture, sound or film Vivarium shows.
    MediaUnsupported,
    /// A file over 50 MB.
    MediaTooBig,
}

/// What a failed command returns.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ApiError {
    /// The stable code.
    pub code: ErrorCode,
    /// Details for logs, never shown as they are.
    pub detail: Option<String>,
}

/// The gender of a type's noun.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum Gender {
    /// «episodio».
    Masculine,
    /// «parte».
    Feminine,
}

/// What a type's number counts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum NumberingMode {
    /// No number: its nodes are known by their title.
    None,
    /// The position among the siblings of the same type.
    Siblings,
    /// The count of nodes of the type before it, in the whole work.
    Work,
}

/// How a type writes its number.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum NumeralStyle {
    /// «Capítulo 5».
    Arabic,
    /// «Parte (II)».
    RomanParenthesized,
}

/// A type a node may have, with the words the author sees and what the app does with its nodes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct TypeInfo {
    /// The identifier written in `x-vivarium-level`.
    pub id: String,
    /// The capitalized name that starts a label.
    pub label: String,
    /// The singular noun, lower case.
    pub noun: String,
    /// The plural noun, lower case.
    pub plural: String,
    /// The noun's gender.
    pub gender: Gender,
    /// What its number counts.
    pub numbering: NumberingMode,
    /// How its number is written.
    pub numerals: NumeralStyle,
    /// Whether its nodes are published.
    pub publishable: bool,
    /// Whether its nodes hold the plan of what they contain.
    pub holds_plan: bool,
    /// Whether its nodes mark a span of days of the story.
    pub spans_days: bool,
    /// Whether its nodes are the columns of metrics, mentions and relation counts.
    pub groups: bool,
    /// Whether its nodes hold scenes.
    pub has_scenes: bool,
    /// Whether its nodes are verse: a line break is a line of the poem.
    pub verse: bool,
    /// The types suggested for what goes inside a node of this type.
    pub children: Vec<String>,
}

/// Where a type of a work comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum TypeOrigin {
    /// The kit suggests it and the work has not changed it.
    Kit,
    /// The work changed a type of the kit.
    Changed,
    /// The work added it.
    Custom,
}

/// A type in the work's settings.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct WorkType {
    /// The type.
    pub info: TypeInfo,
    /// Where it comes from.
    pub origin: TypeOrigin,
    /// How many branches have it.
    pub in_use: u32,
}

/// The types a work's branches may have.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct WorkTypes {
    /// The kit's types and the work's own, in the order the kit gives them and the work's after.
    pub types: Vec<WorkType>,
}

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
    pub deliveries: Vec<crate::space::PlannedDelivery>,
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
        versions: crate::space::VersionsState,
    },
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

/// The documents a work keeps at its root, besides its branches and roots.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum DocumentKind {
    /// `zeed.md`: the idea the work grows from.
    Zeed,
    /// `tone.md`: how the work sounds.
    Tone,
    /// `outline.md`: the plan of what is to come.
    Outline,
    /// `where-we-are.md`: where the work stands.
    WhereWeAre,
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

/// What the kit gives the menu that inserts a block in a branch.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, serde::Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct InsertWords {
    /// The title of the first group, such as «Para la historia».
    pub group: String,
    /// Whether a hyphen that opens a paragraph is a line of dialogue rather than a list.
    #[serde(default)]
    pub dash: bool,
}

/// What came of asking to save a named version.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum NamedOutcome {
    /// The version was recorded.
    Saved,
    /// The branch already has a version with that name.
    NameTaken,
    /// The space keeps no versions.
    NotKept,
    /// Git was busy, so nothing was recorded: asking again may work.
    Busy,
}

/// A version that changed a branch's file.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct VersionInfo {
    /// A token for the version, opaque to the UI: it is never shown.
    pub id: String,
    /// When it was made, in seconds since 1970.
    pub at: u32,
    /// Its name: the first line of its message.
    pub subject: String,
    /// Whether Vivarium recorded it by itself, after a pause, at a close or on leaving. When not, it
    /// has a name of its own.
    pub automatic: bool,
}

/// What the Versions tab lists for a branch.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct VersionList {
    /// When the branch's file last changed, in seconds since 1970.
    pub modified_at: u32,
    /// The versions that changed the branch's file, newest first.
    pub versions: Vec<VersionInfo>,
    /// Whether some text the author saved is in no version, because the branch it was saved on was
    /// switched away from, or gone, before the pause and could not take it without risk.
    pub left_out: bool,
}

/// A version of a branch, as blocks: what reading a version shows.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct VersionText {
    /// A token for the version, opaque to the UI: it is never shown.
    pub id: String,
    /// The version's prose, as the editor holds it.
    pub blocks: Vec<Block>,
}

/// A stretch of text with its marks.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Run {
    /// The text.
    pub text: String,
    /// Whether it is bold.
    pub bold: bool,
    /// Whether it is italic.
    pub italic: bool,
    /// Whether it is struck through.
    #[serde(default)]
    pub strike: bool,
    /// Whether it is inline code.
    #[serde(default)]
    pub code: bool,
    /// Where it links to, when it is the text of a link.
    #[serde(default)]
    pub link: Option<String>,
}

/// What a list holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum RichList {
    /// Items marked with a bullet.
    Bullet,
    /// Numbered items.
    Ordered,
    /// Items with a box to tick.
    Task,
}

/// How a table column is aligned.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum RichAlign {
    /// Not aligned.
    None,
    /// To the left.
    Left,
    /// Centred.
    Center,
    /// To the right.
    Right,
}

/// One item of a list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct RichItem {
    /// Whether the item is done, for a task list.
    pub checked: Option<bool>,
    /// What the item holds: a paragraph first, then whatever nests under it.
    pub content: Vec<RichBlock>,
}

/// A heading, list, quote, table or code block, or a paragraph inside one.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(
    tag = "type",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum RichBlock {
    /// A paragraph of a list item or a quote.
    Paragraph {
        /// Its text.
        runs: Vec<Run>,
    },
    /// A stanza of verse: its text holds a newline between one line and the next.
    Verse {
        /// Its text.
        runs: Vec<Run>,
    },
    /// A heading.
    Heading {
        /// Its level, 1 to 6.
        level: u8,
        /// Its text.
        runs: Vec<Run>,
    },
    /// A list.
    List {
        /// Bullet, ordered or task.
        list: RichList,
        /// The number its first item carries, for an ordered list.
        start: u32,
        /// Its items.
        items: Vec<RichItem>,
    },
    /// A quote, or a notice.
    Quote {
        /// The kind a notice names, such as `NOTE`; none for a quote.
        notice: Option<String>,
        /// What it quotes.
        content: Vec<RichBlock>,
    },
    /// A block that folds.
    Details {
        /// The line that stays in sight, in plain words.
        summary: Vec<Run>,
        /// What it folds away.
        content: Vec<RichBlock>,
    },
    /// A table.
    Table {
        /// The alignment of each column.
        align: Vec<RichAlign>,
        /// The header cells.
        header: Vec<Vec<Run>>,
        /// The body rows.
        rows: Vec<Vec<Vec<Run>>>,
    },
    /// A fenced code block.
    Code {
        /// The language.
        info: String,
        /// The code.
        text: String,
    },
}

/// One block of a branch's prose.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum Block {
    /// Prose the editor shows and edits.
    Paragraph {
        /// The block's identifier.
        id: String,
        /// Its text.
        runs: Vec<Run>,
    },
    /// A heading, list, quote, table or code block, shown formatted and edited as such.
    Rich {
        /// The block's identifier.
        id: String,
        /// The block.
        node: RichBlock,
    },
    /// A picture, sound or film on its own line.
    Media {
        /// The block's identifier.
        id: String,
        /// What the file is.
        file_kind: MediaBlockKind,
        /// The alt text of a picture, the caption of a sound or film.
        text: String,
        /// The path as the line writes it, relative to the document.
        path: String,
    },
    /// A block the editor cannot model: read-only and kept as it was.
    Fixed {
        /// The block's identifier.
        id: String,
        /// Its source text.
        text: String,
        /// Whether it is a thematic break.
        rule: bool,
    },
}

/// What a media file is, which decides how its block is shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum MediaBlockKind {
    /// Shown as a picture.
    Image,
    /// Shown with an audio player.
    Audio,
    /// Shown with a video player.
    Video,
}

impl Block {
    /// The block's identifier.
    #[must_use]
    pub fn id(&self) -> &str {
        match self {
            Block::Paragraph { id, .. }
            | Block::Rich { id, .. }
            | Block::Media { id, .. }
            | Block::Fixed { id, .. } => id,
        }
    }

    /// The edit an editor that changed nothing sends for this block.
    #[must_use]
    pub fn unchanged_edit(self) -> BlockEdit {
        match self {
            Block::Paragraph { id, runs } => BlockEdit::Paragraph { id: Some(id), runs },
            Block::Rich { id, node } => BlockEdit::Rich { id: Some(id), node },
            Block::Media {
                id,
                file_kind,
                text,
                path,
            } => BlockEdit::Media {
                id,
                file_kind,
                text,
                path,
            },
            Block::Fixed { id, text, .. } => BlockEdit::Fixed { id, text },
        }
    }
}

/// A branch opened.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct BranchView {
    /// The branch's identifier.
    pub id: String,
    /// Its level.
    pub level: TypeInfo,
    /// Its label.
    pub label: String,
    /// How a sentence names it: its type's noun, its number and its title.
    pub reference: String,
    /// The labels from the outermost branch to this one.
    pub trail: Vec<String>,
    /// The status its file records.
    pub status: Option<BranchStatus>,
    /// The day it is planned to be delivered, as `YYYY-MM-DD`, when its file holds one.
    pub planned: Option<String>,
    /// The day it was published, as `YYYY-MM-DD`, when its file holds one.
    pub published_on: Option<String>,
    /// Whether its text is locked: approved, scheduled or published text changes only after the
    /// author unlocks it.
    pub locked: bool,
    /// Whether its text changed after it was approved, and she has not said yet what it is now.
    pub reopened: bool,
    /// Whether this branch is the kit’s publishable level.
    pub publishable: bool,
    /// Its prose.
    pub blocks: Vec<Block>,
    /// The header image above its text, when it has one: no part of the prose.
    pub cover: Option<crate::engine::PartCoverView>,
    /// Reading time of the saved prose in minutes.
    pub reading_minutes: u32,
    /// A token for the bytes read, opaque to the UI.
    pub revision: String,
    /// When the file last changed, in seconds since 1970.
    pub modified_at: u32,
    /// Review cards, absent if the leaves could not be read.
    pub comments: Option<Vec<CommentCard>>,
    /// The scenes of the prose, in order; a part with no scene break is one scene.
    pub scenes: Vec<crate::scenes::SceneInfo>,
}

/// What "Dónde estamos" says, and how it came to say it.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct WhereWeAre {
    /// The prose of `where-we-are.md` after its front matter.
    pub text: String,
    /// Whether a finished cycle close wrote it and the file is still as that close saved it; when
    /// not, it was edited.
    pub closed: bool,
    /// When it was written or last edited, in seconds since 1970.
    pub at: u32,
}

/// The branch to follow: where the author last wrote.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Follow {
    /// The branch's identifier.
    pub branch_id: String,
    /// Its level.
    pub level: TypeInfo,
    /// Its label, such as «Parte (II)».
    pub label: String,
    /// How a sentence names it: its type's noun, its number and its title, such as «parte II «Marea»».
    pub reference: String,
    /// When its file last changed, in seconds since 1970.
    pub modified_at: u32,
}

/// What opening a work offers to pick up: where the work stands and the branch to follow.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Resume {
    /// "Dónde estamos", when the work has it.
    pub where_we_are: Option<WhereWeAre>,
    /// The branch whose file changed last, when the work has a branch.
    pub follow: Option<Follow>,
}

/// What the editor holds for one block.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, TS)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum BlockEdit {
    /// A paragraph.
    Paragraph {
        /// The block's identifier.
        id: Option<String>,
        /// Its text.
        runs: Vec<Run>,
    },
    /// A heading, list, quote, table or code block.
    Rich {
        /// The block's identifier.
        id: Option<String>,
        /// The block as the editor holds it.
        node: RichBlock,
    },
    /// A picture, sound or film on its own line.
    Media {
        /// The block's identifier.
        id: String,
        /// What the file is.
        file_kind: MediaBlockKind,
        /// The alt text of a picture, the caption of a sound or film.
        text: String,
        /// The path as the line writes it.
        path: String,
    },
    /// A block the editor cannot model, with the text the editor holds for it.
    Fixed {
        /// The block's identifier.
        id: String,
        /// The block's text as the editor holds it.
        text: String,
    },
    /// A copy of a block the editor cannot model, which the author asked for from the block's menu.
    NewFixed {
        /// The copy's identifier.
        id: String,
        /// The copy's text.
        text: String,
    },
    /// A block the editor cannot model that the author asked to take away from the block's menu.
    Removed {
        /// The identifier of the block that goes.
        id: String,
    },
}

/// What a successful save returns.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct SaveReceipt {
    /// A token for the bytes now on disk.
    pub revision: String,
    /// Reading time of the saved prose in minutes.
    pub reading_minutes: u32,
    /// What this save made of a part she had approved: a draft when it changed its text, approved again when it put it back as it
    /// was; none when its state is the same.
    pub status: Option<BranchStatus>,
}

/// What setting or clearing the planned delivery date of the open branch returns.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct PlannedReceipt {
    /// A token for the bytes now on disk.
    pub revision: String,
    /// The day the branch is planned to be delivered now, as `YYYY-MM-DD`, when it has one.
    pub planned: Option<String>,
}

/// Result of writing both clipboard flavors for a branch.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct CopyReceipt {
    /// Reading time in minutes.
    pub minutes: u32,
    /// Whether the copy was recorded in the work's decision log.
    pub recorded: bool,
    /// The blocks that stay in Vivarium and were not copied, by kind.
    pub left: Vec<LeftBlock>,
    /// Whether all of them do go in the HTML and the PDF.
    pub in_files: bool,
}

/// The blocks of one kind the copy for publishing left out.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct LeftBlock {
    /// What they are.
    pub kind: WorkBlockKind,
    /// How many there are.
    pub count: u32,
}

/// What a block that is not published is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum WorkBlockKind {
    /// A list of tasks.
    Tasks,
    /// A block that folds.
    Fold,
    /// A notice.
    Notice,
    /// A table.
    Table,
    /// A picture.
    Image,
    /// Several pictures in a row.
    Gallery,
    /// A film.
    Video,
    /// A sound.
    Audio,
    /// A file beside the document.
    File,
    /// A link alone on its line.
    Link,
    /// A link to another branch or document, alone on its line.
    Reference,
    /// Code.
    Code,
    /// A view of the work's roots.
    View,
    /// A chart.
    Chart,
    /// One figure with its words.
    Figure,
    /// A diagram.
    Diagram,
    /// A form.
    Form,
}

/// Every kind with the core's own, in one place.
const WORK_BLOCKS: [(vivarium_core::WorkBlock, WorkBlockKind); 17] = {
    use vivarium_core::WorkBlock as Core;
    [
        (Core::Tasks, WorkBlockKind::Tasks),
        (Core::Fold, WorkBlockKind::Fold),
        (Core::Notice, WorkBlockKind::Notice),
        (Core::Table, WorkBlockKind::Table),
        (Core::Image, WorkBlockKind::Image),
        (Core::Gallery, WorkBlockKind::Gallery),
        (Core::Video, WorkBlockKind::Video),
        (Core::Audio, WorkBlockKind::Audio),
        (Core::File, WorkBlockKind::File),
        (Core::Link, WorkBlockKind::Link),
        (Core::Reference, WorkBlockKind::Reference),
        (Core::Code, WorkBlockKind::Code),
        (Core::View, WorkBlockKind::View),
        (Core::Chart, WorkBlockKind::Chart),
        (Core::Figure, WorkBlockKind::Figure),
        (Core::Diagram, WorkBlockKind::Diagram),
        (Core::Form, WorkBlockKind::Form),
    ]
};

impl WorkBlockKind {
    /// The kind the interface names for the core's own; none for one it has no name for.
    pub(crate) fn of(kind: vivarium_core::WorkBlock) -> Option<Self> {
        WORK_BLOCKS
            .iter()
            .find_map(|(core, named)| (*core == kind).then_some(*named))
    }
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

/// The open branch's file changed on disk in a way Vivarium did not write.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct OutsideChange {
    /// The work.
    pub work_id: String,
    /// The branch.
    pub branch_id: String,
    /// When the file last changed, in seconds since 1970.
    pub modified_at: u32,
}

/// Which of the five norm slips a warning is about.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum NormKind {
    /// A dialogue line opening with `-` or `--` instead of an em dash.
    Dash,
    /// A pair of straight double quotes instead of «».
    Quotes,
    /// A question or an exclamation that never opens with ¿ or ¡.
    Opening,
    /// Three dots instead of an ellipsis.
    Dots,
    /// Two or more spaces between two words.
    Space,
}

/// One replacement of a norm fix, placed on the block's shown text in UTF-16 code units.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct NormPiece {
    /// Where the replacement starts in the block's shown text.
    pub start: u32,
    /// Where it ends.
    pub end: u32,
    /// The text that goes there.
    pub replacement: String,
}

/// One norm slip as the panel and the editor read it. The panel gives one back to fix it alone, and it is found again by what it is:
/// its block, its kind, where it is marked and what would replace it.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct NormSlip {
    /// The block the slip is in.
    pub block_id: String,
    /// Which slip it is.
    pub kind: NormKind,
    /// Where the underline starts in the block's shown text, in UTF-16 code units.
    pub mark_start: u32,
    /// Where the underline ends.
    pub mark_end: u32,
    /// The replacements that fix it.
    pub pieces: Vec<NormPiece>,
}

/// What a norm check found: the bytes it read and the slips in them.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct NormReport {
    /// A token for the bytes the check read, opaque to the UI.
    pub revision: String,
    /// The slips, in the order the blocks hold them.
    pub slips: Vec<NormSlip>,
    /// The craft of the same bytes: rhythm, dialogue and what repeats. Computed from the text alone,
    /// so no index is written.
    pub craft: crate::IndexedCraft,
    /// Whether the check was written to the work's decision log. The check shows either way; when
    /// it was not, the panel says so.
    pub recorded: bool,
}

/// What the publish dialog tells the author before they confirm.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct PublishInfo {
    /// How many of the branch's comments are open.
    pub open_comments: u32,
    /// How many minutes the branch's prose takes to read.
    pub reading_minutes: u32,
    /// The facts this part establishes that go from draft to firm with it, worded by the kit.
    pub facts: Vec<String>,
    /// The header image of the part, which is uploaded by hand where the work is published: it is never in the copied text.
    pub cover: Option<crate::engine::PartCoverView>,
}

/// What confirming the publish dialog did.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum PublishOutcome {
    /// The mark was written to the branch's file.
    Marked,
    /// The branch already said it was published: nothing was written.
    AlreadyPublished,
}

/// What marking a branch as published returns.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct PublishReceipt {
    /// What was done.
    pub outcome: PublishOutcome,
    /// A token for the bytes now on disk, opaque to the UI.
    pub revision: String,
    /// Reading time of the saved prose in minutes.
    pub reading_minutes: u32,
    /// The file's prose when it changed outside and must be shown in place of the old text.
    pub blocks: Option<Vec<Block>>,
    /// The comments when a different revision has to be shown.
    pub comments: Option<Vec<CommentCard>>,
}

/// A comment that an agent left on a branch.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct CommentCreated {
    /// The work.
    pub work_id: String,
    /// The branch the comment is anchored in.
    pub branch_id: String,
    /// The saved comment.
    pub comment: Comment,
}

impl From<&vivarium_core::NodeType> for TypeInfo {
    fn from(kind: &vivarium_core::NodeType) -> Self {
        TypeInfo {
            id: kind.id.clone(),
            label: kind.label.clone(),
            noun: kind.noun.clone(),
            plural: kind.plural.clone(),
            gender: match kind.gender {
                vivarium_core::Gender::Masculine => Gender::Masculine,
                vivarium_core::Gender::Feminine => Gender::Feminine,
            },
            numbering: match kind.numbering.mode {
                vivarium_core::NumberingMode::None => NumberingMode::None,
                vivarium_core::NumberingMode::Siblings => NumberingMode::Siblings,
                vivarium_core::NumberingMode::Work => NumberingMode::Work,
            },
            numerals: match kind.numbering.numerals {
                vivarium_core::Numerals::Arabic => NumeralStyle::Arabic,
                vivarium_core::Numerals::RomanParenthesized => NumeralStyle::RomanParenthesized,
            },
            publishable: kind.publishable,
            holds_plan: kind.holds_plan,
            spans_days: kind.spans_days,
            groups: kind.groups,
            has_scenes: kind.has_scenes,
            verse: kind.verse,
            children: kind.children.clone(),
        }
    }
}

/// The connection that the official Claude Code CLI reports.
#[derive(Debug, Clone, Deserialize, Serialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum ClaudeStatus {
    Missing,
    Outdated,
    SignedOut,
    Connected { account: Option<String> },
    Error,
}

/// The authentication mode reported by the official Codex CLI.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum CodexStatus {
    Missing,
    SignedOut,
    Connected,
    Expired,
    Error,
}

/// The provider running the prepublication consistency phase.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum ConsistencyProvider {
    Codex,
    Claude,
}

/// One of the readings the author can ask the AI for (P8): some of the kit's lenses under one name.
#[derive(Debug, Clone, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ReviewReading {
    pub id: String,
    pub label: String,
    /// What it looks for, in the kit's words.
    pub about: String,
    /// Whether it is chosen until the author says otherwise.
    #[serde(default)]
    pub chosen: bool,
    pub lenses: Vec<String>,
    /// The labels its comments carry on disk.
    #[serde(default)]
    pub labels: Vec<crate::comments::CommentLabel>,
}

/// A lens of the kit: one thing a run looks for.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ReviewLens {
    pub id: String,
    /// The lens is the copy-editing pass, which leaves alone what the fixed rules already say.
    #[serde(default)]
    pub at_check: bool,
    /// The lens reads the work's facts against the part. A kit with none has no such reading.
    #[serde(default)]
    pub consistency: bool,
}

/// A stage derived from Claude's protocol, without passing raw model output to the interface.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum ReviewStage {
    /// A review stopped at the author’s request.
    Cancelled,
    ReadingBranch,
    ReadingContext,
    Reviewing,
    Done,
    Missing,
    Outdated,
    SignedOut,
    McpUnavailable,
    /// The part under review could not be read, even when the model read it once more.
    Unreadable,
    UsageLimit,
    IntegrityError,
    Error,
}

/// The saved revision and UTF-16 ranges the author chose to review.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ReviewSelection {
    pub revision: String,
    pub ranges: Vec<CommentRange>,
}

/// A reply to an open comment, or a request to send a message already stored with it.
#[derive(Debug, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct DiscussionRequest {
    pub revision: String,
    pub id: String,
    pub text: Option<String>,
}

/// Why the consistency check was made by Claude.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum SameModelReason {
    /// Codex is not installed or not signed in.
    CodexOff,
    /// Codex's ChatGPT session expired.
    CodexExpired,
    /// Codex was started and could not finish.
    CodexFailed,
    /// The author chose Claude for the consistency check.
    Chosen,
}

/// Progress belongs to the branch that started the run, even while the author navigates.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ReviewProgress {
    pub work_id: String,
    pub branch_id: String,
    pub stage: ReviewStage,
    pub comment_id: Option<String>,
    pub lens: Option<String>,
    pub comments_by_lens: Vec<u32>,
    /// Which of the kit's readings this is, when the author asked for one.
    pub reading: Option<String>,
    pub provider: Option<ConsistencyProvider>,
    pub fallback: bool,
    /// The run is the independent second reading before a part is approved.
    pub second_reading: bool,
    /// Why Claude did the consistency check, when it did; the check is then by the model that may
    /// have written the text.
    pub same_model_reason: Option<SameModelReason>,
    /// When the usage limit that stopped the review is lifted, in seconds since 1970, when Claude said.
    #[ts(type = "number | null")]
    pub reset_at: Option<u64>,
}

/// A root type and its template, supplied by the work's kit.
#[derive(Debug, Clone, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct RootType {
    #[serde(default, skip_serializing)]
    #[ts(skip)]
    pub(crate) tracks_return: bool,
    /// What a root of this type is in a scene: «present» (a character) or «place».
    #[serde(default, skip_serializing)]
    #[ts(skip)]
    pub(crate) scene_role: Option<String>,
    /// Whether roots of this type are the work's working memory, kept in the notebook, not what the
    /// text names.
    #[serde(default, skip_serializing)]
    #[ts(skip)]
    pub(crate) notebook: bool,
    /// Whether the kind is kept for the roots of it, and never offered for a new one.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    #[ts(optional, as = "Option<bool>")]
    pub unlisted: bool,
    /// The OKF type name.
    pub id: String,
    /// Singular and plural labels shown in the app.
    pub label: String,
    /// The navigator's group heading.
    pub plural: String,
    /// The icon shown in the navigator and card.
    pub icon: String,
    /// The icon the head of one of its roots shows in place of initials, when it is not a person (a secret's key).
    #[serde(default)]
    pub avatar: Option<String>,
    /// The heading the navigator gathers this type under with the other types that name the same one («Hilos y arcos»); each
    /// keeps its own icon. Without it the type stands under its plural.
    #[serde(default)]
    pub navigator_group: Option<String>,
    /// The folder under the work's roots directory.
    pub folder: String,
    /// The fields drawn by the template.
    pub fields: Vec<RootField>,
    /// The hint in the empty prose area.
    pub prose_hint: String,
    /// The appearance of a node in the map.
    #[serde(default)]
    pub map_style: MapStyle,
    /// Whether a type starts hidden in the general map's filters.
    #[serde(default)]
    pub map_hidden: bool,
    /// Where the roots of this type stand in the list of metrics, after those of the types that are relationship members (people):
    /// the lower first. A type without it stands after those that have one, in the kit's order.
    #[serde(default)]
    pub metrics_rank: Option<u32>,
    /// Whether roots of this type can be what a relationship is between.
    #[serde(default)]
    pub relation_member: bool,
    /// Whether this is the type that joins two roots with a label.
    #[serde(default)]
    pub relation: bool,
    /// The words the map suggests for a line from a root of this type to a character («vive aquí»).
    #[serde(default)]
    pub link_labels: Vec<String>,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum MapStyle {
    #[default]
    Plain,
    Shaded,
    Dashed,
}

/// One field in a root template.
#[derive(Debug, Clone, Deserialize, Serialize, TS)]
pub struct RootField {
    /// The OKF key at the top level of the front matter.
    pub key: String,
    /// The card label.
    pub label: String,
    /// Guidance for a new root.
    pub hint: String,
    /// A sequence of strings or mappings.
    #[serde(default)]
    pub structured: bool,
    /// Whether this structured field accepts manual edits.
    #[serde(default)]
    pub editable: bool,
    /// The named columns to show together for each record.
    #[serde(default)]
    pub columns: Vec<String>,
    /// Labels for the editable columns.
    #[serde(default, rename = "columnLabels")]
    pub column_labels: Vec<String>,
    /// Documents suggested in each editable column.
    #[serde(default)]
    pub references: Vec<RootReference>,
    /// Text between the columns of a record.
    pub separator: Option<String>,
    /// The other names a table in the root's text gives this field («rol» for «Papel»).
    #[serde(default, skip_serializing)]
    #[ts(skip)]
    pub(crate) words: Vec<String>,
    /// The name of the property this field is read as; its label when the kit names none.
    #[serde(default)]
    pub(crate) property: Option<String>,
    /// How the field was written before properties, when it is not plain words: «knowers»,
    /// «unaware», «members», «uses» or «label».
    #[serde(default, skip_serializing)]
    #[ts(skip)]
    pub(crate) old: Option<String>,
    /// What the property holds, when the way the field is written does not say it.
    #[serde(default, skip_serializing)]
    #[ts(skip)]
    pub(crate) holds: Option<String>,
}

/// A kind of document a root field can refer to.
#[derive(Debug, Clone, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum RootReference {
    /// Another root in the work.
    Root,
    /// A branch in the work.
    Branch,
}

/// A root in the navigator, including the fallback for unreadable front matter.
#[derive(Debug, Clone, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct RootSummary {
    /// The root's identifier within the work.
    pub id: String,
    /// Revision seen when listing the root, used to guard a move.
    pub revision: String,
    /// Type from the file or the folder when the file is unreadable.
    pub type_id: String,
    /// The title or file stem.
    pub name: String,
    /// Names that are also searchable.
    pub aliases: Vec<String>,
    /// Names kept when the title changed.
    pub former_names: Vec<String>,
    /// Aliases that are a whole word of a person's name (a house called by its family's surname) and that
    /// the author has not kept in Salud: they count no mentions until she decides.
    #[serde(default)]
    pub uncounted_aliases: Vec<String>,
    /// The work-relative group folder, when this root is grouped.
    pub group_id: Option<String>,
    /// The position among siblings, if explicitly ordered.
    pub order: Option<u32>,
    /// The header could not be read.
    pub malformed: bool,
    /// The author marked the root obsolete: it stays on disk, out of mentions, the map and the metrics.
    #[serde(default)]
    pub deprecated: bool,
    /// The root's picture, relative to the root file, when it has one: what the lists and the map show in
    /// place of its type's icon.
    #[serde(default)]
    pub picture: Option<String>,
}

/// A named subfolder of a root type.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct RootGroup {
    /// The directory's work-relative identifier.
    pub id: String,
    /// The type whose roots this directory holds.
    pub type_id: String,
    /// The group's display name.
    pub name: String,
}

/// The root types and roots in a work.
#[derive(Debug, Clone, Serialize, TS)]
pub struct RootCatalogue {
    /// Types in the kit's order.
    pub types: Vec<RootType>,
    /// Files in name order.
    pub roots: Vec<RootSummary>,
    /// Groups, including empty ones, read from the type folders.
    pub groups: Vec<RootGroup>,
}

/// A relationship a root is a member of, as its own file says: for the column of connections, with no map to build.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct RootRelation {
    /// The relationship's root.
    pub relation_id: String,
    /// The other member of the pair.
    pub other_id: String,
    /// The words it is drawn with, when its file gives some.
    pub label: Option<String>,
}

/// One root metadata value, separate from the prose.
#[derive(Debug, Clone, Serialize, TS)]
pub struct RootValue {
    /// The field's definition from the template.
    pub field: RootField,
    /// Values for this field as shown in the card.
    pub values: Vec<String>,
    /// Structured values, with one entry per item and one cell per declared column.
    pub records: Vec<Vec<RootCell>>,
    /// Whether this value can be changed independently.
    pub editable: bool,
    /// Whether the values come from the data sheet the root's text opens with, not from its header: shown,
    /// never rewritten.
    #[serde(rename = "fromText")]
    #[ts(rename = "fromText")]
    pub from_text: bool,
    /// For one of the author's own fields (a row of her data sheet no field of the kit answers to), where it
    /// stands in her list; none for a field of the kit.
    pub own: Option<usize>,
}

/// A root record cell in source and display form.
#[derive(Debug, Clone, Serialize, TS)]
pub struct RootCell {
    /// The original decoded value, if present.
    pub value: Option<String>,
    /// The title of a referenced document or the value itself.
    pub label: String,
    /// Whether the cell can be edited independently.
    pub editable: bool,
}

/// The open root's card and editable prose.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct RootView {
    /// Its navigator summary.
    pub summary: RootSummary,
    /// Its OKF status, when the file is readable.
    pub status: Option<String>,
    /// Whether aliases can be appended to the header.
    pub alias_editable: bool,
    /// Card rows in the template's order.
    pub fields: Vec<RootValue>,
    /// The editor's blocks.
    pub blocks: Vec<Block>,
    /// The read-only text for a malformed root.
    pub unreadable: Option<String>,
    /// The file token a save must match.
    pub revision: String,
    /// Why the header cannot be used, when the root is malformed.
    pub fault: Option<crate::roots::RootFault>,
    /// The day the author confirmed the root, when they did.
    pub verified_at: Option<String>,
    /// How the root goes to the editorial team in a chat turn.
    pub context: RootContext,
    /// Whether the text opens with a data sheet (a table or list) whose keys are fields of the card: the card shows
    /// those values, so the page may leave the sheet folded away. The text itself is never touched.
    pub sheet: bool,
    /// The originals the root replaces, where the author kept them before they were brought in: its sources in
    /// the work's archive, relative to the archive («biblia/04-nora.md»).
    pub replaces: Vec<String>,
    /// Its cover, the words of its picture and its gallery.
    pub media: crate::roots::RootMedia,
}

/// How a root goes to the editorial team: in every turn, only when the open part names it (the
/// default), or never.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum RootContext {
    Always,
    Detected,
    Never,
}

impl RootContext {
    /// What a root's header says, with the default for anything else.
    #[must_use]
    pub fn of(word: &str) -> Self {
        match word {
            "always" => Self::Always,
            "never" => Self::Never,
            _ => Self::Detected,
        }
    }

    /// The word the header holds.
    #[must_use]
    pub fn word(self) -> &'static str {
        match self {
            Self::Always => "always",
            Self::Detected => "detected",
            Self::Never => "never",
        }
    }
}

/// One field edited by the author.
#[derive(Debug, Deserialize, TS)]
pub struct RootFieldEdit {
    /// The field's kit key.
    pub key: String,
    /// The new text.
    pub value: String,
}

/// Edits to one structured field item.
#[derive(Debug, Deserialize, TS)]
pub struct RootRecordEdit {
    /// The field's kit key.
    pub key: String,
    /// The item's position in the sequence. A position at the end appends it.
    pub row: usize,
    /// String values for the changed cells. Null leaves a cell as it is.
    pub values: Vec<Option<String>>,
}

/// A batch of edits made during one pause.
#[derive(Debug, Default, Deserialize, TS)]
pub struct RootEdits {
    /// The prose blocks, when the author edited them.
    pub blocks: Option<Vec<BlockEdit>>,
    /// The changed scalar fields.
    pub fields: Vec<RootFieldEdit>,
    /// The changed list items.
    pub records: Vec<RootRecordEdit>,
    /// Aliases explicitly added to the root.
    pub aliases: Vec<String>,
    /// Aliases she took off this root; another root that has the same one keeps it.
    #[serde(default)]
    #[ts(optional)]
    pub dropped: Option<Vec<String>>,
    /// Whether the author created the root with what the AI proposed in the form, so saving it also stamps `verified:` that day.
    #[serde(default)]
    #[ts(optional)]
    pub confirm: Option<bool>,
}

impl RootEdits {
    /// Whether there is anything to save.
    pub(crate) fn says_something(&self) -> bool {
        self.blocks.is_some() || self.says_of_header()
    }

    /// Whether anything of the root's header changes.
    pub(crate) fn says_of_header(&self) -> bool {
        !self.fields.is_empty()
            || !self.records.is_empty()
            || !self.aliases.is_empty()
            || !self.dropped_aliases().is_empty()
    }

    /// The aliases to take off the root.
    pub(crate) fn dropped_aliases(&self) -> &[String] {
        self.dropped.as_deref().unwrap_or_default()
    }
}

/// The published branch and proposals displayed in its cycle close.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct CycleClose {
    /// The branch's recorded publication date, when present.
    pub published: Option<String>,
    /// The label of the branch's immediate parent, when it has one.
    pub parent: Option<String>,
    /// The subject of the close's named version.
    pub version: String,
    /// Whether the space keeps versions.
    pub keeps_versions: bool,
    /// Whether an existing close can be resumed without another run.
    pub prepared: bool,
    /// The kit's name for the plan of the episode, when the kit has one.
    pub plan_label: Option<String>,
    /// The proposals received so far.
    pub proposals: Vec<CloseProposal>,
}

/// What a close proposal changes.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum CloseKind {
    /// A root's text, or the work's where-we-are.
    #[default]
    Root,
    /// The plan of the part's episode: what is still to decide.
    Plan,
    /// One dated entry in the practice log of the author space.
    Practice,
    /// What a character moves in the part, written in the part's own front matter.
    Function,
    /// Someone who finds something out in the part, written in that root's «Quién lo sabe».
    Discovery,
}

/// Who finds out what a discovery proposal is about, and how far.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct FoundOut {
    /// As the root's header writes the person: a path from the root, or `reader`.
    pub who: String,
    /// The person's name; none for who reads.
    pub name: Option<String>,
    /// Whether they know it now, rather than only suspect it.
    pub knows: bool,
    /// The note that links the sentence to the part.
    pub note: String,
}

/// An exact edit proposed for the author to decide.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct CloseProposal {
    /// Identifies this proposal in the close and the decision log.
    pub id: String,
    /// Work-relative file identifier.
    pub target: String,
    /// The root's title, when this proposal is for a root.
    pub title: Option<String>,
    /// The root's type label, when known to the kit.
    pub root_type: Option<String>,
    /// The heading surrounding the quote, when present.
    pub section: Option<String>,
    /// Exact saved text that the replacement would change.
    pub quote: String,
    /// The replacement initially proposed by the agent.
    pub replacement: String,
    /// The author's replacement when they edited and accepted the proposal.
    pub edited: Option<String>,
    /// The author's decision, if any.
    pub status: CloseStatus,
    /// What the proposal changes in the author's voice, when it is a voice proposal.
    #[serde(default)]
    pub voice: Option<VoiceChange>,
    /// What the proposal changes.
    #[serde(default)]
    pub kind: CloseKind,
    /// For a plan proposal, what is still left to decide, as the card shows it.
    #[serde(default)]
    pub note: Option<String>,
    /// For a discovery proposal, who finds it out.
    #[serde(default)]
    pub found: Option<FoundOut>,
    /// The AI whose run proposed it, as its conversations name it; none in a close that did not keep it.
    #[serde(default)]
    pub by: Option<String>,
}

/// Which of the two voices a change moves.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum VoiceToward {
    /// A trait of how the author writes today.
    Current,
    /// A gap between the current voice and the ideal one.
    Ideal,
}

/// A change to the voice that a cycle close proposes, quoting a passage of the part.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct VoiceChange {
    /// The voice it moves.
    pub toward: VoiceToward,
    /// The kind of writing, as the kit names it.
    pub kind: String,
    /// The name of that kind of writing, as shown to the author.
    pub kind_name: String,
    /// The part of the quote the author would cut, for a gap.
    pub cut: Option<String>,
    /// The title of the work the quote comes from.
    pub work: String,
    /// Where in the work the quote is.
    pub place: String,
    /// «Cómo es», when the proposal describes a trait.
    #[serde(default)]
    pub how: Option<String>,
    /// The name of the trait it would change; none for a new one.
    #[serde(default)]
    pub replaces: Option<String>,
    /// More passages that explain it, each with the part the author cut, when there is one.
    #[serde(default)]
    pub also: Vec<VoiceQuote>,
    /// Who proposed it, as the author knows them.
    #[serde(default)]
    pub agent: Option<String>,
}

/// A passage that explains a proposal.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct VoiceQuote {
    /// The exact words of the part.
    pub quote: String,
    /// What of them the author would cut.
    pub cut: Option<String>,
}

/// A passage the author marked as theirs.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct VoicePassage {
    /// The exact text.
    pub text: String,
    /// The work it came from.
    pub work: String,
    /// Where in the work, as the kit's compact labels give it.
    pub place: String,
    /// The day, as `YYYY-MM-DD`.
    pub date: String,
    /// What the author likes about it; empty when they have not said.
    pub note: String,
    /// The link the file keeps to it.
    #[serde(skip)]
    #[ts(skip)]
    pub link: Option<String>,
    /// The part it was taken from, when it can be found.
    pub at: Option<VoicePlace>,
}

/// The part a passage was taken from, as it is now.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct VoicePlace {
    /// The work.
    pub work_id: String,
    /// The part.
    pub branch_id: String,
    /// Where it stands, as the kit's compact labels give it.
    pub label: String,
    /// Whether it is published.
    pub published: bool,
    /// The gender of its level's noun, when it is not published and is firm: approved, in a work
    /// that comes out together.
    pub approved: Option<crate::payload::Gender>,
    /// Set when the part no longer says the passage and the author has not chosen to keep it.
    pub moved: Option<VoiceMoved>,
}

/// What happened to a sentence the part no longer says.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct VoiceMoved {
    /// The day the part last changed, as `YYYY-MM-DD`.
    pub date: String,
    /// The sentence of the part that is closest to it, when there is one.
    pub sentence: Option<String>,
}

/// A passage that shows a trait.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct VoiceExample {
    /// The passage.
    pub text: String,
    /// Where it is from, as the file says it; empty for a pasted text.
    pub label: String,
    /// The link the file keeps to it.
    #[serde(skip)]
    #[ts(skip)]
    pub link: Option<String>,
    /// The part it was taken from, when it can be found.
    pub at: Option<VoicePlace>,
}

/// One trait of how the author writes.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct VoiceTrait {
    /// What the trait's lines are now, to change them and no others.
    pub stamp: String,
    /// Its name.
    pub name: String,
    /// «Cómo es», as Markdown, for reading.
    pub how: String,
    /// «Cómo es», as the editor's blocks.
    pub how_blocks: Vec<Block>,
    /// «Cuándo no», as Markdown, for reading.
    pub when_not: String,
    /// «Cuándo no», as the editor's blocks.
    pub when_blocks: Vec<Block>,
    /// Whether the author wants to change it.
    pub change: bool,
    /// «Así suena».
    pub examples: Vec<VoiceExample>,
}

/// Where the current voice does not yet reach the ideal one, with an example.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct VoiceGap {
    /// What the gap is.
    pub title: String,
    /// The example.
    pub text: String,
    /// The part of the example the author would cut.
    pub cut: Option<String>,
    /// The work it came from.
    pub work: String,
    /// Where in the work.
    pub place: String,
    /// The day, as `YYYY-MM-DD`.
    pub date: String,
    /// How often the part to cut is in the latest published chapter, against the one before.
    pub frequency: Option<GapFrequency>,
}

/// How often a gap's phrase is in the latest chapter with published parts, counted by the engine.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct GapFrequency {
    /// Occurrences in that chapter's published parts.
    pub count: u32,
    /// The kit's level of that chapter.
    pub level: TypeInfo,
    /// Its number, when its type numbers.
    pub number: Option<u32>,
    /// The chapter before it that has published parts, with its count.
    pub since: Option<GapSince>,
}

/// The earlier chapter a gap's frequency is compared with.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct GapSince {
    /// Occurrences in that chapter's published parts.
    pub count: u32,
    /// Its number, when its type numbers.
    pub number: Option<u32>,
}

/// The voice for one kind of writing.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct VoiceKindView {
    /// The kind's identifier, which names its files.
    pub id: String,
    /// The name shown to the author.
    pub name: String,
    /// How the author writes today, a line for each trait.
    pub traits: Vec<String>,
    /// The same traits, whole and in order: the first ones weigh most.
    pub items: Vec<VoiceTrait>,
    /// What the current voice's file says besides its traits, as it says it.
    pub kept: Vec<String>,
    /// What the author declares for the ideal voice.
    pub declared: String,
    /// The same, as the editor's blocks.
    pub declared_blocks: Vec<Block>,
    /// The passages marked as "this is it".
    pub passages: Vec<VoicePassage>,
    /// Where the current voice falls short of the ideal one.
    pub gaps: Vec<VoiceGap>,
}

/// One dated change to the voice.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct VoiceLog {
    /// The day, as `YYYY-MM-DD`; in a log written by hand, the words the author gave it.
    pub date: String,
    /// What kind of change it was.
    pub kind: String,
    /// What changed.
    pub text: String,
    /// The version that brings back what this line took away.
    pub restore: Option<String>,
}

/// Which trait an action is about: its place in the list and what its lines said when it was shown.
#[derive(Debug, Clone, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct TraitAt {
    /// Its place, from 0.
    pub index: u32,
    /// The stamp the view gave it.
    pub stamp: String,
}

/// A passage to add under «Así suena».
#[derive(Debug, Clone, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct NewExample {
    /// The words.
    pub text: String,
    /// The work and part they were found in; neither for a pasted text.
    pub work_id: Option<String>,
    /// The part.
    pub branch_id: Option<String>,
}

/// One change the author makes to their voice.
#[derive(Debug, Deserialize, TS)]
#[serde(
    tag = "type",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum VoiceAction {
    /// A new trait, at the end of the list.
    AddTrait {
        /// Its name, never empty.
        name: String,
        /// «Cómo es».
        how: Vec<BlockEdit>,
        /// «Cuándo no».
        when_not: Vec<BlockEdit>,
    },
    /// Renames a trait.
    NameTrait {
        /// The trait.
        at: TraitAt,
        /// Its new name.
        name: String,
    },
    /// Writes «Cómo es» (`when_not` false) or «Cuándo no».
    WriteTrait {
        /// The trait.
        at: TraitAt,
        /// Which of the two.
        when_not: bool,
        /// What the field said when the author began: over anything else nothing is written.
        was: String,
        /// The editor's blocks.
        edits: Vec<BlockEdit>,
    },
    /// «Me gusta así» or «Quiero cambiarlo».
    MarkTrait {
        /// The trait.
        at: TraitAt,
        /// Whether the author wants to change it.
        change: bool,
    },
    /// Puts a trait in another place.
    MoveTrait {
        /// The trait.
        at: TraitAt,
        /// Its new place, from 0.
        to: u32,
    },
    /// Copies a trait right below itself.
    DuplicateTrait {
        /// The trait.
        at: TraitAt,
    },
    /// Takes a trait out of the voice.
    RemoveTrait {
        /// The trait.
        at: TraitAt,
    },
    /// Adds a passage to «Así suena».
    AddExample {
        /// The trait.
        at: TraitAt,
        /// The passage.
        example: NewExample,
    },
    /// Takes a passage out of «Así suena».
    RemoveExample {
        /// The trait.
        at: TraitAt,
        /// The passage's place, from 0.
        example: u32,
    },
    /// Quotes the sentence the part says now.
    ReplaceExample {
        /// The trait.
        at: TraitAt,
        /// The passage's place, from 0.
        example: u32,
        /// The sentence.
        text: String,
    },
    /// Writes what the author declares for the ideal voice.
    Declare {
        /// What the field said when the author began: over anything else nothing is written.
        was: String,
        /// The editor's blocks.
        edits: Vec<BlockEdit>,
    },
    /// Says what the author likes of a marked passage.
    SetNote {
        /// The passage's place, from 0.
        index: u32,
        /// Its words, to be sure it is that one.
        text: String,
        /// The note.
        note: String,
    },
    /// Takes a marked passage out of the ideal voice.
    RemovePassage {
        /// The passage's place.
        index: u32,
        /// Its words.
        text: String,
    },
    /// Quotes the sentence the part says now, for a marked passage.
    ReplacePassage {
        /// The passage's place.
        index: u32,
        /// Its words.
        text: String,
        /// The sentence.
        with: String,
    },
    /// Keeps a passage as it was saved, though the part says it otherwise.
    KeepPassage {
        /// Its words.
        text: String,
    },
    /// Brings back a version of a trait, as one more change.
    Restore {
        /// The version.
        id: String,
    },
}

/// One version of a trait.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct VoiceVersion {
    /// Its identifier.
    pub id: String,
    /// The day.
    pub date: String,
    /// What the change was.
    pub kind: String,
    /// The trait's name then.
    pub name: String,
    /// Who proposed it, for a proposal.
    pub agent: Option<String>,
    /// Whether the trait says this now.
    pub current: bool,
}

/// A sentence of the author's parts, found while looking for a passage.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct VoiceSentence {
    /// The work.
    pub work_id: String,
    /// The part.
    pub branch_id: String,
    /// Where it stands.
    pub label: String,
    /// The sentence.
    pub text: String,
}

/// Where the author's voice was saved as a skill.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct VoiceSkillReceipt {
    /// The first file written, as the system names it.
    pub path: String,
    /// Every file written: one for each kind of writing that has a voice.
    pub paths: Vec<String>,
}

/// The author's voice, shared across all their works.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct VoiceView {
    /// Whether the close may propose changes toward the ideal voice.
    pub polish: bool,
    /// Whether a work already uses the voice's folder name, so the voice cannot be kept.
    pub blocked: bool,
    /// One entry per kind of writing.
    pub kinds: Vec<VoiceKindView>,
    /// The dated log, newest first.
    pub log: Vec<VoiceLog>,
    /// The voice proposals that closes left undecided, newest first.
    pub pending: Vec<VoicePending>,
}

/// A voice proposal that a cycle close left for the author to decide.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct VoicePending {
    /// The work whose close made it.
    pub work_id: String,
    /// The part that was closed.
    pub branch_id: String,
    /// The proposal, as the close decides it.
    pub id: String,
    /// The voice it moves.
    pub toward: VoiceToward,
    /// What it adds: a trait, or the name of a gap.
    pub text: String,
    /// The passage of the part it quotes.
    pub quote: String,
    /// The part of the quote the author would cut, for a gap.
    pub cut: Option<String>,
    /// How often the author accepted voice comments of that chapter that touch the same passage.
    pub evidence: Option<VoiceEvidence>,
    /// What the proposal would have the trait say.
    pub how: Option<String>,
    /// The trait it would change, with what it says now.
    pub replaces: Option<String>,
    /// «Cómo es» of that trait now.
    pub replaced_how: String,
    /// Every passage that explains it, the quoted one first.
    pub quotes: Vec<VoiceQuote>,
    /// Who proposed it.
    pub agent: Option<String>,
    /// The kit's level of what was closed, the group that holds the part when there is one.
    pub level: TypeInfo,
    /// Its number, when its type numbers.
    pub number: Option<u32>,
    /// Where the quoted part stands.
    pub place: String,
    /// The kind of writing.
    pub kind: String,
    /// Whether the trait it changes is one the author wants to change and there is an ideal voice.
    pub toward_declared: bool,
}

/// What the decision log says about the author and a kind of voice change, in one chapter.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct VoiceEvidence {
    /// The voice comments of the chapter on that passage the author accepted.
    pub accepted: u32,
    /// Those they accepted or rejected.
    pub decided: u32,
    /// The kit's level of the chapter.
    pub level: TypeInfo,
    /// Its number, when its type numbers.
    pub number: Option<u32>,
}

/// A close proposal's state.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum CloseStatus {
    /// Waiting for the author's decision.
    Pending,
    /// Applied by the author.
    Accepted,
    /// Declined by the author.
    Rejected,
}

/// The decision the author makes on a close proposal.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum CloseDecision {
    /// Apply the proposal, optionally with the author's wording.
    Accept {
        /// The author's replacement if they made an edit.
        edited: Option<String>,
    },
    /// Decline the proposal.
    Reject {
        /// The author's reason in their own words, if provided.
        reason: Option<String>,
    },
}

/// A text that says something else since the work was published.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct BookChange {
    pub id: String,
    pub name: String,
    /// What is different, paragraph by paragraph; none when no version keeps what was published.
    pub passages: Option<Vec<crate::OutsidePassage>>,
}

/// What publishing a whole work would take and leave (P27).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, serde::Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct BookSummary {
    pub title: String,
    /// Who wrote it, when the space says its name.
    pub author: Option<String>,
    /// What a text of the work is called, one and many, and whether it says «el» or «la».
    pub noun: String,
    pub plural: String,
    pub gender: Gender,
    pub installments: bool,
    /// Each group at the top with how many of its texts are finished.
    pub groups: Vec<BookGroup>,
    /// The texts that are approved, or published where the work comes out in installments.
    pub done: u32,
    pub total: u32,
    /// The texts with something written that would go out, and those of them still in draft.
    pub written: u32,
    pub drafts: u32,
    pub tables: u32,
    pub pictures: u32,
    pub charts: u32,
    /// The blocks marked «Solo para mí», and the comments still open: they stay.
    pub only_me: u32,
    pub comments: u32,
    /// The day it was last marked as published, and the texts that say something else since.
    pub published_on: Option<String>,
    pub changed: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, serde::Deserialize, TS)]
pub struct BookGroup {
    pub name: String,
    pub done: u32,
    pub total: u32,
}

/// What the author chose to take.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, serde::Deserialize, TS)]
pub struct BookChoice {
    /// Everything written, and not only what is finished.
    pub all: bool,
    pub front: bool,
    pub index: bool,
    pub tables: bool,
    /// «De dónde sale cada cita»: the material quoted, listed at the end.
    #[serde(default)]
    pub sources: bool,
}

/// Why a file of the work could not be saved.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, serde::Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum BookWhy {
    /// A file Vivarium did not make has that name.
    Taken,
    /// There is no room left.
    Full,
    /// The folder does not let it be written.
    Denied,
    Other,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, serde::Deserialize, TS)]
pub struct BookFailure {
    pub name: String,
    pub why: BookWhy,
}

/// What saving the work came to; no folder when none is chosen yet.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, serde::Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct BookReceipt {
    pub folder: Option<String>,
    pub files: Vec<String>,
    pub failed: Vec<BookFailure>,
    /// The pictures the texts show that the files could not take.
    pub pictures_left: u32,
}

/// E162 · what the words of a moment are understood to say, shown before they are saved.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase", tag = "kind")]
pub enum Understanding {
    /// A day, month, year, century or span, with whether it is only rough.
    Date {
        from: DatePart,
        to: DatePart,
        approximate: bool,
        /// How a year before the era is written, «a. C.».
        era: String,
        /// A whole stretch of time was named, a century, rather than a date in it.
        epoch: bool,
    },
    /// The story's own time, «día 3», which the Chronology already places.
    Story,
    /// Not understood: kept as text, and left out of the Chronology.
    Text,
}

/// As much of a date as was said.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct DatePart {
    pub year: Option<u32>,
    pub before_era: bool,
    pub month: Option<u8>,
    pub day: Option<u8>,
}
