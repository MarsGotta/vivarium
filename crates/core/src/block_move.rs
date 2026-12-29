//! Taking blocks out of a file and putting them at the end of another, byte for byte.
//!
//! A block that moves keeps the bytes it had. What stays in the file it leaves is untouched but for the blank
//! line that parted the block from its neighbour, and what receives it keeps every byte it had and gains the
//! block after its last one, parted by one blank line.

use std::collections::HashSet;
use std::ops::Range;

use crate::document::{BlockKind, Document};
use crate::error::EditError;
use crate::scenes::{MarkerBlock, marker_block};

impl Document {
    /// The file's text without the blocks named by `ids`, and the text of each of them in the order the file
    /// holds them. A scene break and the marker of a scene stay in their part, so naming one is refused.
    ///
    /// # Errors
    /// When an id names no block, is named twice, or names a block of a scene's own structure.
    pub fn without_blocks(&self, ids: &[String]) -> Result<(String, Vec<String>), EditError> {
        let mut seen = HashSet::new();
        let mut gone = Vec::new();
        for id in ids {
            let at = self
                .blocks()
                .iter()
                .position(|block| block.id == *id)
                .filter(|_| seen.insert(id.as_str()))
                .ok_or_else(|| EditError::UnknownBlock(id.clone()))?;
            let block = &self.blocks()[at];
            if marker_block(block.kind, self.text_of(block)) != MarkerBlock::No
                || block.kind == (BlockKind::Fixed { rule: true })
            {
                return Err(EditError::NotMovable(id.clone()));
            }
            gone.push(at);
        }
        let gone = self.with_their_marks(gone);
        let texts = self.pieces_of(&gone);
        let mut source = self.source().to_owned();
        // Neighbours that leave together go as one piece: each cut is made from the end of the file, so it never moves
        // the bytes a later cut names.
        for run in gone.chunk_by(|a, b| a + 1 == *b).rev() {
            source.replace_range(self.leaving(run), "");
        }
        Ok((source, texts))
    }

    /// The blocks that leave, each with the line that says its mark, in the order of the file.
    fn with_their_marks(&self, mut gone: Vec<usize>) -> Vec<usize> {
        let marks: Vec<usize> = gone
            .iter()
            .filter_map(|&at| at.checked_sub(1))
            .filter(|&before| self.mark_line(&self.blocks()[before]).is_some())
            .collect();
        gone.extend(marks);
        gone.sort_unstable();
        gone.dedup();
        gone
    }

    /// The text of each block that leaves; a mark and its block are one piece.
    fn pieces_of(&self, gone: &[usize]) -> Vec<String> {
        let mut pieces = Vec::new();
        let mut mark = String::new();
        for &at in gone {
            let block = &self.blocks()[at];
            let text = self.text_of(block);
            if self.mark_line(block).is_some() {
                mark = format!("{text}{}", self.eol());
            } else {
                pieces.push(format!("{}{text}", std::mem::take(&mut mark)));
            }
        }
        pieces
    }

    /// The bytes that go with a run of neighbouring blocks: the run and the blank line that follows it, or, for the last
    /// blocks, the one before it.
    fn leaving(&self, run: &[usize]) -> Range<usize> {
        let blocks = self.blocks();
        let (first, last) = (run[0], run[run.len() - 1]);
        match (blocks.get(last + 1), first.checked_sub(1)) {
            (Some(next), _) => blocks[first].span.start..next.span.start,
            (None, Some(before)) => blocks[before].span.end..blocks[last].span.end,
            (None, None) => blocks[first].span.start..blocks[last].span.end,
        }
    }

