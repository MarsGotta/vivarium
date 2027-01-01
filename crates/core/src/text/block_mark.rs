//! The line that says of the block under it whether it goes out. It is a leaf: the blocks are cut around it.

/// What the author said of one block.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BlockMark {
    /// «Solo para mí»: it never goes out.
    OnlyMe,
    /// «Que salga»: it goes out though its species would keep it.
    GoesOut,
}

/// The line that says «Solo para mí», as Vivarium writes it.
pub(crate) const ONLY_ME: &str = "<!-- vivarium: only-me -->";

impl BlockMark {
    /// The mark a line says, when the line is one.
    #[must_use]
    pub fn read(line: &str) -> Option<Self> {
        match line.trim() {
            ONLY_ME => Some(Self::OnlyMe),
            "<!-- vivarium: goes-out -->" => Some(Self::GoesOut),
            _ => None,
        }
    }
}
