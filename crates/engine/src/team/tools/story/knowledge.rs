//! `read_knowledge`: who knows what, computed by the engine from the roots' declarations and the
//! order of the branches, with what only an unpublished draft makes known marked.

use std::collections::BTreeSet;
use std::path::Path;

use serde_json::{Map, Value, json};
use vivarium_core::{Holds, PropertyValue, READER, markdown_prose, read_properties, split};

use crate::roots;
use crate::story::index::{KnowledgeFact, RootKnowledge, read_knowledge_sides};
use crate::team::tools::story::Ctx;
use crate::tree;

/// The most scopes, roots and names one answer lists.
const MAX_SCOPES: usize = 40;
const MAX_ROOTS: usize = 12;
const MAX_FACTS: usize = 60;

pub(crate) fn read(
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

/// A scope's two sides: who knows the root, and what the root knows.
type Sides = (RootKnowledge, RootKnowledge);

fn rows(ctx: &Ctx<'_>, root: &str) -> Result<Vec<Sides>, String> {
    let mut rows = read_knowledge_sides(&ctx.space, ctx.work.path(), &ctx.server.kit, root)
        .map_err(|error| error.to_string())?;
    for (about, of) in &mut rows {
        tidy(ctx, about);
        tidy(ctx, of);
    }
    Ok(rows)
}

/// Drops what is kept from the team, and says once what is only suspected: not also as not known.
fn tidy(ctx: &Ctx<'_>, row: &mut RootKnowledge) {
    row.knows.retain(|fact| !ctx.never.contains(&fact.root_id));
    row.suspects
        .retain(|fact| !ctx.never.contains(&fact.root_id));
    let suspected: BTreeSet<&str> = row
        .suspects
        .iter()
        .map(|one| one.root_id.as_str())
        .collect();
    row.unaware.retain(|fact| {
        !ctx.never.contains(&fact.root_id) && !suspected.contains(fact.root_id.as_str())
    });
}

fn facts(list: &[KnowledgeFact]) -> Vec<Value> {
    list.iter()
        .take(MAX_FACTS)
        .map(|fact| {
            let mut line = json!({ "id": fact.root_id, "name": fact.name,
                                   "onlyInDraft": fact.draft });
            if !fact.type_id.is_empty() {
                line["type"] = json!(fact.type_id);
            }
            line
        })
        .collect()
}

/// The three lists of one side under its own names, each with its total; an empty one is not said.
fn lists(into: &mut Map<String, Value>, row: &RootKnowledge, names: [&str; 3]) {
    for (name, list) in names
        .into_iter()
        .zip([&row.knows, &row.suspects, &row.unaware])
    {
        if !list.is_empty() {
            into.insert(name.to_owned(), json!(facts(list)));
            into.insert(format!("{name}Total"), json!(list.len()));
        }
    }
}

fn scope((about, of): &Sides) -> Value {
    let mut found = Map::new();
    found.insert("scope".to_owned(), json!(about.group_id));
    found.insert("label".to_owned(), json!(about.label));
    found.insert("parentLabel".to_owned(), json!(about.parent_label));
    found.insert("declares".to_owned(), json!(about.declares));
    lists(&mut found, about, ["knownBy", "suspectedBy", "notKnownBy"]);
    lists(&mut found, of, ["knows", "onlySuspects", "doesNotKnow"]);
    Value::Object(found)
}

fn known_root(ctx: &Ctx<'_>, root: &str) -> Result<String, String> {
    if root == READER {
        return Ok(READER.to_owned());
    }
    if ctx.never.contains(root) {
        return Err(format!("the author set {root} to never go to the team"));
    }
    roots::root_sources(ctx.work)
        .into_iter()
        .find(|source| source.id == root)
        .map(|source| source.name)
        .ok_or_else(|| format!("there is no root called {root} in this work"))
}

/// Who knows the root, and what it knows, at the end of each scope.
fn of_root(ctx: &Ctx<'_>, root: &str) -> Result<Value, String> {
    let name = known_root(ctx, root)?;
    let rows = rows(ctx, root)?;
    let scopes = rows.iter().take(MAX_SCOPES).map(scope).collect::<Vec<_>>();
    Ok(json!({
        "root": root, "name": name, "scopes": scopes, "scopesTotal": rows.len(),
        "note": NOTE_OF_ROOT,
    }))
}

const NOTE_OF_ROOT: &str = "Each scope lists what is true at its end. knownBy, suspectedBy and notKnownBy say who knows this, who only suspects it and who does not know it yet; reader is whoever reads. knows, onlySuspects and doesNotKnow say what this one knows, only suspects and does not know. A suspicion is not knowledge. onlyInDraft marks what is known only through a part not published yet (or approved, where the work comes out together).";

const NOTE_AT_BRANCH: &str = "atEnd is what is true at the end of the branch's scope; before is the scope before it, so who only atEnd says knows has learned it in this scope. knownBy, suspectedBy and notKnownBy say who knows the root, only suspects it or does not know it yet; knows, onlySuspects and doesNotKnow say what the root itself knows, only suspects or does not know. reader is whoever reads. A suspicion is not knowledge. onlyInDraft marks what a part not published yet (or approved, where the work comes out together) makes known.";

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
    found.extend(of_reader(ctx, &inside)?);
    Ok(json!({
        "branch": branch, "roots": found, "rootsTotal": ids.len(),
        "discoveries": scene(ctx, branch, &ids),
        "note": NOTE_AT_BRANCH,
    }))
}

