//! `read_story_state`: one snapshot of where the story stands, from the files and the index.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use serde_json::{Value, json};
use vivarium_core::split;

use crate::kit;
use crate::publishing::publication;
use crate::roots;
use crate::store::branch_records::BranchRecord;
use crate::store::review;
use crate::story::index::{HealthFinding, HealthIndex};
use crate::team::chat::{self, ChatDecision};
use crate::team::tools::story::decisions::{plot_decisions, still_told};
use crate::team::tools::story::facts::{BranchFact, branch_facts, work_metrics};
use crate::team::tools::story::timeline::open_and_waiting;
use crate::team::tools::story::{self, Ctx, clip};
use crate::tree::payload::BranchStatus;
use crate::writing::comments::is_private_note;

/// The most branches the tree names; the rest are counted.
const MAX_BRANCHES: usize = 150;
const MAX_LISTED: usize = 12;
const PLAN_CHARS: usize = 1_200;
const WHERE_CHARS: usize = 1_500;

pub(crate) fn snapshot(ctx: &Ctx<'_>) -> Value {
    let facts = branch_facts(ctx.work, &ctx.server.kit);
    let tree = facts
        .iter()
        .take(MAX_BRANCHES)
        .map(|fact| {
            json!({
                "id": fact.node.id, "label": fact.node.label, "level": fact.node.level.id, "type": fact.node.level.id, "title": fact.node.title, "role": fact.role(),
                "depth": fact.node.depth, "status": fact.status(),
                "plannedFor": fact.node.planned, "publishedOn": fact.node.published_on,
                "locked": fact.node.saved_status.is_some_and(vivarium_core::Status::is_locked),
                "words": fact.words, "savedAt": fact.saved_day(ctx.server),
            })
        })
        .collect::<Vec<_>>();
    json!({
        "work": ctx.server.work,
        "kit": ctx.server.kit.id,
        "tree": tree,
        "treeTruncated": facts.len() > MAX_BRANCHES,
        "calendar": calendar(ctx, &facts),
        "currentPart": current_part(ctx, &facts),
        "whereWeAre": where_we_are(ctx, &facts),
        "openComments": open_comments(ctx, &facts),
        "pendingProposals": pending(ctx, &facts),
        "health": health(ctx),
        "threads": threads(ctx),
        "decisionsNotPropagated": not_propagated(ctx),
    })
}

/// The plot decisions whose replaced version is still told somewhere, with how many places.
fn not_propagated(ctx: &Ctx<'_>) -> Value {
    let Some(config) = kit::decisions(&ctx.server.kit) else {
        return json!([]);
    };
    let decisions = plot_decisions(ctx, &config);
    let told: Vec<Value> = decisions
        .iter()
        .zip(still_told(ctx, &config, &decisions))
        .filter_map(|(decision, places)| {
            (!places.is_empty()).then(
                || json!({ "id": decision.id, "name": decision.name, "places": places.len() }),
            )
        })
        .collect();
    json!(told)
}

/// The approved, scheduled and published parts with their days: the same state the app's calendar
/// shows, read from each part's front matter.
fn calendar(ctx: &Ctx<'_>, facts: &[BranchFact]) -> Value {
    let nodes: Vec<_> = facts.iter().map(|fact| fact.node.clone()).collect();
    let calendar = publication::calendar(&nodes, &ctx.server.kit);
    json!(
        calendar
            .entries
            .iter()
            .map(|entry| json!({
                "branch": entry.branch_id, "label": entry.label, "date": entry.date,
                "status": match entry.status {
                    BranchStatus::Approved => "approved",
                    BranchStatus::Scheduled => "scheduled",
                    _ => "published",
                },
            }))
            .collect::<Vec<_>>()
    )
}

