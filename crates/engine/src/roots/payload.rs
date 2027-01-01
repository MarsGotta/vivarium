//! What the interface is told of this domain: the types it receives and sends.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::kit::payload::{RootField, RootType};
use crate::roots::{RootFault, RootMedia};
use crate::text::payload::{Block, BlockEdit};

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

/// A root in the navigator, including the fallback for unreadable front matter.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize, TS)]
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
    /// How the root goes to the editorial team in a chat turn.
    pub context: RootContext,
}

/// A named subfolder of a root type.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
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
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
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
    /// The token its text was given to its page at, or last saved at: the header may have been written since.
    pub given: String,
    /// Why the header cannot be used, when the root is malformed.
    pub fault: Option<RootFault>,
    /// The day the author confirmed the root, when they did.
    pub verified_at: Option<String>,
    /// Whether the text opens with a data sheet (a table or list) whose keys are fields of the card: the card shows
    /// those values, so the page may leave the sheet folded away. The text itself is never touched.
    pub sheet: bool,
    /// The originals the root replaces, where the author kept them before they were brought in: its sources in
    /// the work's archive, relative to the archive («biblia/04-nora.md»).
    pub replaces: Vec<String>,
    /// Its cover, the words of its picture and its gallery.
    pub media: RootMedia,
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
    /// The `given` of the root she wrote the text over: it goes over no other text. Without it, the text is the one of the
    /// revision the save matches.
    #[serde(default)]
    #[ts(optional)]
    pub given: Option<String>,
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

    /// Whether the text she wrote over, if she wrote in it, is the one `given`.
    pub(crate) fn fits_the_text(&self, given: &str, base: &str) -> bool {
        self.blocks.is_none() || self.given.as_deref().unwrap_or(base) == given
    }

    /// Whether it can go over a header that is no longer the one she saw: her text and the other names can, and a value cannot,
    /// because that header may say another one.
    pub(crate) fn fits_any_header(&self) -> bool {
        self.fields.is_empty() && self.records.is_empty()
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
