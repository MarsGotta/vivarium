//! Taking blocks out of a file and putting them at the end of another, byte for byte.
//!
//! A block that moves keeps the bytes it had. What stays in the file it leaves is untouched but for the blank
//! line that parted the block from its neighbour, and what receives it keeps every byte it had and gains the
//! block after its last one, parted by one blank line.

use std::collections::HashSet;

use crate::base::error::EditError;
use crate::text::block_mark::ONLY_ME;
use crate::text::document::{Block, BlockKind, Document};
use crate::text::private::under_mark;
use crate::text::scenes::{MarkerBlock, marker_block};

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
        Ok((self.cut_out(&gone), self.pieces_of(&gone)))
    }

    /// The text without the blocks at `gone`, which are in the order of the file. What a mark ran on to under
    /// them stays back.
    pub(crate) fn cut_out(&self, gone: &[usize]) -> String {
        let mut source = self.source().to_owned();
        // Where the blocks that a mark ran on to start under a cut, counted from the end (no earlier cut moves
        // that), and how far into each it reached.
        let mut held = Vec::new();
        // Neighbours that leave together go as one piece: each cut is made from the end of the file, so it never moves
        // the bytes a later cut names.
        for run in gone.chunk_by(|a, b| a + 1 == *b).rev() {
            let next = run[run.len() - 1] + 1;
            let (bytes, gap) = self.cut(run[0]..next);
            let shift = bytes.start + gap.len();
            let was = bytes.end;
            source.replace_range(bytes, &gap);
            // What stands past a block that leaves too is seen to by the cut of that one.
            if let Some(below) = self.words_from(next)
                && !gone.iter().any(|at| (next..=below).contains(at))
                && let Some(reach) = self.mark_reach(below)
            {
                let from_end = source.len() - (self.blocks()[below].span.start - was + shift);
                held.push((from_end, reach));
            }
        }
        self.keep_headless(&mut source);
        for (from_end, reach) in held.into_iter().rev() {
            let at = source.len() - from_end;
            self.keep_back(&mut source, at, reach);
        }
        source
    }

    /// The first block from `at` on with words of the author's: a row has none, nor has a comment alone, as a mark
    /// or a marker is.
    pub(crate) fn words_from(&self, at: usize) -> Option<usize> {
        let silent = |block: &Block| {
            let rest = self.text_of(block).trim().strip_prefix("<!--");
            block.kind == (BlockKind::Fixed { rule: true })
                || rest.is_some_and(|rest| rest.find("-->").map(|end| end + 3) == Some(rest.len()))
        };
        (at..self.blocks().len()).find(|&found| !silent(&self.blocks()[found]))
    }

    /// How far into the block at `at` the lines of a mark run over it: to its last byte, or only into its
    /// first lines; nothing when they do not get to it.
    pub(crate) fn mark_reach(&self, at: usize) -> Option<usize> {
        let span = &self.blocks()[at].span;
        let under = |byte: usize| under_mark(self.body(), byte - self.body_start);
        under(span.start).then(|| {
            if under(span.end - 1) {
                span.len() - 1
            } else {
                0
            }
        })
    }

    /// Writes «Solo para mí» over the block that starts at `at` of `next`, this file changed, unless what is
    /// written there still runs as far into it.
    pub(crate) fn keep_back(&self, next: &mut String, at: usize, reach: usize) {
        if !under_mark(&next[self.body_start..], at + reach - self.body_start) {
            next.insert_str(at, &format!("{ONLY_ME}{}", self.eol()));
        }
    }

    /// Adds «Solo para mí» to `above`, the lines that are to stand over a copy of the block at `at`, when the block is
    /// kept back only because a mark runs on to it: where the copy arrives, nothing would.
    pub(crate) fn hold_copy(&self, above: &mut String, at: usize) {
        let text = self.text_of(&self.blocks()[at]);
        if let Some(reach) = self.mark_reach(at)
            && !under_mark(&format!("{above}{text}"), above.len() + reach)
        {
            above.push_str(&format!("{ONLY_ME}{}", self.eol()));
        }
    }

    /// The blocks that leave, each with the lines that say its mark, in the order of the file.
    fn with_their_marks(&self, mut gone: Vec<usize>) -> Vec<usize> {
        let marks: Vec<usize> = gone.iter().flat_map(|&at| self.marks_over(at)).collect();
        gone.extend(marks);
        gone.sort_unstable();
        gone.dedup();
        gone
    }

    /// The text of each block that leaves; a mark and its block are one piece, and a block that another's mark
    /// ran on to takes one: where it arrives it stands on its own.
    fn pieces_of(&self, gone: &[usize]) -> Vec<String> {
        let mut pieces = Vec::new();
        let mut piece = String::new();
        for &at in gone {
            let block = &self.blocks()[at];
            if self.mark_line(block).is_none() {
                self.hold_copy(&mut piece, at);
                piece.push_str(self.text_of(block));
                pieces.push(std::mem::take(&mut piece));
                continue;
            }
            piece.push_str(self.text_of(block));
            // What parted a mark from what is under it goes too: a blank line says what the copy keeps back.
            let below = gone.contains(&(at + 1)).then(|| &self.blocks()[at + 1]);
            piece.push_str(below.map_or(self.eol(), |below| {
                &self.source()[block.span.end..below.span.start]
            }));
        }
        pieces
    }

    /// The file's text with `texts` after its last block, each parted from the one before by one blank line.
    /// A mark at the end of the file that no block stands under stays after them: before them it would
    /// speak of the first that arrives, and say of it what the author never did.
    #[must_use]
    pub fn with_blocks_appended(&self, texts: &[String]) -> String {
        match self.mark_with_no_block() {
            Some(at) if !texts.is_empty() => self.with_blocks_before(at, texts),
            _ => self.with_blocks_last(texts),
        }
    }

    /// The first mark line after the last block that a mark can speak of.
    fn mark_with_no_block(&self) -> Option<usize> {
        self.marks_over(self.blocks().len()).first().copied()
    }

    /// `texts` one after another, each but the first parted from what stands above it.
    fn parted<'a>(&self, mut above: Option<&'a str>, texts: &'a [String]) -> String {
        let mut added = String::new();
        for text in texts {
            if let Some(above) = above {
                added.push_str(&self.parting(above, &self.blank_line(), text));
            }
            added.push_str(text);
            above = Some(text);
        }
        added
    }

    fn with_blocks_last(&self, texts: &[String]) -> String {
        let mut source = self.source().to_owned();
        let last = self.blocks().last();
        let added = self.parted(last.map(|last| self.text_of(last)), texts);
        match last {
            Some(last) => source.insert_str(last.span.end, &added),
            None => {
                // No block: what the body holds is blank lines, which go, and the blocks end with a line break.
                source.replace_range(self.body_start.., "");
                source.push_str(&added);
                source.push_str(self.eol());
            }
        }
        source
    }

    /// `texts` between the block at `at` and what stands above it.
    fn with_blocks_before(&self, at: usize, texts: &[String]) -> String {
        let mark = &self.blocks()[at];
        let above = at.checked_sub(1).map(|at| &self.blocks()[at]);
        let from = above.map_or(mark.span.start, |above| above.span.end);
        let gap = &self.source()[from..mark.span.start];
        let mut added = self.parted(above.map(|above| self.text_of(above)), texts);
        let last = texts.last().map_or("", String::as_str);
        let under = if above.is_some() {
            gap.to_owned()
        } else {
            self.blank_line()
        };
        added.push_str(&self.parting(last, &under, self.text_of(mark)));
        let mut source = self.source().to_owned();
        source.replace_range(from..mark.span.start, &added);
        source
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::text::release::GoesOut;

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
    fn what_arrives_does_not_fall_under_a_mark_with_no_block() {
        for mark in ["<!-- vivarium: only-me -->", "<!-- vivarium: goes-out -->"] {
            for (held, grown) in [
                (
                    format!("Uno.\n\n{mark}\n"),
                    format!("Uno.\n\nLlega.\n\n{mark}\n"),
                ),
                (
                    format!("Uno.\r\n{mark}\r\n"),
                    format!("Uno.\r\n\r\nLlega.\r\n{mark}\r\n"),
                ),
                (
                    format!("---\ntype: Branch\n---\n\n{mark}\n"),
                    format!("---\ntype: Branch\n---\n\nLlega.\n\n{mark}\n"),
                ),
            ] {
                let arrived = Document::parse(held).with_blocks_appended(&["Llega.".to_owned()]);
                assert_eq!(arrived, grown);
                assert!(Document::parse(arrived).block_marks().is_empty());
            }
        }
    }

    #[test]
    fn what_a_block_stood_between_does_not_run_together_when_it_goes() -> Result<(), EditError> {
        for (source, title, left) in [
            ("Uno.\n# Título\nDos.\n", "# Título", "Uno.\n\nDos.\n"),
            (
                "> Uno.\r\nFuera.\r\n> Dos.\r\n",
                "Fuera.",
                "> Uno.\r\n\r\n> Dos.\r\n",
            ),
            ("# Título\nFuera.\nDos.\n", "Fuera.\nDos.", "# Título\n"),
            (
                "- uno\n- dos\n\nFuera.\n\n  Sangría.\n",
                "Fuera.",
                "- uno\n- dos\n\n<!-- -->\n\n  Sangría.\n",
            ),
        ] {
            let document = Document::parse(source.to_owned());
            assert_eq!(document.without_blocks(&ids(&document, &[title]))?.0, left);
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
    fn a_block_that_arrives_after_code_the_file_leaves_open_is_no_code() {
        let target = Document::parse("```\nuna\n".to_owned());
        assert_eq!(
            target.with_blocks_appended(&[
                "Uno.".to_owned(),
                "```\ndos".to_owned(),
                "Tres.".to_owned()
            ]),
            "```\nuna\n```\n\nUno.\n\n```\ndos\n```\n\nTres.\n"
        );
    }

    #[test]
    fn an_indented_paragraph_that_arrives_under_a_list_is_none_of_its_items() {
        let target = Document::parse("- uno\n- dos\n".to_owned());
        assert_eq!(
            target.with_blocks_appended(&["  Sangría.".to_owned(), "Tres.".to_owned()]),
            "- uno\n- dos\n\n<!-- -->\n\n  Sangría.\n\nTres.\n"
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
    fn every_mark_that_waits_for_a_block_leaves_with_it() -> Result<(), EditError> {
        const KEPT: &str = "<!-- vivarium: only-me -->";
        const SENT: &str = "<!-- vivarium: goes-out -->";
        for (source, left, piece) in [
            (
                format!("Uno.\n\n{SENT}\n{KEPT}\nDos.\n"),
                "Uno.\n".to_owned(),
                format!("{SENT}\n{KEPT}\nDos."),
            ),
            (
                format!("Uno.\n\n{KEPT}\n\n<!-- scene: abc123 -->\n\nDos.\n"),
                "Uno.\n\n<!-- scene: abc123 -->\n".to_owned(),
                format!("{KEPT}\nDos."),
            ),
        ] {
            let document = Document::parse(source);
            let (rest, moved) = document.without_blocks(&ids(&document, &["Dos."]))?;
            assert_eq!((rest, moved), (left, vec![piece]));
        }
        Ok(())
    }

    /// The lines a file sends out, without the blank ones and the rows between scenes.
    fn words_out(source: &str) -> String {
        let plain = Document::parse(source.to_owned()).publishing_copy().plain;
        let lines = plain.lines().filter(|line| !matches!(*line, "" | "***"));
        lines.collect::<Vec<_>>().join("|")
    }

    #[test]
    fn what_a_mark_runs_on_to_stays_back_wherever_the_blocks_go() -> Result<(), EditError> {
        const KEPT: &str = "<!-- vivarium: only-me -->";
        // Under «Solo para mí», what no blank line parts from the block is kept back too.
        for (body, gone, left, piece) in [
            (
                format!("Uno.\n\n{KEPT}\nNotas.\n# Secreto\n"),
                "Notas.",
                format!("Uno.\n\n{KEPT}\n# Secreto\n"),
                format!("{KEPT}\nNotas."),
            ),
            (
                format!("Uno.\n\n{KEPT}\n# Notas\nSecreto.\n\nDos.\n"),
                "Secreto.",
                format!("Uno.\n\n{KEPT}\n# Notas\n\nDos.\n"),
                format!("{KEPT}\nSecreto."),
            ),
        ] {
            let document = Document::parse(body);
            let (rest, moved) = document.without_blocks(&ids(&document, &[gone]))?;
            assert_eq!((rest.as_str(), &moved), (left.as_str(), &vec![piece]));
            let there = Document::parse("Allí.\n".to_owned()).with_blocks_appended(&moved);
            assert_eq!(words_out(&there), "Allí.");
            assert!(!words_out(&rest).contains("Secreto"), "{rest:?}");
        }
        Ok(())
    }

    #[test]
    fn a_block_past_two_that_leave_is_held_where_it_stands() -> Result<(), EditError> {
        let document = Document::parse(
            "<!-- vivarium: only-me -->\nUno.\n<!-- nota -->\n# Dos\n# Tres\n".to_owned(),
        );
        let (left, _) = document.without_blocks(&ids(&document, &["Uno.", "# Dos"]))?;
        assert_eq!(words_out(&left), "", "{left:?}");
        Ok(())
    }

    #[test]
    fn a_table_a_mark_ran_through_is_held_to_its_last_row() -> Result<(), EditError> {
        let source = "<!-- vivarium: only-me -->\n\n* * *\n<!-- vivarium: only-me -->\nUno.\n\
| a |\n|---|\n| secreto |\n";
        let document = Document::parse(source.to_owned());
        let (left, _) = document.without_blocks(&ids(&document, &["Uno."]))?;
        let sent = Document::parse(left.clone()).publishing_copy_of(GoesOut::All);
        assert!(!sent.plain.contains("secreto"), "{left:?}");
        Ok(())
    }

    #[test]
    fn a_block_marked_to_go_out_that_a_mark_ran_on_to_does_not_go_out_where_it_arrives()
    -> Result<(), EditError> {
        let source =
            "<!-- vivarium: only-me -->\nUno.\n<!-- vivarium: goes-out -->\nSecreto.\n".to_owned();
        let document = Document::parse(source);
        let (_, moved) = document.without_blocks(&ids(&document, &["Secreto."]))?;
        let there = Document::parse("Allí.\n".to_owned()).with_blocks_appended(&moved);
        assert_eq!(words_out(&there), "Allí.", "{there:?}");
        Ok(())
    }

    #[test]
    fn a_row_a_mark_ran_on_to_takes_no_mark_that_would_keep_back_what_follows()
    -> Result<(), EditError> {
        let row = "* * *\n<!-- scene: abc123 -->\n\nDos.\n";
        let document = Document::parse(format!("<!-- vivarium: only-me -->\nUno.\n{row}"));
        let (left, _) = document.without_blocks(&ids(&document, &["Uno."]))?;
        assert_eq!(left, row);
        Ok(())
    }

    #[test]
    fn a_copy_of_what_a_mark_ran_on_to_is_marked() {
        let document =
            Document::parse("<!-- vivarium: only-me -->\n# Notas\nSecreto.\n".to_owned());
        let marks: Vec<String> = (document.blocks().iter())
            .map(|block| document.mark_above(&block.id))
            .collect();
        let line = "<!-- vivarium: only-me -->\n";
        assert_eq!(marks, ["", line, line]);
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
