//! What the interface is told of this domain: the types it receives and sends.

use serde::Serialize;
use ts_rs::TS;

use crate::kit::payload::Gender;
use crate::text::payload::Block;
use crate::writing::comments::CommentCard;
use crate::writing::payload::{OutsidePassage, PartCoverView};

/// What setting or clearing the planned delivery date of the open branch returns.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct PlannedReceipt {
    /// A token for the bytes now on disk.
    pub revision: String,
    /// The day the branch is planned to be delivered now, as `YYYY-MM-DD`, when it has one.
    pub planned: Option<String>,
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
    pub cover: Option<PartCoverView>,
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

/// A text that says something else since the work was published.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct BookChange {
    pub id: String,
    pub name: String,
    /// What is different, paragraph by paragraph; none when no version keeps what was published.
    pub passages: Option<Vec<OutsidePassage>>,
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
    /// The record of what was published is there and cannot be read: nothing is said of the last publication.
    pub record_unread: bool,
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
