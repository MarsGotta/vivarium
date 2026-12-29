//! What the card asks and what it is told.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// A root the card can keep words in.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct AdditionRoot {
    pub id: String,
    pub name: String,
    pub type_id: String,
    pub aliases: Vec<String>,
}

/// Where the same words are already kept.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct AdditionSaved {
    pub root_id: String,
    pub name: String,
    /// The field or heading that holds them; empty for an alias.
    pub field: String,
}

/// The words that are being kept, and where they come from.
#[derive(Debug, Clone, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct AdditionSource {
    /// The document of the work they come from; none for a conversation with no part open.
    pub document: Option<String>,
    /// The words, as they were selected (the caption, for a whole block).
    pub words: String,
    /// The block of the open part that is kept whole (an image, a table, a link).
    pub block_id: Option<String>,
    /// Whether the AI proposed them and the author accepts them.
    pub from_ai: bool,
    /// What a source that is no branch is called (a canon document).
    #[serde(default)]
    pub title: Option<String>,
}

/// The first step of the card.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct AdditionOptions {
    pub roots: Vec<AdditionRoot>,
    /// The roots named near the words, nearest first.
    pub near: Vec<String>,
    /// The roots words were last kept in, the newest first.
    pub recent: Vec<String>,
    /// What the source is called, «8 (III)».
    pub source: Option<String>,
    /// Whether the source is a part that is not published.
    pub draft: bool,
    pub saved: Option<AdditionSaved>,
    /// How many times the words stand in the work.
    pub occurrences: usize,
}

/// A field of a root that can keep a fact.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct AdditionField {
    /// The kit's key, or `own:<label>` for one of the author's own fields.
    pub key: String,
    pub label: String,
    /// What it says today.
    pub value: Option<String>,
}

/// The second step: what a chosen root can keep.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct AdditionTarget {
    pub fields: Vec<AdditionField>,
    /// «Alguien se entera aquí», for a type that keeps who knows it.
    pub learns: Option<String>,
    /// Who can learn it.
    pub knowers: Vec<AdditionRoot>,
    /// «Escena juntas», for a type that relates two roots.
    pub together: Option<String>,
}

/// How the words are kept.
#[derive(Debug, Clone, Deserialize, TS)]
#[serde(rename_all = "camelCase", tag = "kind")]
pub enum AdditionAs {
    Alias,
    Field { key: String },
    Quote,
    Learns { who: String, suspects: bool },
    Together,
}

/// What the author chose when the field already says something else.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum Resolution {
    /// It was a mistake: what the field says is changed altogether.
    Replace,
    Both,
    /// It changes from the part the words come from: until there, what it says still holds.
    Since,
}

/// Keeps words in a root that exists.
#[derive(Debug, Clone, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct AdditionRequest {
    pub source: AdditionSource,
    pub root_id: String,
    pub keep: AdditionAs,
    /// The words to save, which the author may have shortened.
    pub text: String,
    pub resolution: Option<Resolution>,
}

/// Makes a root from words of a text.
#[derive(Debug, Clone, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct NewRootRequest {
    pub source: AdditionSource,
    pub name: String,
    pub type_id: String,
    /// Whether the selected words are another name of it.
    pub alias: bool,
}

/// What came of it.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase", tag = "kind")]
pub enum AdditionOutcome {
    /// Written; `id` takes it back.
    #[serde(rename_all = "camelCase")]
    Added {
        id: String,
        root_id: String,
        name: String,
    },
    /// The words are there already: nothing was written.
    #[serde(rename_all = "camelCase")]
    Saved {
        root_id: String,
        name: String,
        field: String,
    },
    /// The field says something else: nothing was written.
    #[serde(rename_all = "camelCase")]
    Conflict {
        field: String,
        existing: String,
        /// Where what it says comes from, when its footnote tells.
        existing_from: Option<String>,
        /// The part it can change from, «8 (III)», when the words come from one.
        since: Option<String>,
    },
}

/// Something kept from a part, for the mark in its margin.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct PartAddition {
    pub id: String,
    pub words: String,
    pub root_id: String,
    pub name: String,
    pub field: String,
    pub saved: String,
}

/// A fact a root keeps from a text, for its page.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct RootFact {
    /// The heading it sits under: a field's name, the quotes or empty.
    pub heading: String,
    pub text: String,
    /// The footnote's label: what tells its blocks apart in the root's text.
    pub label: String,
    pub quoted: bool,
    /// What the link to its source says, and the part it goes to when that is one.
    pub source: String,
    pub document: Option<String>,
    pub draft: bool,
    pub from_ai: bool,
}

pub(crate) fn declarations(config: &ts_rs::Config) -> [String; 13] {
    [
        AdditionRoot::decl(config),
        AdditionSaved::decl(config),
        AdditionSource::decl(config),
        AdditionOptions::decl(config),
        AdditionField::decl(config),
        AdditionTarget::decl(config),
        AdditionAs::decl(config),
        Resolution::decl(config),
        AdditionRequest::decl(config),
        NewRootRequest::decl(config),
        AdditionOutcome::decl(config),
        PartAddition::decl(config),
        RootFact::decl(config),
    ]
}
