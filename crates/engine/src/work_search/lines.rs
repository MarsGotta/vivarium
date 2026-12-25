//! A Markdown text as the lines the author sees: a paragraph, a heading, an item of a list, a cell of a
//! table. Each one knows its block and where it starts in the block's shown text.

use vivarium_core::{Block, BlockKind, Document, markdown_prose};

/// One shown line.
pub(super) struct Line {
    pub(super) id: String,
    pub(super) index: u32,
    /// Where the line starts in the block's shown text, in UTF-16 code units.
    pub(super) offset: u32,
    pub(super) text: String,
    /// The bold words that open the line, or the heading it stands under.
    pub(super) section: Option<String>,
}

pub(super) fn lines_of(document: &Document) -> Vec<Line> {
    let mut lines = Vec::new();
    let mut heading: Option<String> = None;
    for (index, block) in document.blocks().iter().enumerate() {
        let shown = shown_text(document, block);
        if document.text_of(block).starts_with('#') {
            heading = Some(shown.trim().to_owned());
        }
        let section = lead(document, block).or_else(|| heading.clone());
        let mut offset = 0;
        for text in shown.split('\n') {
            if !text.trim().is_empty() {
                lines.push(Line {
                    id: block.id.clone(),
                    index: u32::try_from(index).unwrap_or(u32::MAX),
                    offset,
                    text: text.to_owned(),
                    section: section.clone(),
                });
            }
            offset += u32::try_from(text.encode_utf16().count()).unwrap_or(u32::MAX);
            offset = offset.saturating_add(1);
        }
    }
    lines
}

/// The words a block shows. A scene break shows none; code is not prose.
fn shown_text(document: &Document, block: &Block) -> String {
    if let Some(media) = document.media_of(block) {
        return media.text;
    }
    match block.kind {
        BlockKind::Paragraph => document
            .runs_of(block)
            .into_iter()
            .map(|run| run.text)
            .collect(),
        BlockKind::Rich => document.rich_text_of(block).unwrap_or_default(),
        BlockKind::Fixed { rule: false } => markdown_prose(document.text_of(block)),
        BlockKind::Fixed { rule: true } => String::new(),
    }
}

/// The name in bold at the start of a paragraph, without its closing point or colon.
fn lead(document: &Document, block: &Block) -> Option<String> {
    if block.kind != BlockKind::Paragraph {
        return None;
    }
    let lead: String = document
        .runs_of(block)
        .into_iter()
        .take_while(|run| run.bold)
        .map(|run| run.text)
        .collect();
    let lead = lead.trim().trim_end_matches(['.', ':']).trim();
    (!lead.is_empty()).then(|| lead.to_owned())
}
