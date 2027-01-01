//! What the interface is told of this domain: the types it receives and sends.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::kit::payload::{Gender, TypeInfo};
use crate::text::payload::{Block, BlockEdit};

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
    /// The gender of its level's noun, when it is published.
    pub published: Option<Gender>,
    /// The gender of its level's noun, when it is not published and is firm: approved, in a work
    /// that comes out together.
    pub approved: Option<Gender>,
    /// Set when the part no longer says the passage and the author has not chosen to keep it.
    pub moved: Option<VoiceMoved>,
}

/// What happened to a sentence the part no longer says.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct VoiceMoved {
    /// When the part last changed, in seconds since 1970: only who shows it knows the day it was for the author.
    pub at: u32,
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
