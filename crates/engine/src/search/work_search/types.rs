//! What the search answers, as the interface gets it on the Mac and on the phone.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::store::layout::DocumentKind;
use crate::tree::payload::NodeStatus;

/// A place of the work the results are gathered under, whatever the kit calls what is in it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum SearchArea {
    /// The text of the parts.
    Branches,
    Roots,
    /// The work's own documents.
    Tree,
    /// Decisions, revisions and notes.
    Notebook,
    /// What the work consults to write: its material and its canon.
    Material,
    Conversations,
}

impl SearchArea {
    pub(crate) const ALL: [Self; 6] = [
        Self::Branches,
        Self::Roots,
        Self::Tree,
        Self::Notebook,
        Self::Material,
        Self::Conversations,
    ];
}

/// How many results there are, each a sentence with what is looked for.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct SearchCounts {
    pub total: u32,
    pub branches: u32,
    pub roots: u32,
    pub tree: u32,
    pub notebook: u32,
    pub material: u32,
    pub conversations: u32,
}

/// The answer to one search.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct SearchReport {
    pub counts: SearchCounts,
    /// The places that have results, in the order they are shown.
    pub areas: Vec<SearchAreaResults>,
    /// When a phrase of several words is nowhere: the words of it worth looking for alone, with how many
    /// results each has, leaving out those with none.
    pub words: Vec<SearchWordCount>,
    /// What could not be looked at. Everything else was.
    pub unread: Vec<SearchUnread>,
}

/// One place's results.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct SearchAreaResults {
    pub area: SearchArea,
    pub count: u32,
    /// With more than fifty results in the parts or the roots, they fold: the parts by the branch of the top
    /// level, the roots by their type. `results` is empty then, and each group's come by `search_page`.
    pub groups: Vec<SearchGroup>,
    /// The first fifty, in order.
    pub results: Vec<SearchResult>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct SearchGroup {
    /// The branch's id, or the root type's.
    pub id: String,
    /// The branch's label («1 · La marea»), or the type's plural as the kit says it.
    pub label: String,
    /// The branch's title without its number, when it has one.
    pub title: Option<String>,
    pub count: u32,
}

/// Some of the results, and how many there are of what was asked.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct SearchPage {
    pub total: u32,
    pub results: Vec<SearchResult>,
}

/// One sentence that says what is looked for.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct SearchResult {
    /// Its place among all the results of the search, from 0.
    pub ordinal: u32,
    pub place: SearchPlace,
    /// Where in that place the sentence is.
    pub at: SearchSpot,
    /// In a document, the bold words or the heading the sentence stands under.
    pub section: Option<String>,
    /// The sentence as it is shown, with no Markdown.
    pub text: String,
    /// Where each match stands in `text`, in UTF-16 code units.
    pub matches: Vec<SearchRange>,
    /// The sentence before it in the same file.
    pub before: Option<SearchContext>,
    /// The sentence after it.
    pub after: Option<SearchContext>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct SearchRange {
    pub start: u32,
    pub end: u32,
}

/// A sentence beside a result, with what it is in its file: a field's label, who speaks.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct SearchContext {
    pub text: String,
    pub at: SearchSpot,
}

