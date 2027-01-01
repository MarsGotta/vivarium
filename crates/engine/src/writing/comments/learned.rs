//! What the assistants learn of a decision on a comment (proposal:decided): the verdict in their ledger and, when the
//! author gave a reason or words of her own, the correction. It is written where the decision is completed, so that one
//! finished after a crash, or brought from the phone, reaches them too.

use std::path::Path;

use super::Pending;
use crate::store::corrections::{self, Correction};
use crate::store::decisions::CommentReason;
use crate::store::outcomes::{Decided, Verdict, decided};
use crate::store::{Action, Directory, Store};

/// Writes down that the author accepted, edited or rejected the comment. One she only closed teaches nothing.
pub(super) fn learn(store: &mut Store, work: &Path, branch: &str, pending: &Pending) {
    let outcome = match pending.action() {
        Action::AcceptComment { .. } => Decided::Accepted,
        Action::RejectComment { .. } => Decided::Rejected,
        Action::AcceptChatProposal { rewritten, .. } if rewritten => Decided::Edited,
        Action::AcceptChatProposal { .. } => Decided::Accepted,
        _ => return,
    };
    let comment = &pending.comment;
    let label = comment.label.map_or("", |label| label.word());
    if let Ok(directory) = Directory::open(work) {
        decided(
            store,
            &directory,
            &pending.date,
            &Verdict {
                kind: "comment",
                label,
                outcome,
                id: &comment.id,
                part: Some(branch),
                quote: &comment.quote,
                proposed: comment.proposal.as_deref().unwrap_or_default(),
            },
        );
        keep_correction(store, &directory, pending, (branch, label));
    }
}

/// The words she chose for why a comment's proposal does not fit, as the comment card offers them.
fn reason_words(reason: CommentReason) -> &'static str {
    match reason {
        CommentReason::Error => "Es un error",
        CommentReason::Estilo => "Es mi estilo",
    }
}

/// Writes down her own hand on a comment's proposal: rejected with a reason, or accepted with her words.
fn keep_correction(
    store: &mut Store,
    work: &Directory,
    pending: &Pending,
    (part, label): (&str, &str),
) {
    let comment = &pending.comment;
    let (proposed, kept, reason) = match (pending.action(), &pending.proposed) {
        (
            Action::RejectComment {
                reason: Some(reason),
                ..
            },
            _,
        ) => (
            comment.proposal.as_deref().unwrap_or_default(),
            None,
            Some(reason_words(reason)),
        ),
        (
            Action::AcceptChatProposal {
                rewritten: true, ..
            },
            Some(original),
        ) => (original.as_str(), comment.proposal.as_deref(), None),
        _ => return,
    };
    corrections::keep(
        store,
        work,
        &Correction {
            at: &pending.date,
            id: &comment.id,
            kind: "comment",
            label,
            part: Some(part),
            quote: &comment.quote,
            proposed,
            kept,
            reason,
        },
    );
}
