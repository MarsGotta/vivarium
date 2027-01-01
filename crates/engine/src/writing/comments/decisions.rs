//! What the author decides on a comment, journalled before the text changes so that a decision cut short is finished later.

use std::ops::Range;
use std::path::Path;

use serde::{Deserialize, Serialize};
use vivarium_core::{CommentProse, Document};

use crate::base::error::EngineError;
use crate::base::trouble_log::Heeded;
use crate::base::who::CommentAuthor;
use crate::store::decisions::CommentReason;
use crate::store::{Action, Decision, Store};
use crate::writing::comments::{
    Comment, CommentAction, CommentRange, CommentStatus, Review, learned, prose_revision,
};

pub(crate) struct AcceptedSplice {
    pub(crate) document: Document,
    pub(crate) replaced: Range<usize>,
}

#[derive(Serialize, Deserialize)]
pub(crate) struct Pending {
    pub(super) target: String,
    pub(super) date: String,
    pub(super) comment: Comment,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) proposed: Option<String>,
    #[serde(default)]
    pub(super) applied: bool,
}

impl Pending {
    pub(crate) fn new(
        target: String,
        date: &str,
        comment: Comment,
        proposed: Option<String>,
    ) -> Self {
        Self {
            target,
            date: date.to_owned(),
            comment,
            proposed,
            applied: false,
        }
    }

    pub(super) fn action(&self) -> Action<'_> {
        let comment = &self.comment;
        if let Some(proposed) = &self.proposed {
            return Action::AcceptChatProposal {
                proposal_id: &comment.id,
                quote: &comment.quote,
                proposed,
                accepted: comment.proposal.as_deref().unwrap_or_default(),
                rewritten: true,
                proposed_by: comment.author,
                decided_by: CommentAuthor::Author,
            };
        }
        if comment.status == CommentStatus::Accepted {
            Action::AcceptComment {
                comment_id: &comment.id,
                quote: &comment.quote,
                proposal: comment.proposal.as_deref().unwrap_or_default(),
                proposed_by: if comment.proposal_updated.is_some() {
                    CommentAuthor::Ai
                } else {
                    comment.author
                },
                decided_by: CommentAuthor::Author,
            }
        } else if comment.status == CommentStatus::Resolved {
            Action::ResolveComment {
                comment_id: &comment.id,
                quote: &comment.quote,
                decided_by: CommentAuthor::Author,
            }
        } else {
            Action::RejectComment {
                comment_id: &comment.id,
                quote: &comment.quote,
                reason: comment.reason,
                decided_by: CommentAuthor::Author,
            }
        }
    }
}

impl Review {
    pub(crate) fn prepare(
        &mut self,
        store: &mut Store,
        pending: &Pending,
    ) -> Result<(), EngineError> {
        self.pending.save(store, pending)?;
        Ok(())
    }

    pub(crate) fn cancel(&mut self, store: &Store) -> Result<(), EngineError> {
        self.pending.clear(store)?;
        Ok(())
    }

    pub(crate) fn mark_applied(
        &mut self,
        store: &mut Store,
        pending: &mut Pending,
    ) -> Result<(), EngineError> {
        pending.applied = true;
        self.prepare(store, pending)
    }

    pub(crate) fn recover(
        &mut self,
        store: &mut Store,
        work: &Path,
        branch: &str,
        revision: &str,
    ) -> Result<(), EngineError> {
        let Some(mut pending) = self.pending.decode::<Pending>()? else {
            return Ok(());
        };
        if !pending.applied && pending.target == revision {
            // The text holds what the decision wrote: that proof is kept before the text can change
            // again, so a log that cannot be written now does not lose the decision later.
            self.mark_applied(store, &mut pending)
                .noted("comments", "applied-not-marked");
        }
        if pending.applied || pending.target == revision {
            return self.finish(store, work, branch, pending);
        }
        // A different revision supplies no proof that an unconfirmed splice was installed.
        self.cancel(store)
    }

