//! A conversation of the chat kept as a note of the notebook: what was asked and answered, as Markdown of the author's own.

use super::chat::load;
use super::notebook_marks::MarkedEntry;
use super::{Engine, lock};
use crate::ai::chat::{self, ChatStage, ChatTurn};
use crate::error::EngineError;
use crate::notebook::{self, NewEntry};
use crate::store::{self, Directory};
use crate::tree;

impl Engine {
    /// Keeps a conversation as a new note of the notebook, with its name, today's day and the part it is about when it is
    /// about one alone. The conversation stays as it was, and a later answer does not reach the note.
    ///
    /// # Errors
    /// If there is no such conversation, nothing in it is answered yet, or the store cannot write the note.
    pub fn save_conversation_as_note(
        &self,
        work_id: &str,
        conversation_id: &str,
    ) -> Result<MarkedEntry, EngineError> {
        let answering = lock(&self.server).active_conversation() == Some(conversation_id);
        let entry = {
            let mut state = lock(&self.state);
            let path = state.work(work_id)?;
            let config = self.notebook_config(&path)?;
            let work = Directory::open(&path)?;
            let _files = store::review::lock_at(&work)?;
            let talk = load(&chat::file(&work, conversation_id)?, conversation_id)?;
            let turns: Vec<&ChatTurn> = talk
                .turns
                .iter()
                .filter(|turn| !turn.answer.trim().is_empty())
                .filter(|turn| !(answering && matches!(turn.stage, ChatStage::Thinking)))
                .collect();
            if turns.is_empty() {
                return Err(EngineError::Invalid(
                    "nothing in this conversation is answered yet".to_owned(),
                ));
            }
            let nodes = tree::scan_open(&work, &self.work_kit(&path));
            let about = only_part(&turns).filter(|id| nodes.iter().any(|node| node.id == *id));
            let today = self.today();
            let new = NewEntry {
                kind: notebook::NOTE,
                title: &talk.title,
                date: today.get(..10).unwrap_or(&today),
                about,
                conversation: Some(conversation_id),
                body: &told(&turns),
            };
            notebook::create(&mut state.store, &work, &config, &new)?
        };
        self.kept_entry(work_id, entry, None)
    }
}

/// The part every question that names one is about, or none when they name several.
fn only_part<'a>(turns: &[&'a ChatTurn]) -> Option<&'a str> {
    let mut parts = turns
        .iter()
        .filter_map(|turn| turn.branch.as_ref())
        .map(|branch| branch.id.as_str());
    let first = parts.next()?;
    parts.all(|part| part == first).then_some(first)
}

/// The turns as Markdown: what the author asked, with the words it was about, as a quote, and the answer below as it was written.
fn told(turns: &[&ChatTurn]) -> String {
    let told: Vec<String> = turns
        .iter()
        .map(|turn| {
            let asked = match turn.quote.as_deref().map(str::trim) {
                Some(quote) if !quote.is_empty() => {
                    format!("«{quote}»\n\n{}", turn.question.trim())
                }
                _ => turn.question.trim().to_owned(),
            };
            format!("{}\n\n{}", quoted(&asked), turn.answer.trim())
        })
        .collect();
    told.join("\n\n")
}

fn quoted(text: &str) -> String {
    text.lines()
        .map(|line| format!("> {line}").trim_end().to_owned())
        .collect::<Vec<_>>()
        .join("\n")
}