/// The part being asked about, as the assistants see the work.
struct Scene<'a> {
    ctx: &'a Ctx<'a>,
    branch: &'a str,
    present: &'a [&'a str],
    locations: Option<tree::Locations>,
    sources: Vec<roots::RootSource>,
}

impl Scene<'_> {
    fn here(&self, root: &str, written: Option<&str>) -> bool {
        let path = written.and_then(|written| roots::reference_path(root, written));
        path.as_deref().and_then(Path::to_str).is_some_and(|id| {
            let locations = self.locations.as_ref();
            locations.map_or(id, |moved| moved.current(id)) == self.branch
        })
    }

    /// The root the header's `written` names, unless it is kept from the team.
    fn named(&self, root: &str, written: &str) -> Option<&roots::RootSource> {
        let path = roots::reference_path(root, written)?;
        let id = path.to_str().filter(|id| !self.ctx.never.contains(*id))?;
        self.sources.iter().find(|one| one.id == id)
    }

    /// One value of a root, when the part has something to do with it.
    fn line(&self, source: &roots::RootSource, value: &PropertyValue) -> Option<Value> {
        let written = value.who.as_deref()?;
        let person = if written == READER {
            None
        } else {
            Some(self.named(&source.id, written)?)
        };
        let planned = value.planned.as_ref();
        let due = planned.filter(|one| self.here(&source.id, one.within.as_deref()));
        let happened = self.here(&source.id, value.since.as_deref());
        let present = person.is_some_and(|one| self.present.contains(&one.id.as_str()));
        let believes = value.believes.as_deref().filter(|_| present);
        if due.is_none() && !happened && believes.is_none() {
            return None;
        }
        Some(json!({
            "root": source.id, "about": source.name,
            "who": person.map_or(READER, |one| one.name.as_str()),
            "happensHere": happened.then(|| value.words()),
            "plannedHere": due.map(|one| one.value.clone()),
            "believesMeanwhile": believes,
        }))
    }

    /// The values of a root that keeps who knows it.
    fn lines(&self, source: &roots::RootSource) -> Vec<Value> {
        let text = roots::turned(&source.source);
        read_properties(split(&text).front)
            .into_iter()
            .filter(|one| one.holds == Holds::WhoKnows)
            .flat_map(|one| one.values)
            .filter_map(|value| self.line(source, &value))
            .collect()
    }
}

/// What «Quién lo sabe» says of this part: who is planned to find something out here or did, and what
/// those of the part believe meanwhile. Nothing about a root kept from the team, nor about a person
/// kept from it.
fn scene(ctx: &Ctx<'_>, branch: &str, present: &[&str]) -> Vec<Value> {
    let found = Scene {
        ctx,
        branch,
        present,
        locations: tree::Locations::read(ctx.work).ok(),
        sources: roots::root_sources(ctx.work),
    };
    let visible = found
        .sources
        .iter()
        .filter(|one| !ctx.never.contains(&one.id));
    let mut lines: Vec<Value> = visible.flat_map(|one| found.lines(one)).collect();
    lines.truncate(MAX_FACTS);
    lines
}

/// The position of the scope the branch sits in: the last one when none holds it.
fn scope_of(rows: &[Sides], inside: &[String]) -> Option<usize> {
    rows.iter()
        .position(|(row, _)| inside.contains(&row.group_id))
        .or_else(|| rows.len().checked_sub(1))
}

fn branch_entry(id: &str, name: &str, rows: &[Sides], inside: &[String]) -> Value {
    let at = scope_of(rows, inside);
    json!({
        "root": id, "name": name,
        "atEnd": at.map(|index| scope(&rows[index])),
        "before": at.and_then(|index| index.checked_sub(1)).map(|index| scope(&rows[index])),
    })
}

fn of_branch_root(ctx: &Ctx<'_>, id: &str, inside: &[String]) -> Result<Value, String> {
    let name = known_root(ctx, id)?;
    Ok(branch_entry(id, &name, &rows(ctx, id)?, inside))
}

/// What whoever reads knows by the branch, when the work says anything of it.
fn of_reader(ctx: &Ctx<'_>, inside: &[String]) -> Result<Option<Value>, String> {
    let rows = rows(ctx, READER)?;
    let says = scope_of(&rows, inside).is_some_and(|at| {
        let of = &rows[at].1;
        !(of.knows.is_empty() && of.suspects.is_empty() && of.unaware.is_empty())
    });
    Ok(says.then(|| branch_entry(READER, READER, &rows, inside)))
}
