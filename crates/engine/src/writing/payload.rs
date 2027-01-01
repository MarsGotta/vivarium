//! What the interface is told of this domain: the types it receives and sends.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::kit::payload::TypeInfo;
use crate::roots::payload::WhereWeAre;
use crate::text::payload::{Block, LeftBlock};
use crate::text::scenes::SceneInfo;
use crate::tree::payload::BranchStatus;
use crate::writing::comments::{Comment, CommentCard};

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
    pub cover: Option<PartCoverView>,
    /// Reading time of the saved prose in minutes.
    pub reading_minutes: u32,
    /// A token for the bytes read, opaque to the UI.
    pub revision: String,
    /// When the file last changed, in seconds since 1970.
    pub modified_at: u32,
    /// Review cards, absent if the leaves could not be read.
    pub comments: Option<Vec<CommentCard>>,
    /// The scenes of the prose, in order; a part with no scene break is one scene.
    pub scenes: Vec<SceneInfo>,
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

/// A version of a branch, as blocks: what reading a version shows.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct VersionText {
    /// A token for the version, opaque to the UI: it is never shown.
    pub id: String,
    /// The version's prose, as the editor holds it.
    pub blocks: Vec<Block>,
}

/// A part's header image, as the editor shows it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct PartCoverView {
    /// The picture's path, relative to the part's file.
    pub path: String,
    /// What it shows, when the author said.
    pub alt: Option<String>,
}

impl From<vivarium_core::PartCover> for PartCoverView {
    fn from(cover: vivarium_core::PartCover) -> Self {
        Self {
            path: cover.path,
            alt: cover.alt,
        }
    }
}

/// What changing the header image of the open part returns.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct PartCoverReceipt {
    /// A token for the bytes now on disk.
    pub revision: String,
    /// The header image the part has now.
    pub cover: Option<PartCoverView>,
}

/// Some words in a row that stay, go or come together.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
pub struct OutsidePiece {
    /// What became of them.
    pub kind: OutsidePieceKind,
    /// The words.
    pub text: String,
}

/// What became of some words.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum OutsidePieceKind {
    /// They stay.
    Same,
    /// They are gone.
    Removed,
    /// They are new.
    Added,
}

/// A field or a paragraph that another program changed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
pub struct OutsidePassage {
    /// What the field is called; none for a paragraph.
    pub label: Option<String>,
    /// Its words, in order.
    pub pieces: Vec<OutsidePiece>,
}
