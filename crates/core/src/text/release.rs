//! What goes out when a text is published, block by block (P20): the species says what usually does,
//! and a comment on the line before a block says the block does otherwise.

use std::collections::BTreeMap;

use crate::text::block_mark::BlockMark;
use crate::text::document::{Block, BlockKind, Document};
use crate::text::scenes::{MarkerBlock, marker_block};
use crate::text::work_blocks::WorkBlock;

/// What the species of a work sends out when it is published.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum GoesOut {
    /// Only the text.
    #[default]
    Text,
    /// All but lists of tasks, views of the roots, forms and what is marked.
    All,
}

impl GoesOut {
    /// Whether a block that is `work` and carries `mark` stays in Vivarium.
    #[must_use]
    pub fn keeps(self, mark: Option<BlockMark>, work: Option<WorkBlock>) -> bool {
        match (mark, work) {
            (Some(BlockMark::OnlyMe), _) => true,
            (Some(BlockMark::GoesOut), _) => false,
            (None, None) => false,
            (None, Some(kind)) => {
                self == Self::Text
                    || matches!(kind, WorkBlock::Tasks | WorkBlock::View | WorkBlock::Form)
            }
        }
    }
}

impl Document {
    /// The mark each marked block carries, by its id.
    #[must_use]
    pub fn block_marks(&self) -> BTreeMap<&str, BlockMark> {
        self.marked()
            .map(|(block, _, mark)| (block.id.as_str(), mark))
            .collect()
    }

    /// Each marked block, the line that marks it and what it says. A mark line is a block of its own
    /// and speaks of the block after it.
    pub(crate) fn marked(&self) -> impl Iterator<Item = (&Block, &Block, BlockMark)> {
        let mut pending = None;
        self.blocks().iter().filter_map(move |block| {
            if let Some(mark) = self.mark_line(block) {
                pending = Some((block, mark));
                None
            } else if marker_block(block.kind, self.text_of(block)) != MarkerBlock::No {
                // A scene's marker written between a mark and its block does not take the mark.
                None
            } else {
                pending.take().map(|(line, mark)| (block, line, mark))
            }
        })
    }

    /// The lines that mark block `id`, ready to stand above a copy of it or above its second half; empty when
    /// it needs none.
    #[must_use]
    pub fn mark_above(&self, id: &str) -> String {
        let Some(at) = self.blocks().iter().position(|block| block.id == id) else {
            return String::new();
        };
        let mut above = self
            .marked()
            .find(|(marked, ..)| marked.id == id)
            .map_or_else(String::new, |(_, line, _)| {
                format!("{}{}", self.text_of(line), self.eol())
            });
        self.hold_copy(&mut above, at);
        above
    }

    /// The mark lines that wait for block `at`, in the order of the file; `at` may be one past the last block. A
    /// scene's marker among them does not take them.
    pub(crate) fn marks_over(&self, at: usize) -> Vec<usize> {
        let mark = |before: usize| self.mark_line(&self.blocks()[before]).is_some();
        let marker = |before: usize| {
            let block = &self.blocks()[before];
            marker_block(block.kind, self.text_of(block)) != MarkerBlock::No
        };
        let mut found: Vec<usize> = (0..at)
            .rev()
            .take_while(|&before| mark(before) || marker(before))
            .filter(|&before| mark(before))
            .collect();
        found.reverse();
        found
    }

    /// Where the marks of block `at` start: `at` itself when it has none.
    pub(crate) fn marks_from(&self, at: usize) -> usize {
        self.marks_over(at).first().copied().unwrap_or(at)
    }

    /// The mark `block` is, when it is a mark line and not a block of the text.
    #[must_use]
    pub fn mark_line(&self, block: &Block) -> Option<BlockMark> {
        (block.kind == BlockKind::Fixed { rule: false })
            .then(|| BlockMark::read(self.text_of(block)))
            .flatten()
    }
}
