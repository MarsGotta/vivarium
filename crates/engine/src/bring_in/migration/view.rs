//! What the interface is told about bringing in an existing folder.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::kit::payload::Gender;

/// Where a folder stands in being brought in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum MigrationStage {
    /// Nothing was asked of the AI yet.
    Ready,
    /// The AI's proposal is there for the author to decide.
    Proposal,
    /// The conversion is running.
    Applying,
    /// The conversion was cut off and nothing is running it.
    Interrupted,
    /// The conversion ended.
    Done,
}

/// A folder of the space that can be brought in, or one whose bringing in was cut off.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct MigrationOffer {
    /// The folder's name inside the space.
    pub folder: String,
    /// The title the work will have.
    pub title: String,
    /// Where it stands.
    pub stage: MigrationStage,
    /// How many files were converted, when it was cut off.
    pub done: u32,
    /// How many files there are to convert.
    pub total: u32,
    /// When the conversion started.
    pub at: Option<String>,
}

/// How a file of the plan becomes what it becomes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum PlanHow {
    /// Without AI.
    NoAi,
    /// The AI separates one file into several roots.
    AiSplits,
    /// The AI extracts roots from a file.
    AiExtracts,
    /// The author reviews it by hand.
    ByHand,
}

/// One row of the table of what becomes what.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct PlanRow {
    /// The file or folder as it is today, relative to the folder.
    pub from: String,
    /// What it becomes.
    pub to: String,
    /// What kind of thing that is.
    pub kind: PlanKind,
    /// How it is made.
    pub how: PlanHow,
    /// What it is called in the kit's words, such as "Raíz · Personaje".
    pub detail: String,
}

/// What a row of the plan becomes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum PlanKind {
    /// A character root.
    Character,
    /// A relationship root for each pair.
    Relationships,
    /// A secret root.
    Secrets,
    /// Branches.
    Branches,
    /// A document of the work.
    Document,
    /// A skill of the author.
    Skill,
    /// A file archived as it is.
    Archived,
    /// A place root, made of a file of the bible.
    Place,
    /// An object root, made of a file of the bible.
    Object,
    /// A reference root, made of a file of the bible.
    Reference,
    /// A cast file: one character root for each of its sections.
    Cast,
    /// The Zeed of the work, made of a file of the bible.
    Seed,
    /// The outline of the work, made of a file of the bible.
    Outline,
    /// The note of where the work stands, made of a section of a guide.
    State,
    /// The author's voice, made of a voice skill.
    Voice,
    /// The author's practice guide, made of a narrative guide.
    Practice,
    /// The author's preference rules, proposed from a log of what they learned.
    Preferences,
    /// The roots made of the notes of a generated graph.
    Graph,
    /// A guide of the manuscript, which is not a part.
    Guide,
    /// The decisions about the plot, made of the author's list of retired phrases.
    Decisions,
}

/// What the inventory found, with no AI.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Inventory {
    /// Files of the bible.
    pub bible: u32,
    /// Files of the manuscript.
    pub manuscript: u32,
    /// The tone and the skills.
    pub tone_and_skills: u32,
    /// Files nothing recognizes, relative to the folder.
    pub unrecognized: Vec<String>,
}

/// The groups of the proposal.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum GroupKind {
    /// Character roots.
    Characters,
    /// Relationship roots.
    Relationships,
    /// Secret roots.
    Secrets,
    /// Episodes, chapters and parts.
    Branches,
    /// What each file of the bible is.
    Bible,
    /// What each type of the notes of a generated graph becomes.
    Graph,
    /// The documents of the work and of the author space made of guides and skills.
    Documents,
}

/// What a file of the bible, or a section of one, becomes. The author chooses it in the proposal.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum BibleKind {
    /// A character root: the file is one profile.
    Character,
    /// A cast: one character root for each section of the file.
    Cast,
    /// A place root.
    Place,
    /// An object root.
    Object,
    /// Relationship roots, taken by the AI from the file.
    Relationship,
    /// Secret roots, taken by the AI from the file.
    Secret,
    /// A reference root.
    Reference,
    /// The Zeed of the work.
    Seed,
    /// The outline of the work.
    Outline,
    /// Archived as it is: nothing is made of it.
    Archive,
}

/// What the author decided about a group.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum GroupDecision {
    /// Not decided yet.
    Pending,
    /// Accepted, as proposed or corrected.
    Accepted,
    /// Discarded: its files stay as they are.
    Discarded,
}

/// What a line of an item says.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum ItemFieldKind {
    /// The two sides of a relationship.
    Between,
    /// The label of a relationship.
    Label,
    /// Who knows a secret.
    KnownBy,
    /// What the bible says.
    FromBible,
    /// The level of a branch.
    Level,
    /// The day a branch was published.
    Published,
    /// What the author's guide says of the state of a chapter.
    Status,
    /// Where it comes from: a file, or a section of one.
    Source,
    /// What the author's label made of it, or why it came in as something else.
    Note,
}

/// One line of an item.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ItemField {
    /// What it says.
    pub kind: ItemFieldKind,
    /// Its text.
    pub value: String,
}

/// One level of the place a part holds in the manuscript: "capítulo" and "5".
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct PlaceLevel {
    /// What the kit calls the level, as a noun.
    pub noun: String,
    /// Its number as the kit writes it.
    pub number: String,
    /// The grammatical gender of the noun.
    pub gender: Gender,
}