/// The file a result is in, with what its row says about it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(
    tag = "area",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum SearchPlace {
    Branches {
        branch_id: String,
        /// The branch's own label, «Parte (III)».
        label: String,
        /// How a sentence names it, «8 (III)».
        short: String,
        /// The label of the branch it sits in.
        parent_label: Option<String>,
        /// The branch of the top level it belongs to, itself when it is one.
        group_id: String,
        group_label: String,
        /// That branch's title without its number.
        group_title: Option<String>,
        status: Option<NodeStatus>,
    },
    Roots {
        root_id: String,
        name: String,
        type_id: String,
        /// The type's singular, as the kit says it.
        type_label: String,
        /// The status its header gives, as written.
        status: Option<String>,
    },
    Tree {
        document_id: String,
        document: DocumentKind,
        /// What the work calls it, when it names it (the outline).
        name: Option<String>,
    },
    Notebook {
        entry_id: String,
        /// `decision`, `revision`, `note` or one the kit adds.
        entry_kind: String,
        /// The kit's name for that kind, when it gives one.
        kind_label: Option<String>,
        title: String,
        date: Option<String>,
        state: Option<String>,
        retired: bool,
        /// Whether the roots' own view keeps it (who knows what), and not a section of the notebook.
        in_roots: bool,
    },
    Material {
        /// The document's id, as the command that reads it takes it.
        document_id: String,
        title: String,
        /// `interview`, `transcript`, `document`, `web` or `image`; none for a transcript of the canon.
        thing: Option<String>,
    },
    Conversations {
        conversation_id: String,
        title: String,
        updated_at: String,
    },
}

impl SearchPlace {
    /// The id of the file, as the command that opens it takes it.
    pub(crate) fn id(&self) -> &str {
        match self {
            Self::Branches { branch_id, .. } => branch_id,
            Self::Roots { root_id, .. } => root_id,
            Self::Tree { document_id, .. } => document_id,
            Self::Notebook { entry_id, .. } => entry_id,
            Self::Material { document_id, .. } => document_id,
            Self::Conversations {
                conversation_id, ..
            } => conversation_id,
        }
    }

    pub(crate) fn area(&self) -> SearchArea {
        match self {
            Self::Branches { .. } => SearchArea::Branches,
            Self::Roots { .. } => SearchArea::Roots,
            Self::Tree { .. } => SearchArea::Tree,
            Self::Notebook { .. } => SearchArea::Notebook,
            Self::Material { .. } => SearchArea::Material,
            Self::Conversations { .. } => SearchArea::Conversations,
        }
    }
}

/// Who wrote a message of a conversation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum SearchSpeaker {
    Author,
    Assistant { model: Option<String> },
}

/// Where in a file a sentence is, to open it there.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum SearchSpot {
    /// A root's name.
    Name,
    /// One of a root's other names.
    Alias,
    /// A notebook entry's title.
    Title,
    /// A value of a root's card, or of a notebook entry's header (`decision`, `replaces`, `before`, `after`,
    /// with no label: the interface names them).
    Field { key: String, label: Option<String> },
    /// A block of the file's text.
    Block {
        /// The id the block has when the file is opened.
        id: String,
        /// Its position among the file's blocks, from 0.
        index: u32,
        /// Where the sentence starts in the block's shown text (a list's or table's lines joined by a line
        /// break), in UTF-16 code units: a match is at `offset` plus its range.
        offset: u32,
    },
    /// A line or a heading of a thing of the material or of the canon.
    Line {
        /// The anchor of the line to open it at; for a heading, the first line under it.
        line_id: Option<String>,
        speaker: Option<String>,
        time: Option<String>,
        /// The page of a PDF it is in.
        page: Option<u32>,
    },
    /// A message of a conversation.
    Message {
        turn_id: String,
        speaker: SearchSpeaker,
        /// Where the sentence starts in the message's shown text, as in a block.
        offset: u32,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct SearchWordCount {
    /// The word as it was asked, in lower case.
    pub word: String,
    pub count: u32,
}

/// A file or folder that could not be looked at, by the name the author knows.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct SearchUnread {
    pub area: SearchArea,
    pub id: String,
    /// For a part, its short label; for a root or an entry, its name; else the file's.
    pub label: String,
    /// For a part, the label of the branch it sits in.
    pub parent_label: Option<String>,
}

/// What became of one result since the search.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(tag = "state", rename_all = "camelCase")]
pub enum SearchRecheck {
    /// The sentence still reads the same; `result` says where it is now.
    Same { result: Box<SearchResult> },
    /// The sentence changed and still says it.
    Changed { result: Box<SearchResult> },
    /// It no longer says it there.
    NoLongerSays,
    /// Its file is not in the work any more.
    Gone,
    /// Its file is there and cannot be read now.
    Unread,
}