    /// The file's text with `texts` after its last block, each parted from the one before by one blank line.
    #[must_use]
    pub fn with_blocks_appended(&self, texts: &[String]) -> String {
        let eol = self.eol();
        let mut source = self.source().to_owned();
        let mut added = String::new();
        for (n, text) in texts.iter().enumerate() {
            if n > 0 || !self.blocks().is_empty() {
                added.push_str(eol);
                added.push_str(eol);
            }
            added.push_str(text);
        }
        match self.blocks().last() {
            Some(last) => source.insert_str(last.span.end, &added),
            None => {
                // No block: what the body holds is blank lines, which go, and the blocks end with a line break.
                source.replace_range(self.body_start.., "");
                source.push_str(&added);
                source.push_str(eol);
            }
        }
        source
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ids(document: &Document, texts: &[&str]) -> Vec<String> {
        document
            .blocks()
            .iter()
            .filter(|block| texts.contains(&document.text_of(block)))
            .map(|block| block.id.clone())
            .collect()
    }

    const SOURCE: &str = "---\ntype: Branch\n---\n\nUno.\n\n<!-- nota: no tocar -->\n\nTres.\n";

    #[test]
    fn a_comment_leaves_with_its_bytes_and_the_rest_stays() -> Result<(), EditError> {
        let document = Document::parse(SOURCE.to_owned());
        let (left, moved) =
            document.without_blocks(&ids(&document, &["<!-- nota: no tocar -->"]))?;
        assert_eq!(moved, vec!["<!-- nota: no tocar -->".to_owned()]);
        assert_eq!(left, "---\ntype: Branch\n---\n\nUno.\n\nTres.\n");
        Ok(())
    }

    #[test]
    fn the_last_block_leaves_with_the_blank_line_before_it() -> Result<(), EditError> {
        let document = Document::parse(SOURCE.to_owned());
        let (left, _) = document.without_blocks(&ids(&document, &["Tres."]))?;
        assert_eq!(
            left,
            "---\ntype: Branch\n---\n\nUno.\n\n<!-- nota: no tocar -->\n"
        );
        Ok(())
    }

    #[test]
    fn blocks_go_in_the_order_the_file_holds_them_and_arrive_at_the_end() -> Result<(), EditError> {
        let document = Document::parse(SOURCE.to_owned());
        let all = ids(&document, &["Tres.", "Uno."]);
        let (left, moved) = document.without_blocks(&all)?;
        assert_eq!(moved, vec!["Uno.".to_owned(), "Tres.".to_owned()]);
        assert_eq!(left, "---\ntype: Branch\n---\n\n<!-- nota: no tocar -->\n");
        let target = Document::parse("---\ntype: Branch\n---\n\nAlfa.\r\n".to_owned());
        assert_eq!(
            target.with_blocks_appended(&moved),
            "---\ntype: Branch\n---\n\nAlfa.\n\nUno.\n\nTres.\r\n"
        );
        Ok(())
    }

    #[test]
    fn any_choice_of_blocks_leaves_every_other_block_with_its_bytes() -> Result<(), EditError> {
        let words = [
            "Uno.",
            "Dos,\ncon dos líneas.",
            "Tres.",
            "Cuatro.",
            "Cinco.",
        ];
        for (gap, end) in [("\n\n", "\n"), ("\n\n\n", ""), ("\r\n\r\n", "\r\n")] {
            let front = "---\ntype: Branch\n---\n\n";
            let document = Document::parse(format!("{front}{}{end}", words.join(gap)));
            for choice in 1u32..1 << words.len() {
                let (gone, stay): (Vec<_>, Vec<_>) =
                    (0..words.len()).partition(|n| choice & (1 << n) != 0);
                let named: Vec<String> = gone
                    .iter()
                    .map(|&n| document.blocks()[n].id.clone())
                    .collect();
                let (left, moved) = document.without_blocks(&named)?;
                let kept: Vec<&str> = stay.iter().map(|&n| words[n]).collect();
                assert_eq!(moved, gone.iter().map(|&n| words[n]).collect::<Vec<_>>());
                assert_eq!(left, format!("{front}{}{end}", kept.join(gap)), "{gone:?}");
            }
        }
        Ok(())
    }

    #[test]
    fn an_empty_part_receives_the_block_as_its_only_one() {
        let target = Document::parse("---\ntype: Branch\n---\n".to_owned());
        assert_eq!(
            target.with_blocks_appended(&["Uno.".to_owned()]),
            "---\ntype: Branch\n---\nUno.\n"
        );
    }

    #[test]
    fn e155_a_mark_leaves_with_its_block() -> Result<(), EditError> {
        let source = "Uno.\n\n<!-- vivarium: only-me -->\nDos.\n\nTres.\n";
        let document = Document::parse(source.to_owned());
        let (left, moved) = document.without_blocks(&ids(&document, &["Dos."]))?;
        assert_eq!(left, "Uno.\n\nTres.\n");
        assert_eq!(moved, ["<!-- vivarium: only-me -->\nDos."]);
        Ok(())
    }

    #[test]
    fn a_scene_break_is_refused() {
        let document = Document::parse("Uno.\n\n---\n\nDos.\n".to_owned());
        let rules: Vec<String> = document
            .blocks()
            .iter()
            .filter(|block| block.kind == (BlockKind::Fixed { rule: true }))
            .map(|block| block.id.clone())
            .collect();
        assert_eq!(rules.len(), 1);
        assert!(matches!(
            document.without_blocks(&rules),
            Err(EditError::NotMovable(_))
        ));
    }

    #[test]
    fn a_block_that_is_not_there_is_refused() {
        let document = Document::parse("Uno.\n".to_owned());
        assert!(matches!(
            document.without_blocks(&["nope".to_owned()]),
            Err(EditError::UnknownBlock(_))
        ));
    }
}
