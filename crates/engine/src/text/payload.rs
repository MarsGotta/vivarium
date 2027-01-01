//! What the interface is told of this domain: the types it receives and sends.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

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
pub(crate) const WORK_BLOCKS: [(vivarium_core::WorkBlock, WorkBlockKind); 17] = {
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
