//! A conversation of the chat kept as a note of the notebook: what was asked and answered, as Markdown of the author's own.

use std::path::Path;

use vivarium_core::{Outcome, Spoken, proposal_line, write_talk};

use crate::store::Directory;
use crate::team::chat::{ChatDecision, ChatTurn};
use crate::writing::comments::{CommentStatus, Review};

/// What a proposal with no name was for, in a work whose kit has no outline.
pub(crate) const THE_WORK: &str = "la obra";

/// The part every question that names one is about, or none when they name several.
pub(crate) fn only_part<'a>(turns: &[&'a ChatTurn]) -> Option<&'a str> {
    let mut parts = turns
        .iter()
        .filter_map(|turn| turn.branch.as_ref())
        .map(|branch| branch.id.as_str());
    let first = parts.next()?;
    parts.all(|part| part == first).then_some(first)
}

/// The turns as Markdown: each message under the name of who says it, and each proposal after the answer it came with.
/// A proposal that does not say what it is for is for the outline, which `outline` names.
pub(crate) fn told(work: &Directory, outline: &str, turns: &[&ChatTurn]) -> String {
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

pub(crate) fn spoken(speaker: &str, text: String) -> Spoken {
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

pub(crate) fn label_of<'a>(turn: &'a ChatTurn, label: &'a str, outline: &'a str) -> &'a str {
    let part = turn.branch.as_ref().map(|branch| branch.label.as_str());
    [Some(label), part]
        .into_iter()
        .flatten()
        .find(|label| !label.trim().is_empty())
        .unwrap_or(outline)
}

/// The changes the answer proposed for a document of the work, with what she did with each.
pub(crate) fn proposals<'a>(
    turn: &'a ChatTurn,
    outline: &'a str,
) -> impl Iterator<Item = Spoken> + 'a {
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
pub(crate) fn prose_proposals(work: &Directory, turn: &ChatTurn, outline: &str) -> Vec<Spoken> {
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