/// The part of the manuscript a fact the bible marks as a draft comes from.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct DraftFrom {
    /// The part, relative to the folder.
    pub path: String,
    /// Where it is in the tree, from the chapter in.
    pub place: Vec<PlaceLevel>,
}

/// One root or branch of the proposal.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct MigrationItem {
    /// Identifies it for a correction.
    pub id: String,
    /// Its name.
    pub name: String,
    /// Whether it stays a draft.
    pub draft: bool,
    /// What the proposal says of it.
    pub fields: Vec<ItemField>,
    /// The fact the bible marks as a draft, and the part it comes from.
    pub draft_from: Option<DraftFrom>,
    /// What it becomes, when the author chooses it.
    pub kind: Option<BibleKind>,
    /// What the author can choose it to be.
    pub kinds: Vec<BibleKind>,
    /// Whether it is a section of the file above it.
    pub section: bool,
    /// Whether the day it was published can be set.
    pub dated: bool,
    /// The day it was published, when it was.
    pub published: Option<String>,
}

/// One group of the proposal.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct MigrationGroup {
    /// Which group.
    pub kind: GroupKind,
    /// What the kit calls it, in the plural.
    pub label: String,
    /// The bible file it was extracted from, when the AI made it.
    pub source: Option<String>,
    /// Whether the AI made it.
    pub by_ai: bool,
    /// What the author decided.
    pub decision: GroupDecision,
    /// What it proposes.
    pub items: Vec<MigrationItem>,
}

/// Why the conversion could not go on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum MigrationProblem {
    /// The space keeps no versions, so nothing can be undone.
    NoVersions,
    /// A file that would be created already exists.
    Conflict,
    /// Something else failed.
    Failed,
}

/// Why a file needs the author's hand.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum HandReason {
    /// Nothing recognizes it, and it was archived as it was.
    Archived,
    /// Its group was discarded, so it stayed where it was.
    Left,
}

/// A file that needs the author's hand.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct HandFile {
    /// The file, relative to the folder.
    pub path: String,
    /// Why.
    pub reason: HandReason,
}

/// What the author decided about a file that cannot be read.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum FileDecision {
    /// Archive it as it is, to pass it by hand later.
    Archive,
    /// Leave it where it is, untouched.
    Skip,
    /// A transcript: archive the original as it is and make a canon document of it, to search by who said
    /// what to whom.
    Canon,
}

/// A file of the folder that is not Markdown or not text, and what the author decided about it.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct UnreadableFile {
    /// The file, relative to the folder.
    pub path: String,
    /// Whether it is a transcript (an HTML page or a text) that can be made canon.
    pub transcript: bool,
    /// What the author decided, once they did.
    pub decision: Option<FileDecision>,
}

/// What the author decided about a file that is already there.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum ConflictChoice {
    /// Keep the file that is there; the one the bible brings is not made.
    Keep,
    /// Make the one the bible brings; the file that was there is archived first.
    UseBible,
}

/// What a file that is already there would be.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum ConflictKind {
    /// A root.
    Root,
    /// A branch.
    Branch,
    /// Anything else the conversion makes.
    Document,
}

/// A file the conversion would make and that is already there with other bytes.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct MigrationConflict {
    /// The file, relative to the folder.
    pub path: String,
    /// What it is called: the title it has.
    pub name: String,
    /// What it is.
    pub kind: ConflictKind,
    /// What the author decided, once they did.
    pub choice: Option<ConflictChoice>,
}

/// The two versions of a file that is already there: the one in the tree and the one the bible brings.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ConflictTexts {
    /// What the file in the tree says.
    pub current: String,
    /// What the conversion would make of it.
    pub incoming: String,
}

/// What the migration did.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct MigrationReport {
    /// Roots made.
    pub roots: u32,
    /// Branches made.
    pub branches: u32,
    /// Facts left as drafts.
    pub drafts: u32,
    /// Files that need the author's hand.
    pub by_hand: Vec<HandFile>,
    /// The links she declared to a name that no root answers to, as «Root: name»: none is made up.
    #[serde(default)]
    pub unresolved_links: Vec<String>,
}

/// Everything the interface draws of one folder being brought in.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Migration {
    /// The folder's name inside the space.
    pub folder: String,
    /// The title the work will have.
    pub title: String,
    /// Whether the author chose the title: otherwise it is read from the folder.
    pub titled: bool,
    /// The folder as the author knows it, with the space's name before it.
    pub location: String,
    /// Where it stands.
    pub stage: MigrationStage,
    /// What the folder holds.
    pub inventory: Inventory,
    /// What becomes what.
    pub plan: Vec<PlanRow>,
    /// The proposal, once the AI made it.
    pub groups: Vec<MigrationGroup>,
    /// The files that cannot be read, which wait for the author to say what happens to them.
    pub unreadable: Vec<UnreadableFile>,
    /// The files that are already in the tree and that the conversion would make otherwise.
    pub conflicts: Vec<MigrationConflict>,
    /// Files converted.
    pub done: u32,
    /// Files to convert.
    pub total: u32,
    /// What is being converted now.
    pub current: Option<String>,
    /// Whether the version from before was saved.
    pub version_saved: bool,
    /// When the conversion started.
    pub at: Option<String>,
    /// Why it could not go on.
    pub problem: Option<MigrationProblem>,
    /// What was done, when it ended.
    pub report: Option<MigrationReport>,
}
