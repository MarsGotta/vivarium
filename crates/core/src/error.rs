use thiserror::Error;

/// Why an edit could not be turned into bytes.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum EditError {
    /// An edit points at a block the document does not have, or asks to change a block that cannot change.
    #[error("the edit refers to a block the document does not have: {0}")]
    UnknownBlock(String),
    /// The edits leave out a block the editor cannot model, which only the file's own text may hold.
    #[error("the edit would remove a block the editor cannot model: {0}")]
    FixedBlockRemoved(String),
    /// The block holds a scene's own structure (a scene break or a scene marker), which stays in its part.
    #[error("the block belongs to its part's scenes and cannot go to another file: {0}")]
    NotMovable(String),
    /// The edited text cannot be written as Markdown that reads back as the same text.
    #[error("the edited paragraph cannot be written so that it reads back as typed")]
    NotRepresentable,
}
