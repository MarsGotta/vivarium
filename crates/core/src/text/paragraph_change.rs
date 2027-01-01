//! One paragraph of a document changed, and nothing else: what a proposal the author accepted does.
//!
//! A proposal names a block of a document by its place (`b0`, `b1`, … in the order the blocks come)
//! and carries its exact new text. It replaces that block, or adds a paragraph after it. The bytes
//! before and after stay exactly as they were, and the new text must read back as one block of the
//! same kind, so that an accepted proposal never splits, joins or turns a block into another.

use thiserror::Error;

use crate::base::lines::{is_bullet, is_heading, is_ordered, is_table_row};
use crate::text::blocks::fixed_is_prose;
use crate::text::document::{Block, BlockKind, Document};

/// Where an accepted text goes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParagraphPlace {
    /// In place of the block.
    Replace,
    /// As a new paragraph right after the block.
    After,
}

/// Why a paragraph could not be changed.
#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum ParagraphError {
    /// The document has no block at that place.
    #[error("the document has no block {0}")]
    NoBlock(usize),
    /// The block is a heading, a table, code, a quote or a break: no paragraph to change.
    #[error("block {0} is not a paragraph or a list")]
    NotProse(usize),
    /// The text would not read back as the one block it is meant to be.
    #[error("the text does not read as one block of the same kind")]
    NotOneBlock,
}

/// What a block is to a document's view.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BlockShape {
    /// A paragraph of prose.
    Prose,
    /// A list, whose items the view reads as paragraphs.
    List,
    /// A heading.
    Heading,
    /// A table, code, a quote, a break or anything else that holds no paragraph.
    Other,
}

/// What `block` of `document` is to the view.
#[must_use]
pub fn shape_of(document: &Document, block: &Block) -> BlockShape {
    match block.kind {
        BlockKind::Paragraph => BlockShape::Prose,
        BlockKind::Fixed { rule: true } => BlockShape::Other,
        BlockKind::Rich | BlockKind::Fixed { rule: false } => {
            shape_of_source(document.text_of(block))
        }
    }
}

/// What a block the editor shows formatted, or cannot model, is to the view, read from its source.
fn shape_of_source(text: &str) -> BlockShape {
    let first = text.lines().next().unwrap_or_default().trim_start();
    if is_heading(first) {
        return BlockShape::Heading;
    }
    if text.lines().any(is_table_row) {
        return BlockShape::Other;
    }
    if is_bullet(first) || is_ordered(first) {
        return BlockShape::List;
    }
    if fixed_is_prose(text) {
        BlockShape::Prose
    } else {
        BlockShape::Other
    }
}

/// Whether a block is one the view reads as paragraphs: prose, or a list whose items are.
#[must_use]
pub fn holds_paragraphs(document: &Document, block: &Block) -> bool {
    matches!(
        shape_of(document, block),
        BlockShape::Prose | BlockShape::List
    )
}

/// The document's whole text once `text` replaces block `at` or follows it as a new paragraph. Every
/// byte outside that block is the document's own.
///
/// # Errors
/// When there is no such block, when it is not a paragraph or a list, or when `text` would not read
/// back as one block of the kind it replaces (one paragraph when it is added).
pub fn change_paragraph(
    document: &Document,
    at: usize,
    place: ParagraphPlace,
    text: &str,
) -> Result<String, ParagraphError> {
    let block = document
        .blocks()
        .get(at)
        .ok_or(ParagraphError::NoBlock(at))?;
    if !holds_paragraphs(document, block) {
        return Err(ParagraphError::NotProse(at));
    }
    let source = document.source();
    let span = block.span.clone();
    let changed = match place {
        ParagraphPlace::Replace => {
            format!("{}{text}{}", &source[..span.start], &source[span.end..])
        }
        ParagraphPlace::After => {
            let gap = document.parting(document.text_of(block), &document.blank_line(), text);
            let (head, tail) = source.split_at(span.end);
            format!("{head}{gap}{text}{tail}")
        }
    };
    reads_as_one_block(document, (at, place), text, &changed)?;
    Ok(changed)
}

