//! The thread of a comment: what the author sends and what the assistant answers.

use vivarium_core::{CommentProse, Document};

use crate::base::assistants::Model;
use crate::base::error::EngineError;
use crate::base::who::CommentAuthor;
use crate::store::Store;
use crate::writing::comments::{Comment, CommentMessage, Review, prose_revision};

/// What the AI answers in a comment's thread.
pub(crate) struct Reply {
    pub(crate) text: String,
    pub(crate) proposal: Option<String>,
    pub(crate) model: Option<Model>,
}

impl Review {
    pub(crate) fn begin_discussion(
        &mut self,
        store: &mut Store,
        document: &Document,
        id: &str,
        text: Option<String>,
        at: &str,
    ) -> Result<Comment, EngineError> {
        let comment = self.open(id)?;
        self.resolve(
            &CommentProse::new(document),
            comment,
            &prose_revision(document.body()),
        )
        .ok_or(EngineError::StaleComment)?;
        match text {
            None if comment.can_resend() => Ok(comment.clone()),
            Some(text) if comment.pending_reply() == Some(text.as_str()) => Ok(comment.clone()),
            Some(text) if !text.trim().is_empty() && text.len() <= 16_384 => {
                let mut comment = comment.clone();
                comment.thread.push(CommentMessage {
                    author: CommentAuthor::Author,
                    text,
                    at: at.to_owned(),
                    model: None,
                });
                self.save_discussion(store, comment)
            }
            _ => Err(EngineError::Invalid(
                "there is no message to send".to_owned(),
            )),
        }
    }

    pub(crate) fn finish_discussion(
        &mut self,
        store: &mut Store,
        document: &Document,
        sent: &Comment,
        reply: Reply,
        at: &str,
    ) -> Result<Comment, EngineError> {
        let Reply {
            text,
            proposal,
            model,
        } = reply;
        let comment = self.open(&sent.id)?;
        if comment != sent {
            return Err(EngineError::StaleComment);
        }
        let mut comment = comment.clone();
        if let Some(proposal) = proposal.filter(|proposal| {
            let prose = CommentProse::new(document);
            self.resolve(&prose, &comment, &prose_revision(document.body()))
                .and_then(|range| prose.splice(range, proposal))
                .is_some()
        }) && comment.proposal.as_ref() != Some(&proposal)
        {
            comment.proposal_updated = Some(comment.proposal.is_some());
            comment.proposal = Some(proposal);
        }
        comment.thread.push(CommentMessage {
            author: CommentAuthor::Ai,
            text,
            at: at.to_owned(),
            model,
        });
        self.save_discussion(store, comment)
    }

    fn save_discussion(
        &mut self,
        store: &mut Store,
        updated: Comment,
    ) -> Result<Comment, EngineError> {
        let comment = self
            .comments
            .iter_mut()
            .find(|comment| comment.id == updated.id)
            .ok_or(EngineError::StaleComment)?;
        *comment = updated.clone();
        self.save_leaves(store)?;
        Ok(updated)
    }
}
