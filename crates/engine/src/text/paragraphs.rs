//! A text's paragraphs as plain words, with where each one is.

use serde::Deserialize;
use ts_rs::TS;
use vivarium_core::{BlockKind, Document};

/// A changed editor paragraph, with its place among the branch's blocks.
#[derive(Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct MentionParagraph {
    /// The editor block.
    pub block_id: String,
    /// Its position in the branch.
    pub index: usize,
    /// The text shown, without Markdown markers. A heading, list, quote or table gives its words
    /// line by line, as the editor shows them.
    pub text: String,
    /// Whether the block is a heading, list, quote or table. The engine reads it from the open
    /// document; what the editor sends never says.
    #[serde(skip)]
    #[ts(skip)]
    pub rich: bool,
}

pub(crate) fn units(text: &str) -> u32 {
    u32::try_from(text.encode_utf16().count()).unwrap_or(u32::MAX)
}

/// The blocks whose words are marked: the paragraphs, and the headings, lists, quotes and tables, each
/// as one text. Code and the blocks the editor cannot model hold no names.
pub(crate) fn paragraphs_of(document: &Document) -> Vec<MentionParagraph> {
    document
        .blocks()
        .iter()
        .enumerate()
        .filter_map(|(index, block)| {
            let (text, rich) = match block.kind {
                BlockKind::Paragraph => (
                    document
                        .runs_of(block)
                        .into_iter()
                        .map(|run| run.text)
                        .collect(),
                    false,
                ),
                BlockKind::Rich => (document.rich_text_of(block)?, true),
                BlockKind::Fixed { .. } => return None,
            };
            Some(MentionParagraph {
                index,
                block_id: block.id.clone(),
                text,
                rich,
            })
        })
        .collect()
}

pub(crate) fn fixed_paragraphs(document: &Document) -> Vec<MentionParagraph> {
    document
        .blocks()
        .iter()
        .enumerate()
        .filter(|(_, block)| matches!(block.kind, BlockKind::Fixed { .. }))
        .filter_map(|(index, block)| {
            Some(MentionParagraph {
                index,
                block_id: block.id.clone(),
                text: document.fixed_prose_of(block)?.to_owned(),
                rich: false,
            })
        })
        .collect()
}
