//! A conversation of the chat kept as a note of the notebook: what was asked and answered, as Markdown of the author's own.

use std::path::Path;

use vivarium_core::{Outcome, Spoken, proposal_line, write_talk};

use super::chat::load;
use super::notebook_marks::MarkedEntry;
use super::outline_views;
use super::{Engine, lock};
use crate::ai::chat::{self, ChatDecision, ChatStage, ChatTurn, Conversation};
use crate::comments::{CommentStatus, Review};
use crate::error::EngineError;
use crate::notebook::{self, NewEntry};
use crate::store::{self, Directory};
use crate::tree;

/// What a proposal with no name was for, in a work whose kit has no outline.
const THE_WORK: &str = "la obra";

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
        let talk = {
            let state = lock(&self.state);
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
            let mut state = lock(&self.state);
            let path = state.work(work_id)?;
            let config = self.notebook_config(&path)?;
            let work = Directory::open(&path)?;
            let _files = store::review::lock_at(&work)?;
            let kit = self.work_kit(&path);
            let nodes = tree::scan_open(&work, &kit);
            let outline = outline_views::naming(&path, &kit)
                .map_or_else(|| THE_WORK.to_owned(), |naming| naming.name);
            let about = only_part(&turns).filter(|id| nodes.iter().any(|node| node.id == *id));
            let today = self.today();
            let new = NewEntry {
                kind: notebook::NOTE,
                title: &talk.title,
                date: today.get(..10).unwrap_or(&today),
                about,
                conversation: Some(&talk.id),
                body: &told(&work, &outline, &turns),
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

/// The turns as Markdown: each message under the name of who says it, and each proposal after the answer it came with.
/// A proposal that does not say what it is for is for the outline, which `outline` names.
fn told(work: &Directory, outline: &str, turns: &[&ChatTurn]) -> String {
    let mut told = Vec::new();
    for turn in turns {
        let asked = match turn.quote.as_deref().map(str::trim) {
            Some(quote) if !quote.is_empty() => {
                format!("«{quote}»\n\n{}", turn.question.trim())
            }
            _ => turn.question.trim().to_owned(),
        };
        told.push(spoken(vivarium_core::YOU, asked));
        told.push(spoken(ai_name(turn), turn.answer.trim().to_owned()));
        told.extend(proposals(turn, outline));
        told.extend(prose_proposals(work, turn, outline));
    }
    write_talk(&told)
}

fn spoken(speaker: &str, text: String) -> Spoken {
    Spoken {
        speaker: speaker.to_owned(),
        text,
    }
}

/// The name of the AI that answered, or the chat's word for it when the turn does not say which it was.
pub(crate) fn ai_name(turn: &ChatTurn) -> &'static str {
    match turn.model.as_deref() {
        Some(model) if model.starts_with("claude") => vivarium_core::CLAUDE,
        Some(model) if model.starts_with("codex") || model.starts_with("gpt") => {
            vivarium_core::CODEX
        }
        _ => vivarium_core::UNNAMED,
    }
}

fn label_of<'a>(turn: &'a ChatTurn, label: &'a str, outline: &'a str) -> &'a str {
    let part = turn.branch.as_ref().map(|branch| branch.label.as_str());
    [Some(label), part]
        .into_iter()
        .flatten()
        .find(|label| !label.trim().is_empty())
        .unwrap_or(outline)
}

/// The changes the answer proposed for a document of the work, with what she did with each.
fn proposals<'a>(turn: &'a ChatTurn, outline: &'a str) -> impl Iterator<Item = Spoken> + 'a {
    turn.proposals.iter().map(move |proposal| {
        let outcome = match proposal.status {
            ChatDecision::Accepted => Outcome::Accepted,
            ChatDecision::Rejected => Outcome::Rejected,
            ChatDecision::Open => Outcome::Pending,
        };
        let line = proposal_line(label_of(turn, &proposal.label, outline), outcome);
        spoken(&line, proposal.replacement.trim().to_owned())
    })
}

/// The changes the answer proposed for the text of a part, which the part's own review keeps.
fn prose_proposals(work: &Directory, turn: &ChatTurn, outline: &str) -> Vec<Spoken> {
    let review = turn
        .branch
        .as_ref()
        .filter(|_| !turn.branch_proposals.is_empty())
        .and_then(|branch| Review::read_at(work, Path::new(&branch.id), "").ok());
    let Some(review) = review else {
        return Vec::new();
    };
    let comments = turn
        .branch_proposals
        .iter()
        .filter_map(|id| review.comment(id));
    comments
        .filter_map(|comment| {
            let text = comment.proposal.as_deref()?.trim().to_owned();
            let outcome = match comment.status {
                CommentStatus::Accepted => Outcome::Accepted,
                CommentStatus::Rejected => Outcome::Rejected,
                CommentStatus::Open | CommentStatus::Resolved => Outcome::Pending,
            };
            Some(spoken(
                &proposal_line(label_of(turn, "", outline), outcome),
                text,
            ))
        })
        .collect()
}
