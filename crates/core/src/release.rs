//! What goes out when a text is published, block by block (P20): the species says what usually does,
//! and a comment on the line before a block says the block does otherwise.

use std::collections::BTreeMap;

use crate::scenes::{MarkerBlock, marker_block};
use crate::work_blocks::WorkBlock;
use crate::{Block, BlockKind, Document};

/// What the species of a work sends out when it is published.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum GoesOut {
    /// Only the text.
    #[default]
    Text,
    /// All but lists of tasks, views of the roots, forms and what is marked.
    All,
}

/// What the author said of one block.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BlockMark {
    /// «Solo para mí»: it never goes out.
    OnlyMe,
    /// «Que salga»: it goes out though its species would keep it.
    GoesOut,
}

impl BlockMark {
    /// The mark a line says, when the line is one.
    #[must_use]
    pub fn read(line: &str) -> Option<Self> {
        match line.trim() {
            "<!-- vivarium: only-me -->" => Some(Self::OnlyMe),
            "<!-- vivarium: goes-out -->" => Some(Self::GoesOut),
            _ => None,
        }
    }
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
    /// The mark each marked block carries, by its id. A mark line is a block of its own and speaks
    /// of the block after it.
    #[must_use]
    pub fn block_marks(&self) -> BTreeMap<&str, BlockMark> {
        let mut marks = BTreeMap::new();
        let mut pending = None;
        for block in self.blocks() {
            if let Some(mark) = self.mark_line(block) {
                pending = Some(mark);
            } else if marker_block(block.kind, self.text_of(block)) != MarkerBlock::No {
                // A scene's marker written between a mark and its block does not take the mark.
            } else if let Some(mark) = pending.take() {
                marks.insert(block.id.as_str(), mark);
            }
        }
        marks
    }

    /// The mark `block` is, when it is a mark line and not a block of the text.
    #[must_use]
    pub fn mark_line(&self, block: &Block) -> Option<BlockMark> {
        (block.kind == BlockKind::Fixed { rule: false })
            .then(|| BlockMark::read(self.text_of(block)))
            .flatten()
    }
}