/// Whether the changed document has the blocks it had, plus one when a paragraph was added, with the
/// new text as one block of the right kind at its place.
fn reads_as_one_block(
    document: &Document,
    (at, place): (usize, ParagraphPlace),
    text: &str,
    changed: &str,
) -> Result<(), ParagraphError> {
    let next = document.reread(changed.to_owned());
    let (count, index) = match place {
        ParagraphPlace::Replace => (document.blocks().len(), at),
        ParagraphPlace::After => (document.blocks().len() + 1, at + 1),
    };
    let block = next
        .blocks()
        .get(index)
        .filter(|_| next.blocks().len() == count)
        .ok_or(ParagraphError::NotOneBlock)?;
    let kind = match place {
        ParagraphPlace::Replace => document.blocks()[at].kind,
        ParagraphPlace::After => BlockKind::Paragraph,
    };
    if next.text_of(block) != text || block.kind != kind {
        return Err(ParagraphError::NotOneBlock);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const FRONT: &str = "---\ntype: Zeed\nx-other: «guardado»\n---\n";
    const BODY: &str = "# Semilla\n\nNora se queda en el puerto.\n\n- Iris: teme quedarse sola.\n- Theo: calla.\n\n| a | b |\n| --- | --- |\n| 1 | 2 |\n\nÚltimo párrafo, sin tocar.\n";

    fn document() -> Document {
        Document::parse(format!("{FRONT}{BODY}"))
    }

    #[test]
    fn a_replaced_paragraph_changes_only_its_own_bytes() -> Result<(), ParagraphError> {
        let doc = document();
        let source = doc.source().to_owned();
        let old = "Nora se queda en el puerto.";
        let new = "**Nora** se queda en el puerto (decidido).";
        let changed = change_paragraph(&doc, 1, ParagraphPlace::Replace, new)?;
        let start = source.find(old).unwrap_or_default();
        assert_eq!(&changed[..start], &source[..start], "every byte before");
        assert_eq!(
            &changed[start + new.len()..],
            &source[start + old.len()..],
            "every byte after"
        );
        assert_eq!(changed, source.replacen(old, new, 1));
        Ok(())
    }

    #[test]
    fn a_list_takes_its_marks_and_stays_one_list() -> Result<(), ParagraphError> {
        let doc = document();
        let new = "- **Iris**: teme quedarse sola.\n- **Theo**: calla.";
        let changed = change_paragraph(&doc, 2, ParagraphPlace::Replace, new)?;
        assert_eq!(
            changed,
            doc.source()
                .replacen("- Iris: teme quedarse sola.\n- Theo: calla.", new, 1)
        );
        Ok(())
    }

    #[test]
    fn a_paragraph_added_after_a_block_leaves_the_rest_as_it_was() -> Result<(), ParagraphError> {
        let doc = document();
        let changed = change_paragraph(&doc, 1, ParagraphPlace::After, "Una frase de muestra.")?;
        assert_eq!(
            changed,
            doc.source().replacen(
                "Nora se queda en el puerto.\n",
                "Nora se queda en el puerto.\n\nUna frase de muestra.\n",
                1
            )
        );
        let last = doc.blocks().len() - 1;
        let at_the_end = change_paragraph(&doc, last, ParagraphPlace::After, "Cierre.")?;
        assert_eq!(at_the_end, format!("{}\nCierre.\n", doc.source()));
        Ok(())
    }

    #[test]
    fn a_heading_a_table_or_a_missing_block_is_refused() {
        let doc = document();
        assert_eq!(
            change_paragraph(&doc, 0, ParagraphPlace::Replace, "# **Semilla**"),
            Err(ParagraphError::NotProse(0))
        );
        assert_eq!(
            change_paragraph(&doc, 3, ParagraphPlace::Replace, "| a |"),
            Err(ParagraphError::NotProse(3))
        );
        assert_eq!(
            change_paragraph(&doc, 9, ParagraphPlace::Replace, "x"),
            Err(ParagraphError::NoBlock(9))
        );
    }

    #[test]
    fn a_text_that_would_split_or_change_the_block_is_refused() {
        let doc = document();
        for text in [
            "Nora se queda.\n\nY otro párrafo.",
            "# Nora se queda.",
            "- Nora se queda.",
            "",
        ] {
            assert_eq!(
                change_paragraph(&doc, 1, ParagraphPlace::Replace, text),
                Err(ParagraphError::NotOneBlock),
                "{text:?}"
            );
        }
        assert_eq!(
            change_paragraph(&doc, 1, ParagraphPlace::After, "- una lista"),
            Err(ParagraphError::NotOneBlock)
        );
    }

    #[test]
    fn crlf_line_endings_stay_crlf() -> Result<(), ParagraphError> {
        let doc = Document::parse("Uno.\r\n\r\nDos.\r\n".to_owned());
        let changed = change_paragraph(&doc, 0, ParagraphPlace::After, "Medio.")?;
        assert_eq!(changed, "Uno.\r\n\r\nMedio.\r\n\r\nDos.\r\n");
        Ok(())
    }
}
