//! Exact replacements in a document body or a kit-defined text field.

use std::io;
use std::path::Path;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use vivarium_core::{Kit, RootHeader, field, replace_body_quote, split};

use crate::base::error::EngineError;
use crate::base::random;
use crate::base::trouble_log::Heeded;
use crate::base::who::CommentAuthor;
use crate::documents::outline_views;
use crate::kit::payload::{RootField, RootType};
use crate::roots::payload::RootFieldEdit;
use crate::roots::{self, undo};
use crate::store::corrections::{self, Correction};
use crate::store::outcomes::{Decided, Verdict, decided};
use crate::store::review::Sidecar;
use crate::store::{Action, Decision, Directory, Store, hash};
use crate::team::chat::{
    ChatAction, ChatDecision, ChatProposal, ChatProposalKind, Conversation, decision,
    named_property,
};
use crate::tree;

pub(crate) const OUTLINE: &str = "outline.md";

pub(crate) fn label(work: &Directory, kit: &Kit, id: &str) -> Option<String> {
    if id == OUTLINE {
        let source = source(work, id).ok()?;
        let front = split(&source).front;
        let title = || field(front, "title").unwrap_or_default();
        // What the screen calls it, which she may have changed; the file keeps the title it was made with.
        let called = outline_views::naming(work.path(), kit).map(|naming| naming.name);
        return (field(front, "type").as_deref() == Some("Outline"))
            .then(|| called.unwrap_or_else(title));
    }
    if let Some(root) = roots::root_sources(work)
        .into_iter()
        .find(|root| root.id == id)
    {
        return Some(root.name);
    }
    tree::scan_open(work, kit)
        .into_iter()
        .find(|node| node.id == id && !kit.is_publishable(&node.level.id))
        .map(|node| node.label)
}

pub(crate) fn source(work: &Directory, id: &str) -> io::Result<String> {
    String::from_utf8(work.read(Path::new(id))?).map_err(io::Error::other)
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct DocumentProposal {
    /// Root id from list_roots, plan id from list_branches, or outline.md.
    target: String,
    /// Exact saved Markdown in the body, once only, or the property's value as read_root shows it.
    quote: String,
    /// Markdown for a body quote, or plain text for a property.
    replacement: String,
    /// A short explanation for the author.
    rationale: String,
    /// The name of a text property of a root, as read_root shows it. Omit for a body change.
    field: Option<String>,
}

pub(crate) fn proposal(
    work: &Directory,
    kit: &Kit,
    types: &[RootType],
    input: DocumentProposal,
) -> Result<ChatProposal, EngineError> {
    let mut label =
        label(work, kit, &input.target).ok_or_else(|| no_target(work, &input.target))?;
    let source = source(work, &input.target)?;
    if let Some(key) = &input.field {
        roots::agent_root(work, &input.target).ok_or_else(bad_quote)?;
        let property = property_shown(types, &source, (key, &input.quote))?;
        label = format!("{label} · {property}");
    }
    let proposal = ChatProposal {
        id: random::uuid()?,
        target: input.target,
        label,
        quote: input.quote,
        replacement: input.replacement,
        rationale: input.rationale,
        revision: hash(source.as_bytes()),
        status: ChatDecision::Open,
        pending: None,
        field: input.field,
        kind: ChatProposalKind::Document,
    };
    if splice(types, &source, &proposal, &proposal.replacement)? == source
        || proposal.rationale.trim().is_empty()
    {
        return Err(bad_quote());
    }
    Ok(proposal)
}

/// The name the page shows for the text property `key`.
fn property_shown(
    types: &[RootType],
    source: &str,
    (key, quote): (&str, &str),
) -> Result<String, EngineError> {
    match root_field(types, source, key) {
        Some((_, field)) => Ok(field.label.clone()),
        None => named_property::name(source, key, quote),
    }
}

fn root_field<'a>(
    types: &'a [RootType],
    source: &str,
    key: &str,
) -> Option<(&'a RootType, &'a RootField)> {
    let header = RootHeader::read(split(source).front)?;
    let kind = types
        .iter()
        .find(|kind| Some(kind.id.as_str()) == header.text("type"))?;
    let field = kind
        .fields
        .iter()
        .find(|field| field.key == key && !field.structured)?;
    Some((kind, field))
}

/// The text of the document after the author accepts the proposal: what it changes, and, for a root,
/// the mark that the author confirmed it that day.
fn accepted(
    types: &[RootType],
    source: &str,
    proposal: &ChatProposal,
    replacement: &str,
    at: &str,
) -> Result<String, EngineError> {
    if proposal.kind == ChatProposalKind::Decision {
        return Ok(roots::stamp_verified(replacement, at));
    }
    let changed = splice(types, source, proposal, replacement)?;
    Ok(if proposal.target.starts_with("roots/") {
        roots::stamp_verified(&changed, at)
    } else {
        changed
    })
}

