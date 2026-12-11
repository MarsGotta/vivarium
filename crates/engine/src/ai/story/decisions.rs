//! `read_decisions`: what the author already accepted or declined, from the decision journal and the
//! comments' sidecars.

use serde_json::{Value, json};

use super::state::sidecar;
use super::{Ctx, clip};

/// The most decisions the tool names, newest first.
const MAX_DECISIONS: usize = 40;
const TEXT_CHARS: usize = 240;

/// The journal's kinds that are a decision, with how the tool names the decision and its kind.
fn classify(kind: &str) -> Option<(&'static str, &'static str)> {
    Some(match kind {
        "acceptComment" => ("accepted", "comment"),
        "rejectComment" => ("rejected", "comment"),
        "resolveComment" => ("resolved", "comment"),
        "acceptChatProposal" => ("accepted", "chat proposal"),
        "rejectChatProposal" => ("rejected", "chat proposal"),
        "acceptClose" => ("accepted", "close proposal"),
        "rejectClose" => ("rejected", "close proposal"),
        "acceptDraft" => ("accepted", "draft"),
        "discardDraft" => ("rejected", "draft"),
        _ => return None,
    })
}

pub(super) fn read(ctx: &Ctx<'_>) -> Value {
    let journal = ctx
        .work
        .read(std::path::Path::new(".vivarium/decisions.jsonl"))
        .ok()
        .and_then(|bytes| String::from_utf8(bytes).ok())
        .unwrap_or_default();
    let decided: Vec<(&str, Value)> = journal
        .lines()
        .rev()
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
        .filter_map(|entry| {
            let (decision, kind) = classify(entry["kind"].as_str()?)?;
            Some((decision, kind, entry))
        })
        .map(|(decision, kind, entry)| (kind, describe(ctx, decision, kind, &entry)))
        .collect();
    let total = decided.len();
    let listed = decided
        .into_iter()
        .take(MAX_DECISIONS)
        .map(|(_, value)| value)
        .collect::<Vec<_>>();
    json!({ "decisions": listed, "total": total, "truncated": total > MAX_DECISIONS })
}

fn describe(ctx: &Ctx<'_>, decision: &str, kind: &str, entry: &Value) -> Value {
    let text = |key: &str| entry[key].as_str().map(|text| clip(text, TEXT_CHARS).0);
    let proposal = ["proposal", "accepted", "proposed"]
        .iter()
        .find_map(|key| text(key));
    let (label, rationale) = comment_facts(ctx, entry);
    json!({
        "date": entry["date"], "decision": decision, "kind": kind, "branch": entry["branch"],
        "quote": text("quote"), "proposal": proposal, "label": label,
        "rationale": rationale, "reason": entry["reason"],
    })
}

/// A decided comment's label and the reason it was written, from the branch's leaves.
fn comment_facts(ctx: &Ctx<'_>, entry: &Value) -> (Option<String>, Option<String>) {
    let (Some(branch), Some(id)) = (entry["branch"].as_str(), entry["commentId"].as_str()) else {
        return (None, None);
    };
    let leaves = sidecar(ctx, branch, "leaves");
    let comment = leaves["comments"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|comment| comment["id"] == id);
    (
        comment.and_then(|found| found["label"].as_str().map(str::to_owned)),
        comment.and_then(|found| {
            found["rationale"]
                .as_str()
                .map(|text| clip(text, TEXT_CHARS).0)
        }),
    )
}
