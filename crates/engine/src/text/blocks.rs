//! The blocks of a text as the screen gets them and gives them back.

use vivarium_core::{Block as CoreBlock, BlockKind, Document, Edit};

use crate::base::error::EngineError;
use crate::text::payload::{Block, BlockEdit, LeftBlock, MediaBlockKind, WorkBlockKind};
use crate::text::rich;

/// What a copy left out, as the interface tells it: how many of each kind.
pub(crate) fn left_out(
    left: std::collections::BTreeMap<vivarium_core::WorkBlock, usize>,
) -> Vec<LeftBlock> {
    left.into_iter()
        .filter_map(|(kind, count)| {
            Some(LeftBlock {
                kind: WorkBlockKind::of(kind)?,
                count: u32::try_from(count).unwrap_or(u32::MAX),
            })
        })
        .collect()
}

pub(crate) fn reading_minutes(document: &Document) -> u32 {
    u32::try_from(document.publishing_copy().minutes).unwrap_or(u32::MAX)
}

/// The blocks of a file as the editor shows them: a picture, sound or film on its own line is a media block.
pub(crate) fn blocks_of(document: &Document) -> Vec<Block> {
    document
        .blocks()
        .iter()
        .map(|block| match document.media_of(block) {
            Some(line) => Block::Media {
                id: block.id.clone(),
                file_kind: media_kind(line.kind),
                text: line.text,
                path: line.path,
            },
            None => block_view(document, block),
        })
        .collect()
}

pub(crate) fn media_kind(kind: vivarium_core::MediaKind) -> MediaBlockKind {
    match kind {
        vivarium_core::MediaKind::Image => MediaBlockKind::Image,
        vivarium_core::MediaKind::Audio => MediaBlockKind::Audio,
        vivarium_core::MediaKind::Video => MediaBlockKind::Video,
    }
}

pub(crate) fn core_media_kind(kind: MediaBlockKind) -> vivarium_core::MediaKind {
    match kind {
        MediaBlockKind::Image => vivarium_core::MediaKind::Image,
        MediaBlockKind::Audio => vivarium_core::MediaKind::Audio,
        MediaBlockKind::Video => vivarium_core::MediaKind::Video,
    }
}

pub(crate) fn block_view(document: &Document, block: &CoreBlock) -> Block {
    match (block.kind, document.rich_of(block)) {
        (BlockKind::Paragraph, _) => Block::Paragraph {
            id: block.id.clone(),
            runs: document.runs_of(block).into_iter().map(rich::run).collect(),
        },
        (BlockKind::Rich, Some(node)) => rich::block(block.id.clone(), node),
        (kind, _) => Block::Fixed {
            id: block.id.clone(),
            text: document.text_of(block).to_owned(),
            rule: kind == BlockKind::Fixed { rule: true },
        },
    }
}

/// The blocks of one Markdown text, as the editor is shown them (`open_branch` sends the same for a branch's file). Nothing is
/// read or written: this is the pure half of opening a part, for a place that holds the text itself (the phone).
#[must_use]
pub fn markdown_blocks(source: String, verse: bool) -> Vec<Block> {
    blocks_of(&Document::parse_as(source, verse))
}

/// The Markdown text after the editor's `edits`, composed as the engine's save composes it: every block the author left
/// alone keeps its bytes, and only a changed paragraph is spliced. Nothing is read or written.
///
/// # Errors
/// When an edit names a block the text does not have, or the edits leave out a block the editor cannot model.
pub fn compose_markdown(
    source: String,
    verse: bool,
    edits: Vec<BlockEdit>,
) -> Result<String, EngineError> {
    let document = Document::parse_as(source, verse);
    let composed = document.compose(&edits.into_iter().map(edit).collect::<Vec<_>>())?;
    Ok(composed.source().to_owned())
}

pub(crate) fn edit(edit: BlockEdit) -> Edit {
    match edit {
        BlockEdit::Paragraph { id, runs } => Edit::Paragraph {
            id: id.unwrap_or_default(),
            runs: runs.into_iter().map(rich::core_run).collect(),
        },
        BlockEdit::Rich { id, node } => Edit::Rich {
            id: id.unwrap_or_default(),
            node: rich::node(node),
        },
        BlockEdit::Media {
            id,
            file_kind,
            text,
            path,
        } => Edit::Media {
            id,
            kind: core_media_kind(file_kind),
            text,
            path,
        },
        BlockEdit::Fixed { id, text } => Edit::Fixed { id, text },
        BlockEdit::NewFixed { id, text } => Edit::NewFixed { id, text },
        BlockEdit::Removed { id } => Edit::Removed { id },
    }
}