fn splice(
    types: &[RootType],
    source: &str,
    proposal: &ChatProposal,
    replacement: &str,
) -> Result<String, EngineError> {
    let Some(key) = &proposal.field else {
        return replace_body_quote(source, &proposal.quote, replacement).ok_or_else(bad_quote);
    };
    let Some((kind, _)) = root_field(types, source, key) else {
        return named_property::splice(source, (key, &proposal.quote), replacement);
    };
    // A root in the new format is edited as whoever only knows its fields sees it, so that what
    // changes lands on its property.
    let seen_as_it_reads =
        |seen: &str| splice_field(kind, seen, (key, &proposal.quote), replacement);
    roots::through_old(source, seen_as_it_reads, bad_quote)
}

fn splice_field(
    kind: &RootType,
    source: &str,
    (key, quote): (&str, &str),
    replacement: &str,
) -> Result<String, EngineError> {
    let parts = split(source);
    let header = RootHeader::read(parts.front).ok_or_else(bad_quote)?;
    if header.text(key).unwrap_or_default() != quote || replacement.contains('\0') {
        return Err(bad_quote());
    }
    let edit = RootFieldEdit {
        key: key.to_owned(),
        value: replacement.to_owned(),
    };
    let front = roots::edit_text(parts.front, Some(kind), &edit)?;
    Ok(format!("{}{front}{}", parts.bom, parts.body))
}

/// Whether what a proposal quotes is still in a text that has changed since: a field with the value it had,
/// or words of the body that say which passage they are.
fn stands(source: &str, proposal: &ChatProposal) -> bool {
    match (&proposal.kind, &proposal.field) {
        (ChatProposalKind::Decision, _) => false,
        (_, Some(key)) => {
            named_property::name(source, key, &proposal.quote).is_ok()
                || RootHeader::read(split(&roots::seen_file(source)).front)
                    .is_some_and(|header| header.text(key).unwrap_or_default() == proposal.quote)
        }
        (_, None) => {
            vivarium_core::tells_its_passage(&proposal.quote)
                && replace_body_quote(source, &proposal.quote, "").is_some()
        }
    }
}

fn bad_quote() -> EngineError {
    EngineError::Invalid(
        "the quote must be in the text exactly once, copied from the saved body; a property of a root is changed with field, its name, and its value as quote".to_owned(),
    )
}

/// The documents a card can change.
const TARGETS: &str =
    "propose_document changes a root (its text or a text property), a plan, or outline.md";

/// Why a target takes no card: a document that is there is never said to be missing.
fn no_target(work: &Directory, target: &str) -> EngineError {
    if work.read(Path::new(target)).is_err() {
        return EngineError::NotFound(format!("{target}. {TARGETS}"));
    }
    EngineError::Invalid(format!(
        "{target} is there, but no card changes it from here: {TARGETS}; the open part's prose is changed with propose_prose"
    ))
}

// The intent precedes the write. If the file changed but the log or status could not be saved,
// the same decision can finish on retry without applying the replacement a second time.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
pub struct ChatPending {
    replacement: Option<String>,
    result: Option<String>,
    at: String,
    #[serde(default)]
    applied: bool,
    /// Why she set the card aside, when she said.
    #[serde(default)]
    reason: Option<String>,
}

pub(crate) struct DocumentDecision<'a> {
    pub(crate) work: &'a Directory,
    pub(crate) kit: &'a Kit,
    pub(crate) types: &'a [RootType],
    pub(crate) store: &'a mut Store,
}

fn find<'a>(
    conversation: &'a mut Conversation,
    id: &str,
) -> Result<&'a mut ChatProposal, EngineError> {
    conversation
        .proposal(id)
        .ok_or_else(|| EngineError::NotFound(id.to_owned()))
}

/// What she chose: the words to accept, or none and the reason she gave for setting it aside.
type Choice = (Option<String>, Option<String>);

fn shown_replacement(proposal: &ChatProposal, action: ChatAction) -> Result<Choice, EngineError> {
    match action {
        ChatAction::Accept { shown, replacement } if *shown == *proposal => {
            Ok((Some(replacement), None))
        }
        ChatAction::Accept { .. } | ChatAction::Apply { .. } => {
            Err(EngineError::ExternalEditConflict)
        }
        ChatAction::Reject { reason } => Ok((
            None,
            reason
                .map(|reason| reason.trim().to_owned())
                .filter(|reason| !reason.is_empty()),
        )),
    }
}

fn require_pending_choice(
    proposal: &ChatProposal,
    chosen: Option<&str>,
) -> Result<(), EngineError> {
    if chosen
        == proposal
            .pending
            .as_ref()
            .and_then(|pending| pending.replacement.as_deref())
    {
        Ok(())
    } else {
        Err(EngineError::ExternalEditConflict)
    }
}

