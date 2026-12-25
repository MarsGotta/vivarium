//! `read_knowledge`: who knows what, computed by the engine from the roots' declarations and the
//! order of the branches, with what only an unpublished draft makes known marked.

use std::path::Path;

use serde_json::{Value, json};
use vivarium_core::{markdown_prose, split};

use super::Ctx;
use crate::index::{KnowledgeFact, RootKnowledge, read_knowledge};
use crate::roots;
use crate::tree;

/// The most scopes, roots and names one answer lists.
const MAX_SCOPES: usize = 40;
const MAX_ROOTS: usize = 12;
const MAX_FACTS: usize = 20;

pub(super) fn read(
    ctx: &Ctx<'_>,
    branch: Option<String>,
    root: Option<String>,
) -> Result<Value, String> {
    match (branch, root) {
        (Some(branch), None) => at_branch(ctx, &branch),
        (None, Some(root)) => of_root(ctx, &root),
        _ => Err("read_knowledge takes a branch or a root, and not both".to_owned()),
    }
}

fn rows(ctx: &Ctx<'_>, root: &str) -> Result<Vec<RootKnowledge>, String> {
    let mut rows = read_knowledge(&ctx.space, ctx.work.path(), &ctx.server.kit, root)
        .map_err(|error| error.to_string())?;
    for row in &mut rows {
        row.knows.retain(|fact| !ctx.never.contains(&fact.root_id));
        row.unaware
            .retain(|fact| !ctx.never.contains(&fact.root_id));
        row.suspects
            .retain(|fact| !ctx.never.contains(&fact.root_id));
    }
    Ok(rows)
}

fn facts(list: &[KnowledgeFact]) -> Vec<Value> {
    list.iter()
        .take(MAX_FACTS)
        .map(|fact| {
            json!({ "id": fact.root_id, "name": fact.name, "type": fact.type_id,
                    "onlyInDraft": fact.draft })
        })
        .collect()
}

fn scope(row: &RootKnowledge) -> Value {
    json!({
        "scope": row.group_id, "label": row.label, "parentLabel": row.parent_label,
        "declares": row.declares,
        "knows": facts(&row.knows), "unaware": facts(&row.unaware),
        "onlySuspects": facts(&row.suspects),
        "knowsTotal": row.knows.len(), "unawareTotal": row.unaware.len(),
    })
}

fn known_root(ctx: &Ctx<'_>, root: &str) -> Result<String, String> {
    if ctx.never.contains(root) {
        return Err(format!("the author set {root} to never go to the team"));
    }
    roots::root_sources(ctx.work)
        .into_iter()
        .find(|source| source.id == root)
        .map(|source| source.name)
        .ok_or_else(|| format!("there is no root called {root} in this work"))
}

/// What the root knows, or who knows it, at the end of each scope.
fn of_root(ctx: &Ctx<'_>, root: &str) -> Result<Value, String> {
    let name = known_root(ctx, root)?;
    let rows = rows(ctx, root)?;
    let scopes = rows.iter().take(MAX_SCOPES).map(scope).collect::<Vec<_>>();
    Ok(json!({
        "root": root, "name": name, "scopes": scopes, "scopesTotal": rows.len(),
        "note": "Each scope lists what is true at its end; a name marked onlyInDraft is known only through a branch that is not published. onlySuspects is a suspicion, not knowledge: it may not act as knowing it.",
    }))
}

/// The roots the branch names, each with what it knows at the end of the branch's scope and at the end
/// of the scope before it.
fn at_branch(ctx: &Ctx<'_>, branch: &str) -> Result<Value, String> {
    let nodes = tree::scan_open(ctx.work, &ctx.server.kit);
    let at = nodes
        .iter()
        .position(|node| node.id == branch)
        .ok_or_else(|| format!("there is no branch called {branch} in this work"))?;
    let mut inside = vec![nodes[at].id.clone()];
    let mut parent = nodes[at].parent;
    while let Some(index) = parent {
        inside.push(nodes[index].id.clone());
        parent = nodes[index].parent;
    }
    let source = ctx
        .work
        .read(Path::new(branch))
        .ok()
        .and_then(|bytes| String::from_utf8(bytes).ok())
        .ok_or_else(|| "the branch cannot be read".to_owned())?;
    let mentioned =
        roots::mentioned_ids(ctx.work, &markdown_prose(split(&source).body)).unwrap_or_default();
    let ids = mentioned
        .iter()
        .filter(|id| !ctx.never.contains(*id))
        .map(String::as_str)
        .collect::<Vec<_>>();
    let mut found = Vec::new();
    for id in ids.iter().take(MAX_ROOTS) {
        found.push(of_branch_root(ctx, id, &inside)?);
    }
    Ok(json!({
        "branch": branch, "roots": found, "rootsTotal": ids.len(),
        "note": "atEnd is what is true at the end of the branch's scope; before is the scope before it, so a root that acts on what only atEnd tells it has learned it in this scope. onlyInDraft marks what an unpublished branch makes known. onlySuspects is a suspicion, not knowledge: it may not act as knowing it.",
    }))
}

fn of_branch_root(ctx: &Ctx<'_>, id: &str, inside: &[String]) -> Result<Value, String> {
    let name = known_root(ctx, id)?;
    let rows = rows(ctx, id)?;
    let at = rows
        .iter()
        .position(|row| inside.contains(&row.group_id))
        .or_else(|| rows.len().checked_sub(1));
    Ok(json!({
        "root": id, "name": name,
        "atEnd": at.map(|index| scope(&rows[index])),
        "before": at.and_then(|index| index.checked_sub(1)).map(|index| scope(&rows[index])),
    }))
}