/// The publishable branches: the last one published, the next draft, and the plan around it.
fn current_part(ctx: &Ctx<'_>, facts: &[BranchFact]) -> Value {
    let kit = &ctx.server.kit;
    let parts: Vec<&BranchFact> = facts
        .iter()
        .filter(|fact| kit.is_publishable(&fact.node.level.id))
        .collect();
    let last = parts.iter().rposition(|fact| fact.published());
    let next = parts
        .iter()
        .enumerate()
        .find(|(index, fact)| !fact.published() && last.is_none_or(|last| *index > last))
        .or_else(|| parts.iter().enumerate().find(|(_, fact)| !fact.published()))
        .map(|(_, fact)| *fact);
    let about = |fact: &BranchFact| json!({ "id": fact.node.id, "label": fact.node.label, "words": fact.words });
    let anchor = next.or(last.map(|index| parts[index]));
    json!({
        "lastPublished": last.map(|index| about(parts[index])),
        "nextDraft": next.map(about),
        "plan": anchor.and_then(|fact| plan(ctx, facts, fact)),
    })
}

/// The plan around `fact`, with whether any of its parts is still a draft.
fn plan(ctx: &Ctx<'_>, facts: &[BranchFact], fact: &BranchFact) -> Option<Value> {
    let path = fact.plan.as_deref()?;
    let node = facts.iter().find(|other| other.node.id == path)?;
    let body = read_body(ctx, path)?;
    let (text, truncated) = clip(body.trim(), PLAN_CHARS);
    let open = facts
        .iter()
        .any(|other| other.plan.as_deref() == Some(path) && !other.published());
    Some(json!({
        "branch": path, "label": node.node.label, "open": open,
        "text": text, "truncated": truncated,
    }))
}

fn read_body(ctx: &Ctx<'_>, path: &str) -> Option<String> {
    let bytes = ctx.work.read(Path::new(path)).ok()?;
    Some(split(&String::from_utf8(bytes).ok()?).body.to_owned())
}

/// «Dónde estamos», who wrote it, and whether a branch was published after it.
fn where_we_are(ctx: &Ctx<'_>, facts: &[BranchFact]) -> Value {
    let Some(found) = roots::where_we_are(&ctx.space, ctx.work.path()) else {
        return json!({ "exists": false });
    };
    let latest = facts
        .iter()
        .filter(|fact| fact.published())
        .filter_map(|fact| fact.saved)
        .max();
    let (text, truncated) = clip(&found.text, WHERE_CHARS);
    json!({
        "exists": true, "text": text, "truncated": truncated,
        "writtenBy": if found.closed { "a cycle close" } else { "the author" },
        "at": ctx.server.day_of(u64::from(found.at)),
        "olderThanLatestPublished": latest.is_some_and(|saved| saved > u64::from(found.at)),
    })
}

/// Open comments, counted by label and by branch.
pub(crate) fn open_comments(ctx: &Ctx<'_>, facts: &[BranchFact]) -> Value {
    let mut by_label = BTreeMap::<String, u32>::new();
    let mut by_branch = Vec::new();
    for fact in facts {
        let leaves = sidecar(ctx, &fact.node.id, BranchRecord::Comments);
        let open = leaves["comments"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|comment| comment["status"] == "open" && !is_private_note(comment))
            .inspect(|comment| {
                let label = comment["label"].as_str().unwrap_or("sin etiqueta");
                *by_label.entry(label.to_owned()).or_default() += 1;
            })
            .count();
        if open > 0 {
            by_branch.push(json!({ "branch": fact.node.id, "open": open }));
        }
    }
    by_branch.truncate(MAX_LISTED);
    json!({ "byLabel": by_label, "byBranch": by_branch })
}

/// What a branch's sidecar of this kind holds, or nothing.
pub(crate) fn sidecar(ctx: &Ctx<'_>, branch: &str, record: BranchRecord) -> Value {
    review::sidecar(ctx.work, &ctx.work.path().join(branch), record)
        .ok()
        .and_then(|file| file.decode::<Value>().ok().flatten())
        .unwrap_or_default()
}