impl DocumentDecision<'_> {
    pub(crate) fn decide(
        &mut self,
        conversation: &mut Conversation,
        file: &mut Sidecar,
        id: &str,
        action: ChatAction,
        now: String,
    ) -> Result<(), EngineError> {
        let proposal = find(conversation, id)?;
        if proposal.status != ChatDecision::Open {
            return Ok(());
        }
        let chosen = shown_replacement(proposal, action)?;
        // Its text may have moved since the reply.
        let moves = tree::Locations::read(self.work)?;
        proposal.target = moves.current(&proposal.target).to_owned();
        self.stage(conversation, file, id, chosen, now)?;
        let proposal = find(conversation, id)?;
        if self.record(proposal).is_ok() {
            file.save(self.store, conversation)?;
        }
        Ok(())
    }

    fn stage(
        &mut self,
        conversation: &mut Conversation,
        file: &mut Sidecar,
        id: &str,
        (chosen, reason): Choice,
        now: String,
    ) -> Result<(), EngineError> {
        let proposal = find(conversation, id)?;
        if self.already_applied(proposal) {
            return require_pending_choice(proposal, chosen.as_deref());
        }
        let mut pending = self.prepare(proposal, chosen, now)?;
        pending.reason = reason;
        proposal.pending = Some(pending);
        file.save(self.store, conversation)?;
        self.write_pending(conversation, file, id)
    }

    fn already_applied(&self, proposal: &ChatProposal) -> bool {
        let Some(pending) = &proposal.pending else {
            return false;
        };
        pending.applied
            || pending.replacement.is_none()
            || pending.result.as_ref().is_some_and(|result| {
                source(self.work, &proposal.target)
                    .is_ok_and(|text| hash(text.as_bytes()) == *result)
            })
    }

    fn write_pending(
        &mut self,
        conversation: &mut Conversation,
        file: &mut Sidecar,
        id: &str,
    ) -> Result<(), EngineError> {
        let proposal = find(conversation, id)?;
        let pending = proposal.pending.as_ref().ok_or_else(bad_quote)?;
        if let (Some(replacement), Some(result)) = (&pending.replacement, &pending.result) {
            if let Err(error) = self.write(proposal, replacement, result) {
                proposal.pending = None;
                file.save(self.store, conversation)
                    .noted("chat", "conversation-not-saved");
                return Err(error);
            }
            if let Some(pending) = &mut proposal.pending {
                pending.applied = true;
            }
            file.save(self.store, conversation)?;
        }
        Ok(())
    }

    /// What the decision would write. The text around the quote may have changed since the reply: another card
    /// of the same document was accepted, or the author wrote in it. The change stands while its words are
    /// there once and say which passage they are; it is then made on the text as it is now.
    fn prepare(
        &self,
        proposal: &mut ChatProposal,
        replacement: Option<String>,
        at: String,
    ) -> Result<ChatPending, EngineError> {
        if let Some(text) = replacement
            .as_deref()
            .filter(|_| proposal.kind == ChatProposalKind::Decision)
            && decision::recorded(self.work, self.kit, &proposal.target, text)
        {
            return Err(EngineError::Invalid(
                "the work already records this decision in its notebook".to_owned(),
            ));
        }
        let result = replacement
            .as_deref()
            .map(|text| {
                let source = self.read(proposal)?;
                let now = hash(source.as_bytes());
                let same = now == proposal.revision;
                if !same && !stands(&source, proposal) {
                    return Err(EngineError::ExternalEditConflict);
                }
                let changed = accepted(self.types, &source, proposal, text, &at)?;
                proposal.revision = now;
                Ok(hash(changed.as_bytes()))
            })
            .transpose()?;
        Ok(ChatPending {
            replacement,
            result,
            at,
            applied: false,
            reason: None,
        })
    }

    fn read(&self, proposal: &ChatProposal) -> Result<String, EngineError> {
        if proposal.kind == ChatProposalKind::Decision {
            // A decision makes a file of its own: it is there only once she accepted it.
            return match source(self.work, &proposal.target) {
                Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(String::new()),
                Ok(_) => Err(EngineError::ExternalEditConflict),
                Err(error) => Err(error.into()),
            };
        }
        label(self.work, self.kit, &proposal.target)
            .ok_or_else(|| EngineError::NotFound(proposal.target.clone()))?;
        if proposal.field.is_some() {
            roots::agent_root(self.work, &proposal.target).ok_or_else(bad_quote)?;
        }
        Ok(source(self.work, &proposal.target)?)
    }

    fn write(
        &mut self,
        proposal: &ChatProposal,
        replacement: &str,
        result: &str,
    ) -> Result<(), EngineError> {
        if proposal.kind == ChatProposalKind::Decision {
            return self.create(proposal, replacement, result);
        }
        let source = self.read(proposal)?;
        let current = hash(source.as_bytes());
        if current == result {
            return Ok(());
        }
        if current != proposal.revision {
            return Err(EngineError::ExternalEditConflict);
        }
        let at = proposal
            .pending
            .as_ref()
            .map_or("", |pending| pending.at.as_str());
        let changed = accepted(self.types, &source, proposal, replacement, at)?;
        if hash(changed.as_bytes()) != result {
            return Err(EngineError::ExternalEditConflict);
        }
        self.store.write_in(
            self.work,
            Path::new(&proposal.target),
            changed.as_bytes(),
            &current,
        )?;
        // Without a pre-image the acceptance stands; it just cannot be taken back.
        undo::keep(
            self.store,
            self.work,
            &proposal.id,
            &proposal.target,
            &source,
            result,
        )
        .noted("chat", "undo-not-kept");
        Ok(())
    }

    /// Makes the file of a decision she accepted: never over one that is there, unless it is the same.
    fn create(
        &mut self,
        proposal: &ChatProposal,
        replacement: &str,
        result: &str,
    ) -> Result<(), EngineError> {
        if source(self.work, &proposal.target).is_ok_and(|text| hash(text.as_bytes()) == result) {
            return Ok(());
        }
        if decision::recorded(self.work, self.kit, &proposal.target, replacement) {
            return Err(EngineError::Invalid(
                "the work already records this decision in its notebook".to_owned(),
            ));
        }
        let at = proposal
            .pending
            .as_ref()
            .map_or("", |pending| pending.at.as_str());
        let text = accepted(self.types, "", proposal, replacement, at)?;
        if hash(text.as_bytes()) != result {
            return Err(EngineError::ExternalEditConflict);
        }
        self.store
            .create_inside(
                self.work,
                Path::new(&proposal.target),
                text.as_bytes(),
                true,
            )
            .map_err(|error| {
                if error.kind() == io::ErrorKind::AlreadyExists {
                    EngineError::ExternalEditConflict
                } else {
                    error.into()
                }
            })
    }

    /// Writes down what the author decided about a card (proposal:decided).
    fn remember(&mut self, proposal: &ChatProposal) {
        let Some(pending) = proposal.pending.as_ref() else {
            return;
        };
        let outcome = match &pending.replacement {
            Some(replacement) if *replacement != proposal.replacement => Decided::Edited,
            Some(_) => Decided::Accepted,
            None => Decided::Rejected,
        };
        // Her own hand on the card is a correction a later run may learn a preference from.
        corrections::keep(
            self.store,
            self.work,
            &Correction {
                at: &pending.at,
                id: &proposal.id,
                kind: "chat",
                label: &proposal.label,
                part: Some(&proposal.target),
                quote: &proposal.quote,
                proposed: &proposal.replacement,
                kept: pending.replacement.as_deref(),
                reason: pending.reason.as_deref(),
            },
        );
        decided(
            self.store,
            self.work,
            &pending.at,
            &Verdict {
                kind: "chat",
                label: &proposal.label,
                outcome,
                id: &proposal.id,
                part: None,
                quote: &proposal.quote,
                proposed: &proposal.replacement,
            },
        );
    }

    fn record(&mut self, proposal: &mut ChatProposal) -> Result<(), EngineError> {
        let pending = proposal.pending.as_ref().ok_or_else(bad_quote)?;
        let (action, status) = if let Some(replacement) = &pending.replacement {
            (
                Action::AcceptChatProposal {
                    proposal_id: &proposal.id,
                    quote: &proposal.quote,
                    proposed: &proposal.replacement,
                    accepted: replacement,
                    rewritten: replacement != &proposal.replacement,
                    proposed_by: CommentAuthor::Ai,
                    decided_by: CommentAuthor::Author,
                },
                ChatDecision::Accepted,
            )
        } else {
            (
                Action::RejectChatProposal {
                    proposal_id: &proposal.id,
                    quote: &proposal.quote,
                    proposed: &proposal.replacement,
                    decided_by: CommentAuthor::Author,
                    reason: pending.reason.as_deref(),
                },
                ChatDecision::Rejected,
            )
        };
        let decision = Decision {
            date: &pending.at,
            branch: &proposal.target,
            action,
        };
        self.store
            .append_review_decision(self.work.path(), &decision, &proposal.id)?;
        self.remember(proposal);
        if let Some(replacement) = proposal
            .pending
            .take()
            .and_then(|pending| pending.replacement)
        {
            proposal.replacement = replacement;
        }
        proposal.status = status;
        Ok(())
    }
}

#[cfg(test)]
mod tests;
