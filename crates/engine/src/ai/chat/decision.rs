//! A plot decision the chat proposes: the same file a cycle close would make, shown whole on a card. Nothing
//! is written until the author accepts it, and a decision she already set aside is not proposed again.

use std::path::Path;

use super::{ChatDecision, ChatProposal, ChatProposalKind};
use crate::ai::close::DecisionProposal;
use crate::error::EngineError;
use crate::kit::DecisionsConfig;
use crate::notebook::{DECISION, entry_of};
use crate::payload::RootType;
use crate::store::{Directory, hash};

/// The card of a decision the chat proposes, made in the kit's own words, or why it cannot be made: the
/// kit keeps no decisions, the decision says too little, the work already holds it, or she refused it.
pub(super) fn card(
    work: &Directory,
    (config, types): (Option<&DecisionsConfig>, &[RootType]),
    proposal: &DecisionProposal,
    ((day, by), open): ((&str, &str), &[ChatProposal]),
) -> Result<ChatProposal, EngineError> {
    let config = config.ok_or_else(|| refused("this work keeps no plot decisions"))?;
    let kind = types
        .iter()
        .find(|kind| kind.id == config.decision_type)
        .ok_or_else(|| refused("this work keeps no plot decisions"))?;
    let made = crate::decisions::proposed(work, config, kind, proposal, (day, by))?;
    let phrases = phrases_of(config, &made.path, &made.text);
    if refused_before(work, config, &phrases) {
        return Err(refused(
            "the author already set this decision aside: do not propose it again",
        ));
    }
    if open
        .iter()
        .filter(|card| card.kind == ChatProposalKind::Decision && card.status == ChatDecision::Open)
        .any(|card| {
            same(
                &phrases_of(config, &card.target, &card.replacement),
                &phrases,
            )
        })
    {
        return Err(refused("that decision is already waiting for the author"));
    }
    Ok(ChatProposal {
        id: crate::random::uuid()?,
        target: made.path,
        label: made.title,
        quote: String::new(),
        replacement: made.text,
        rationale: made.summary,
        status: ChatDecision::Open,
        revision: hash(b""),
        field: None,
        pending: None,
        kind: ChatProposalKind::Decision,
    })
}

fn refused(why: &str) -> EngineError {
    EngineError::Invalid(why.to_owned())
}

/// The retired phrases a decision's file names, as the notebook reads them.
fn phrases_of(config: &DecisionsConfig, path: &str, text: &str) -> Vec<String> {
    entry_of(config, DECISION, path, text, false)
        .map(|entry| entry.phrases)
        .unwrap_or_default()
}

/// Whether the work's notebook already holds, in force, a decision that retires the same phrases as the
/// entry `text` would: accepting it would record the decision twice.
pub(super) fn recorded(work: &Directory, kit: &vivarium_core::Kit, path: &str, text: &str) -> bool {
    let Some(config) = crate::kit::decisions(kit) else {
        return false;
    };
    let phrases = phrases_of(&config, path, text);
    crate::decisions::team_plot_decisions(work, &config)
        .iter()
        .filter(|known| !known.retired)
        .any(|known| same(&known.retired_phrases, &phrases))
}

/// The decision cards that wait for the author in every conversation of the work, besides this reply's.
pub(super) fn waiting(work: &Directory, staged: Vec<ChatProposal>) -> Vec<ChatProposal> {
    let mut found = staged;
    found.extend(
        super::list(work, None)
            .unwrap_or_default()
            .into_iter()
            .flat_map(|conversation| conversation.turns)
            .flat_map(|turn| turn.proposals)
            .filter(|card| {
                card.kind == ChatProposalKind::Decision && card.status == ChatDecision::Open
            }),
    );
    found
}

/// Whether two decisions retire the same phrases, whatever their capitals.
fn same(left: &[String], right: &[String]) -> bool {
    !left.is_empty()
        && left.len() == right.len()
        && left
            .iter()
            .all(|phrase| right.iter().any(|other| other.eq_ignore_ascii_case(phrase)))
}

/// Whether the decision journal says she rejected a decision with these phrases, in a chat or at a close.
pub(super) fn refused_before(
    work: &Directory,
    config: &DecisionsConfig,
    phrases: &[String],
) -> bool {
    let journal = work
        .read(Path::new(".vivarium/decisions.jsonl"))
        .ok()
        .map(|bytes| String::from_utf8_lossy(&bytes).into_owned())
        .unwrap_or_default();
    journal
        .lines()
        .filter_map(|line| serde_json::from_str::<serde_json::Value>(line).ok())
        .filter_map(|entry| {
            let text = match entry["kind"].as_str()? {
                "rejectChatProposal" => entry["proposed"].as_str()?,
                "rejectClose" => entry["proposal"].as_str()?,
                _ => return None,
            };
            let target = entry["branch"].as_str().unwrap_or_default();
            Some(phrases_of(config, target, text))
        })
        .any(|told| same(&told, phrases))
}
