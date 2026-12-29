//! `read_decisions`: what the author already accepted or declined, from the decision journal and the
//! comments' sidecars.

use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::{Value, json};

use super::facts::{BranchFact, branch_facts};
use super::naming::Naming;
use super::state::sidecar;
use super::{Ctx, clip, run_branch};
use crate::ai::tools::can_read;
use crate::decisions::{PlotDecision, RetiredPlace};
use crate::kit::DecisionsConfig;
use crate::roots;
use crate::taken_back::{self, Standing};

/// The most accepted and rejected suggestions one call names, newest first.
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

/// What `read_decisions` takes.
#[derive(Debug, Default, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct Older {
    /// Skip this many of the newest answers to suggestions, to read the older ones: the `next` of
    /// an earlier answer. Leave it out to start.
    from: Option<usize>,
}

pub(super) fn read(ctx: &Ctx<'_>, older: &Older) -> Value {
    let from = older.from.unwrap_or(0);
    let mut told = history(ctx, from);
    // The plot decisions come with the first page only.
    if from == 0 {
        add_plot(ctx, &mut told);
    }
    told
}

/// The answers the author gave to suggestions, from the newest but `from`.
fn history(ctx: &Ctx<'_>, from: usize) -> Value {
    let journal = ctx
        .work
        .read(std::path::Path::new(".vivarium/decisions.jsonl"))
        .ok()
        .and_then(|bytes| String::from_utf8(bytes).ok())
        .unwrap_or_default();
    let taken = taken_back::read(ctx.work);
    let decided: Vec<(&str, Value)> = journal
        .lines()
        .rev()
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
        .filter(|entry| !about_one_kept_back(ctx, entry))
        .filter_map(|entry| {
            let (decision, kind) = classify(entry["kind"].as_str()?)?;
            Some((decision, kind, entry))
        })
        .map(|(decision, kind, entry)| {
            let mut told = describe(ctx, decision, kind, &entry);
            if decision == "accepted"
                && let Some(standing) = taken_back::id_of(&entry).and_then(|id| taken.get(id))
            {
                // Today's words are the part's own text: only a run that may read the part gets them.
                let may = entry["branch"]
                    .as_str()
                    .is_some_and(|branch| can_read(ctx.server, ctx.work, branch));
                say_standing(&mut told, standing, may);
            }
            (kind, told)
        })
        .collect();
    let total = decided.len();
    let listed = decided
        .into_iter()
        .skip(from)
        .take(MAX_DECISIONS)
        .map(|(_, value)| value)
        .collect::<Vec<_>>();
    let next = from.saturating_add(listed.len());
    let mut told = json!({ "decisions": listed, "total": total, "truncated": next < total });
    if next < total {
        told["next"] = json!(next);
        told["more"] = json!("call read_decisions with from set to next for the older ones");
    }
    told
}

fn add_plot(ctx: &Ctx<'_>, told: &mut Value) {
    let (plot, more, retired) = plot(ctx);
    told["plotDecisions"] = json!(plot);
    told["olderPlotDecisions"] = json!(more);
    told["plotDecisionsNote"] = json!(
        "The ones that name the part this run is about come first, then the newest. olderPlotDecisions are in force too, one line each: read_notebook with an id gives an entry whole."
    );
    told["retiredPhrases"] = json!(retired);
    told["retiredPhrasesNote"] = json!(
        "Never write, keep or propose a sentence that tells one of these retired phrases: the author replaced that version."
    );
}

/// Whether a decision was about a root the author keeps from the team: its words are that root's.
fn about_one_kept_back(ctx: &Ctx<'_>, entry: &Value) -> bool {
    ["target", "branch"]
        .iter()
        .filter_map(|key| entry[*key].as_str())
        .any(|id| roots::kept_from_team(ctx.work, id))
}

/// Says an acceptance that no longer stands, so the change is not taken to be in the text.
fn say_standing(told: &mut Value, standing: &Standing, may: bool) {
    match standing {
        Standing::Undone(today) => {
            told["decision"] = json!("accepted and then undone by the author");
            told["today"] = json!((may && !today.is_empty()).then_some(today));
        }
        Standing::Changed => {
            told["decision"] = json!("accepted, and the passage has changed since");
        }
    }
}

/// The most plot decisions the tool names, and the places it names for each.
const MAX_PLOT: usize = 20;
const GIST_CHARS: usize = 400;
const SHORT_GIST_CHARS: usize = 120;
const MAX_PLACES: usize = 8;

/// The plot decisions, without the ones the author keeps from the team.
pub(super) fn plot_decisions(ctx: &Ctx<'_>, config: &DecisionsConfig) -> Vec<PlotDecision> {
    let mut found = crate::decisions::plot_decisions(ctx.work, config);
    found.retain(|decision| !ctx.never.contains(&decision.id));
    found
}

