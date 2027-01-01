//! A conversation of the chat kept as a note of the notebook: what was asked and answered, as Markdown of the author's own.

use crate::base::error::EngineError;
use crate::base::locks::lock;
use crate::documents::outline_views;
use crate::engine::Engine;
use crate::notebook::api::marks::MarkedEntry;
use crate::notebook::{self, NewEntry};
use crate::store::Directory;
use crate::team::chat::{self, ChatStage, ChatTurn, Conversation, THE_WORK, load, only_part, told};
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
        let answering = lock(&self.server).runs.active_conversation() == Some(conversation_id);
        let talk = {
            let state = self.state();
            let work = Directory::open(&state.work(work_id)?)?;
            load(&chat::file(&work, conversation_id)?, conversation_id)?
        };
        self.keep_talk(work_id, &talk, answering)
    }

    /// The same for a conversation a phone was told by its Mac, which its own files do not hold. A reply still being
    /// written is left out.
    ///
    /// # Errors
    /// As [`Engine::save_conversation_as_note`].
    pub fn save_told_conversation(
        &self,
        work_id: &str,
        talk: &Conversation,
    ) -> Result<MarkedEntry, EngineError> {
        self.keep_talk(work_id, talk, true)
    }

    fn keep_talk(
        &self,
        work_id: &str,
        talk: &Conversation,
        answering: bool,
    ) -> Result<MarkedEntry, EngineError> {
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
        let entry = {
            let mut hold = self.hold(work_id)?;
            let (state, work) = hold.parts();
            let config = self.notebook_config(work.path())?;
            let kit = self.work_kit(work.path());
            let nodes = tree::scan_open(work, &kit);
            let outline = outline_views::naming(work.path(), &kit)
                .map_or_else(|| THE_WORK.to_owned(), |naming| naming.name);
            let about = only_part(&turns).filter(|id| nodes.iter().any(|node| node.id == *id));
            let today = self.today();
            let new = NewEntry {
                kind: notebook::NOTE,
                title: &talk.title,
                date: today.get(..10).unwrap_or(&today),
                about,
                conversation: Some(&talk.id),
                body: &told(work, &outline, &turns),
            };
            notebook::create(&mut state.store, work, &config, &new)?
        };
        self.kept_entry(work_id, entry, None)
    }
}
