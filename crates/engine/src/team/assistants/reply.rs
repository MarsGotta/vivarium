//! What a program answers, however it says it.

use serde_json::Value;

/// What a reply of the chat tells as it is written.
pub(crate) enum ChatOutput<'a> {
    Connected(Option<&'a str>),
    Text(&'a str),
    ResultText(&'a str),
    ResetAt(Option<u64>),
    /// The tools Claude Code's launch listed that are none of Vivarium's, for the turn's journal.
    Unknown(Vec<String>),
    /// The reply starts again from nothing: what came before it was lost with its process.
    Restart,
}

/// What a turn with no tool answered, still to be read, and the model that said it, when one did.
pub(super) struct Said {
    pub(super) answer: Value,
    pub(super) model: Option<String>,
}