/// Puts first the decisions that name the branch at `at` and then the newest: a work gathers more of them
/// than a message carries, and the ones that matter to a part are those.
pub(super) fn nearest_first(found: &mut [PlotDecision], facts: &[BranchFact], at: usize) {
    let naming = Naming::of(facts, at);
    let id = facts[at].node.id.as_str();
    found.sort_by_cached_key(|decision| {
        let near = decision.about.as_deref() == Some(id) || naming.is_in(&decision.name);
        (!near, newest_first(decision))
    });
}

/// The order of the newest first: the ones with no day go last.
fn newest_first(decision: &PlotDecision) -> (std::cmp::Reverse<Option<String>>, String) {
    (
        std::cmp::Reverse(decision.decided_on.clone()),
        decision.name.clone(),
    )
}

/// What a decision says: what holds now, when the author wrote it apart, or else how its text begins.
pub(super) fn gist(decision: &PlotDecision, limit: usize) -> String {
    let said = decision.decision.as_deref().map(str::trim);
    let text = said.filter(|text| !text.is_empty()).map_or_else(
        || vivarium_core::markdown_prose(&decision.text),
        str::to_owned,
    );
    let line = text.split_whitespace().collect::<Vec<_>>().join(" ");
    clip(&line, limit).0
}

/// Where each decision's replaced version is still told, without the roots the author keeps from the team.
pub(super) fn still_told(
    ctx: &Ctx<'_>,
    config: &DecisionsConfig,
    decisions: &[PlotDecision],
) -> Vec<Vec<RetiredPlace>> {
    let mut each = crate::decisions::places_of_each(ctx.work, &ctx.server.kit, config, decisions);
    for places in &mut each {
        places.retain(|place| !ctx.never.contains(&place.id));
    }
    each
}

/// The order a run is told them in: the ones about its part first, and then the newest.
fn order(ctx: &Ctx<'_>, found: &mut [PlotDecision]) {
    let facts = branch_facts(ctx.work, &ctx.server.kit);
    let asked = run_branch(ctx.server);
    let at = facts
        .iter()
        .position(|fact| asked.as_deref() == Some(fact.node.id.as_str()));
    match at {
        Some(at) => nearest_first(found, &facts, at),
        None => found.sort_by_cached_key(newest_first),
    }
}

fn state_of(decision: &PlotDecision) -> &'static str {
    if decision.retired {
        "retired"
    } else {
        "decided"
    }
}

fn in_a_line(decision: &PlotDecision) -> Value {
    json!({
        "id": decision.id, "name": decision.name, "decidedOn": decision.decided_on,
        "decision": gist(decision, SHORT_GIST_CHARS), "state": state_of(decision),
    })
}

/// What the author decided about the plot, with how the replaced version was told and where it is still
/// told, and the phrases of every decision in force.
fn plot(ctx: &Ctx<'_>) -> (Vec<Value>, Vec<Value>, Vec<String>) {
    let Some(config) = crate::kit::decisions(&ctx.server.kit) else {
        return (Vec::new(), Vec::new(), Vec::new());
    };
    let mut found = plot_decisions(ctx, &config);
    order(ctx, &mut found);
    let retired: Vec<String> = found
        .iter()
        .filter(|decision| !decision.retired)
        .flat_map(|decision| decision.retired_phrases.iter().cloned())
        .collect();
    let listed = &found[..found.len().min(MAX_PLOT)];
    let plot = listed
        .iter()
        .zip(still_told(ctx, &config, listed))
        .map(|(decision, places)| {
            json!({
                "id": decision.id, "name": decision.name, "decidedOn": decision.decided_on,
                "decidedBy": decision.decided_by, "decision": gist(decision, GIST_CHARS),
                "replaces": decision.replaces, "retiredPhrases": decision.retired_phrases,
                "state": state_of(decision),
                "stillToldIn": places.len(),
                "places": places.iter().take(MAX_PLACES).map(|place| json!({
                    "id": place.id, "name": place.name, "published": place.published,
                    "sentences": if place.kind == crate::decisions::PlaceKind::Branch && !can_read(ctx.server, ctx.work, &place.id) {
                        Vec::new()
                    } else {
                        place.hits.iter().take(3).map(|hit| clip(&hit.quote, TEXT_CHARS).0).collect::<Vec<_>>()
                    },
                    "sentencesCount": place.hits.len(),
                })).collect::<Vec<_>>(),
            })
        })
        .collect();
    let more = found[listed.len()..].iter().map(in_a_line).collect();
    (plot, more, retired)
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
