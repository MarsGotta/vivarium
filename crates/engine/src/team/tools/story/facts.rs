//! The facts several story tools share: each branch's words and saved day, and each root's type,
//! aliases and appearances, read from the files and the cache.

use std::collections::BTreeSet;
use std::path::Path;
use std::sync::Arc;

use serde_json::{Value, json};
use vivarium_core::{Kit, Status, split};

use crate::language;
use crate::roots::{self, RootNames};
use crate::store::Directory;
use crate::story::index::{Mentions, Presence, WorkMetrics};
use crate::team::tools::Vivarium;
use crate::team::tools::story::Ctx;
use crate::tree::opened::OpenedWork;
use crate::tree::{self, Node};

/// The most roots a listing names; the rest stay behind `read_root`.
const MAX_ROOTS: usize = 200;

/// One branch as the tools describe it.
pub(crate) struct BranchFact {
    pub(crate) node: Node,
    pub(crate) words: usize,
    /// Seconds since 1970 at which the file was last saved.
    pub(crate) saved: Option<u64>,
    /// The nearest branch around it whose type holds a plan.
    pub(crate) plan: Option<String>,
}

impl BranchFact {
    /// What the tools call `published`: published, or approved where the work comes out together.
    pub(crate) fn published(&self) -> bool {
        self.node.firm
    }

    /// Whether this is the container that only holds a plan: its file is the plan of what is inside, so
    /// it is neither a draft nor a part.
    pub(crate) fn plan_only(&self) -> bool {
        self.node.level.holds_plan && self.node.dir.is_some()
    }

    pub(crate) fn role(&self) -> &'static str {
        if self.plan_only() { "plan" } else { "text" }
    }

    pub(crate) fn status(&self) -> Option<&'static str> {
        if self.plan_only() {
            return None;
        }
        self.node.saved_status.map(|status| match status {
            Status::Draft => "draft",
            Status::Approved => "approved",
            Status::Scheduled => "scheduled",
            Status::Stable => "stable",
        })
    }

    pub(crate) fn saved_day(&self, server: &Vivarium) -> Option<String> {
        self.saved.map(|seconds| server.day_of(seconds))
    }
}

pub(crate) fn branch_facts(work: &Directory, kit: &Kit) -> Vec<BranchFact> {
    let nodes = tree::scan_open(work, kit);
    let plans: Vec<Option<String>> = (0..nodes.len())
        .map(|index| tree::plan_around(&nodes, index).map(|at| nodes[at].id.clone()))
        .collect();
    nodes
        .into_iter()
        .zip(plans)
        .map(|(node, plan)| {
            let (words, saved) = measure(work, &node.id);
            BranchFact {
                node,
                words,
                saved,
                plan,
            }
        })
        .collect()
}

fn measure(work: &Directory, id: &str) -> (usize, Option<u64>) {
    let words = work
        .read(Path::new(id))
        .ok()
        .and_then(|bytes| String::from_utf8(bytes).ok())
        .map_or(0, |source| split(&source).body.split_whitespace().count());
    (words, saved_seconds(work, id))
}

pub(crate) fn saved_seconds(work: &Directory, relative: &str) -> Option<u64> {
    work.open_regular(Path::new(relative))
        .and_then(|file| file.metadata())
        .and_then(|metadata| metadata.modified())
        .ok()?
        .duration_since(std::time::UNIX_EPOCH)
        .ok()
        .map(|elapsed| elapsed.as_secs())
}

/// The work's measurements, read from the cache the engine rebuilds from the files.
pub(crate) fn work_metrics(ctx: &Ctx<'_>) -> Option<WorkMetrics> {
    let catalogue = roots::catalogue(ctx.work.path(), &ctx.host.root_types).ok()?;
    let names = Arc::new(RootNames::new(catalogue.clone()));
    let index = Mentions::read_at(ctx.work.clone(), names).ok()?;
    let tracked = language::crutch_words(&ctx.space).unwrap_or_default();
    Some(index.metrics(&ctx.space, &ctx.server.kit, catalogue, None, &tracked))
}