    /// Whether a decision waits whose proof would be lost if the text changed now: one that the
    /// journal does not hold as applied yet.
    pub(crate) fn unsettled(&self) -> bool {
        self.pending.decode::<Pending>().map_or(true, |pending| {
            pending.is_some_and(|pending| !pending.applied)
        })
    }

    pub(crate) fn finish(
        &mut self,
        store: &mut Store,
        work: &Path,
        branch: &str,
        pending: Pending,
    ) -> Result<(), EngineError> {
        store.append_review_decision(
            work,
            &Decision {
                date: &pending.date,
                branch,
                action: pending.action(),
            },
            &pending.comment.id,
        )?;
        learned::learn(store, work, branch, &pending);
        self.record(store, pending.comment, pending.proposed.as_deref())?;
        self.cancel(store)
    }

    pub(crate) fn plan_accept(
        &self,
        document: &Document,
        id: &str,
        ranges: Vec<CommentRange>,
        quote: &str,
        proposal: &str,
        replacement: &str,
    ) -> Result<AcceptedSplice, EngineError> {
        let comment = self.open(id)?;
        if comment.quote != quote || comment.proposal.as_deref() != Some(proposal) {
            return Err(EngineError::StaleComment);
        }
        let prose = CommentProse::new(document);
        let range = self
            .resolve(&prose, comment, &prose_revision(document.body()))
            .ok_or(EngineError::StaleComment)?;
        if !prose
            .spans(range.clone())
            .into_iter()
            .map(CommentRange::from)
            .eq(ranges)
        {
            return Err(EngineError::StaleComment);
        }
        let document = if quote == replacement {
            document.clone()
        } else {
            prose
                .splice(range.clone(), replacement)
                .ok_or(EngineError::StaleComment)?
        };
        Ok(AcceptedSplice {
            document,
            replaced: range,
        })
    }

    /// The comment as it is once the author rejects it, or closes it as resolved.
    pub(crate) fn plan_close(&self, action: &CommentAction) -> Result<Comment, EngineError> {
        match action {
            CommentAction::Reject {
                id,
                proposal,
                reason,
            } => self.plan_reject(id, proposal.as_deref(), *reason),
            CommentAction::Resolve { id } => self.decide(id, CommentStatus::Resolved, None),
            _ => Err(EngineError::StaleComment),
        }
    }

    pub(crate) fn plan_reject(
        &self,
        id: &str,
        proposal: Option<&str>,
        reason: Option<CommentReason>,
    ) -> Result<Comment, EngineError> {
        if self.open(id)?.proposal.as_deref() != proposal {
            return Err(EngineError::StaleComment);
        }
        self.decide(id, CommentStatus::Rejected, reason)
    }

    /// Removes a comment's record, and where it was anchored, and keeps the quote for the decision log.
    pub(crate) fn delete(&mut self, store: &mut Store, id: &str) -> Result<String, EngineError> {
        let at = self
            .comments
            .iter()
            .position(|comment| comment.id == id)
            .ok_or(EngineError::StaleComment)?;
        let removed = self.comments.remove(at);
        self.initial_anchors.remove(id);
        self.save_leaves(store)?;
        Ok(removed.quote)
    }

    pub(crate) fn decide(
        &self,
        id: &str,
        status: CommentStatus,
        reason: Option<CommentReason>,
    ) -> Result<Comment, EngineError> {
        let mut comment = self.open(id)?.clone();
        comment.status = status;
        comment.reason = reason;
        Ok(comment)
    }

    fn record(
        &mut self,
        store: &mut Store,
        updated: Comment,
        proposed: Option<&str>,
    ) -> Result<(), EngineError> {
        let Some(saved) = self
            .comments
            .iter_mut()
            .find(|comment| comment.id == updated.id)
        else {
            return Ok(());
        };
        if saved.status != CommentStatus::Open
            || saved.quote != updated.quote
            || saved.proposal.as_deref() != proposed.or(updated.proposal.as_deref())
        {
            return Ok(());
        }
        saved.status = updated.status;
        saved.reason = updated.reason;
        saved.proposal = updated.proposal;
        self.save_leaves(store)
    }
}