/// The proposals waiting for the author: those of cycle closes and those of conversations.
fn pending(ctx: &Ctx<'_>, facts: &[BranchFact]) -> Value {
    let close: usize = facts
        .iter()
        .map(|fact| {
            sidecar(ctx, &fact.node.id, BranchRecord::Close)["proposals"]
                .as_array()
                .into_iter()
                .flatten()
                .filter(|proposal| proposal["status"] == "pending")
                .count()
        })
        .sum();
    let chat: usize = chat::list(ctx.work, None)
        .unwrap_or_default()
        .iter()
        .flat_map(|conversation| &conversation.turns)
        .flat_map(|turn| &turn.proposals)
        .filter(|proposal| proposal.status == ChatDecision::Open)
        .count();
    json!({ "close": close, "chat": chat })
}

/// The findings that change what the story says: a missing document, a root that cannot be read, a
/// broken link, the same alias for two roots.
/// Whether a finding names no root the author keeps from the team, in what it says of several at once.
/// A root whose header cannot be read cannot say that it may go, so its finding is only for her.
fn goes(finding: &HealthFinding, never: &BTreeSet<String>, names: &BTreeSet<String>) -> bool {
    match finding {
        // What waits in the archive comes with its headers, and only she can bring it back.
        HealthFinding::MalformedRoot { .. }
        | HealthFinding::ArchivedRoots { .. }
        | HealthFinding::MissingCover { .. }
        | HealthFinding::Unreadable { .. } => false,
        HealthFinding::RepeatedAlias { root_ids, .. } => {
            !root_ids.iter().any(|id| never.contains(id))
        }
        HealthFinding::AliasInName { names: others, .. } => {
            !others.iter().any(|name| names.contains(name))
        }
        // These name at most one root, by its id, which is looked at apart.
        HealthFinding::MissingFile { .. }
        | HealthFinding::BrokenLink { .. }
        | HealthFinding::ConnectionDown { .. }
        | HealthFinding::DictationModelPartial { .. }
        | HealthFinding::IgnoredType { .. }
        | HealthFinding::IndexStale { .. }
        | HealthFinding::LinksNowhere { .. }
        | HealthFinding::OldKeys { .. }
        | HealthFinding::VersionsRefused => true,
    }
}

pub(crate) fn health(ctx: &Ctx<'_>) -> Value {
    let found = HealthIndex::default()
        .query(ctx.work, &ctx.host.root_types)
        .unwrap_or_default();
    let names = story::withheld::names(ctx.work);
    // Notes that wait in the archive are hers to see, but a tree with them is not one with nothing
    // marked.
    let waiting = found
        .iter()
        .any(|finding| matches!(finding, HealthFinding::ArchivedRoots { .. }));
    let mut found: Vec<Value> = found
        .iter()
        .filter(|finding| goes(finding, &ctx.never, &names))
        .filter_map(|finding| serde_json::to_value(finding).ok())
        .filter(|finding| !story::withheld::is_about(finding, &ctx.never))
        .collect();
    let count = found.len();
    found.truncate(MAX_LISTED);
    let mut told = json!({ "count": count, "findings": found });
    if waiting {
        told["onlyHers"] = json!(
            "Notes of the archive wait to be brought into Raíces: only she can see and do it, in the health of the tree in the app."
        );
    }
    told
}

/// What the story has left open (its threads), and what was planted in one part and has not come
/// back, as the metrics count it.
pub(crate) fn threads(ctx: &Ctx<'_>) -> Value {
    let (open, waiting) = open_and_waiting(ctx);
    let Some(metrics) = work_metrics(ctx) else {
        return json!({ "plantedNotReturned": [], "open": open });
    };
    let planted = metrics
        .roots
        .iter()
        // The metrics count names; a root whose own text links where it comes back is not lost.
        .filter(|root| waiting.as_ref().is_none_or(|ids| ids.contains(&root.id)))
        .filter_map(|root| {
            root.planted_at.as_ref().map(|at| {
                json!({ "root": root.id, "name": root.name, "type": root.type_id,
                        "plantedIn": at, "lastSeen": root.latest, "mentions": root.count })
            })
        })
        .take(MAX_LISTED)
        .collect::<Vec<_>>();
    json!({ "plantedNotReturned": planted, "open": open })
}