/// `list_branches`' answer: each branch in tree order, with what it holds.
pub(crate) fn branches_listing(server: &Vivarium, work: &Directory) -> Value {
    let branches = branch_facts(work, &server.kit)
        .iter()
        .map(|fact| {
            json!({
                "id": fact.node.id, "label": fact.node.label, "level": fact.node.level.id, "type": fact.node.level.id, "title": fact.node.title, "role": fact.role(),
                "status": fact.status(), "published": fact.published(),
                "words": fact.words, "savedAt": fact.saved_day(server), "plan": fact.plan,
            })
        })
        .collect::<Vec<_>>();
    json!({ "work": server.work, "branches": branches })
}

/// `list_roots`' answer: each root's type, aliases, status and where it appears, capped.
pub(crate) fn roots_listing(ctx: &Ctx<'_>) -> Value {
    let metrics = work_metrics(ctx);
    let sources = roots::root_sources(ctx.work);
    let catalogue = roots::catalogue(ctx.work.path(), &ctx.host.root_types).ok();
    // The ones she set to never go to the team are not named to it, nor one that cannot be read to know.
    let goes: BTreeSet<&str> = sources
        .iter()
        .filter(|source| !roots::withheld(&source.source))
        .map(|source| source.id.as_str())
        .collect();
    let total = catalogue.as_ref().map_or(0, |found| {
        let named = found.roots.iter();
        let named = named.filter(|root| goes.contains(root.id.as_str()));
        named.count()
    });
    let listed = catalogue
        .iter()
        .flat_map(|found| found.roots.iter())
        .filter(|root| goes.contains(root.id.as_str()))
        .take(MAX_ROOTS)
        .map(|root| {
            let status = sources
                .iter()
                .find(|source| source.id == root.id)
                .and_then(|source| vivarium_core::field(split(&source.source).front, "status"));
            let (count, first, last) = metrics
                .as_ref()
                .and_then(|found| appearances(found, &root.id))
                .unwrap_or((0, None, None));
            json!({
                "id": root.id, "name": root.name, "type": root.type_id,
                "aliases": root.aliases, "status": status,
                "firstAppearance": first, "lastAppearance": last, "appearances": count,
            })
        })
        .collect::<Vec<_>>();
    json!({ "roots": listed, "total": total, "truncated": total > MAX_ROOTS })
}

/// The parts whose text names a root, in the order they are read, from the same mentions the app shows.
pub(crate) fn parts_naming(ctx: &Ctx<'_>, id: &str) -> Vec<Value> {
    let Some(catalogue) = roots::catalogue(ctx.work.path(), &ctx.host.root_types).ok() else {
        return Vec::new();
    };
    let names = Arc::new(RootNames::new(catalogue));
    let Ok(index) = Mentions::read_at(ctx.work.clone(), names) else {
        return Vec::new();
    };
    let named: BTreeSet<String> = index
        .report(
            &ctx.space,
            &OpenedWork::with_kit(ctx.work.clone(), &ctx.server.kit),
            id,
            None,
        )
        .rows
        .into_iter()
        .map(|row| row.branch_id)
        .collect();
    tree::scan_open(ctx.work, &ctx.server.kit)
        .iter()
        .filter(|node| named.contains(&node.id))
        .map(|node| json!({ "id": node.id, "label": node.label, "published": node.firm }))
        .collect()
}

/// How often a root appears and in which grouping branch it first and last does.
fn appearances(metrics: &WorkMetrics, id: &str) -> Option<(usize, Option<String>, Option<String>)> {
    let row = metrics.roots.iter().find(|row| row.id == id)?;
    let present = |item: &Presence| *item != Presence::Absent;
    let label = |index: usize| metrics.groups.get(index).cloned();
    Some((
        row.count,
        row.presence.iter().position(present).and_then(label),
        row.presence.iter().rposition(present).and_then(label),
    ))
}
