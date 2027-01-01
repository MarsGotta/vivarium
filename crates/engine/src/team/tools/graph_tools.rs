//! `query_graph`: a way through the roots of a work. It answers with a line for each root and the
//! typed links between them, never with their whole text, so that an answer about a large work still
//! reaches the model.

use std::collections::{BTreeMap, BTreeSet};

use rmcp::model::{CallToolResult, JsonObject, Tool};
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::{Map, Value, json};
use vivarium_core::{markdown_prose, shortest_path, split, within};

use crate::kit;
use crate::kit::payload::RootType;
use crate::roots::{self, RootGraph, TEXT_LINK};
use crate::store::Directory;
use crate::team::tools::calls::{answer, parse, read_tool, refused, schema};
use crate::team::tools::server::Vivarium;
use crate::team::tools::story;
use crate::tree;

pub(crate) const QUERY_GRAPH: &str = "query_graph";
/// The longest answer, well inside what one page carries.
const BUDGET: usize = 18_000;
const ROOTS: usize = 40;
const LINKS: usize = 80;
const PARTS: usize = 60;
const KINDS: usize = 40;
/// The longest line about one root, in an answer that has many.
const SUMMARY: usize = 140;

/// What `query_graph` takes. Every argument is optional; with none it answers about this passage.
#[derive(Debug, Default, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct Query {
    /// A root id, as `list_roots`, `search_work` or an earlier answer gives it: what is around that
    /// root and the parts that name it.
    root: Option<String>,
    /// How many links away from `root` to look: 1 (the default) or 2.
    depth: Option<u8>,
    /// With `to`, a root id: the shortest path of links between the two.
    from: Option<String>,
    /// With `from`, the root id the path ends at.
    to: Option<String>,
    /// Keep only links of this kind, as an answer writes it in `kind`, or by the field's name.
    kind: Option<String>,
}

pub(crate) fn definition() -> Option<Tool> {
    Some(read_tool(
        QUERY_GRAPH,
        "Walks the work's roots and the typed links between them. With no arguments: the roots this passage names and their direct neighbours. With root (and depth 1 or 2): what is around one root and the parts that name it. With from and to: the shortest path between two roots. kind keeps one kind of link. Roots come as one line each, not their text: read_root gives a root whole, and search_work finds words in the work.",
        schema::<Query>()?,
    ))
}

/// What is asked, once the arguments make sense together.
enum Asked {
    Passage,
    Around { root: String, depth: usize },
    Path { from: String, to: String },
}

fn asked(query: &Query) -> Result<Asked, &'static str> {
    match (&query.root, &query.from, &query.to) {
        (None, None, None) if query.depth.is_none() => Ok(Asked::Passage),
        (Some(root), None, None) => match query.depth.unwrap_or(1) {
            depth @ 1..=2 => Ok(Asked::Around {
                root: root.clone(),
                depth: usize::from(depth),
            }),
            _ => Err("depth is 1 or 2"),
        },
        (None, Some(from), Some(to)) if query.depth.is_none() => Ok(Asked::Path {
            from: from.clone(),
            to: to.clone(),
        }),
        _ => Err(
            "query_graph takes nothing, or root (with an optional depth), or from and to together; kind goes with any of them",
        ),
    }
}

pub(crate) fn call(server: &Vivarium, arguments: JsonObject) -> CallToolResult {
    let asked = parse::<Query>(arguments)
        .map_err(|_| "query_graph takes root, depth, from, to and kind, and nothing else")
        .and_then(|query| Ok((asked(&query)?, query.kind)));
    let (asked, kind) = match asked {
        Ok(asked) => asked,
        Err(message) => return refused(message),
    };
    let Some(work) = server.work_dir() else {
        return refused("no work is open");
    };
    let passage = match asked {
        Asked::Passage => passage(server, work),
        _ => Ok(String::new()),
    };
    match passage.and_then(|passage| graph(server, work, &passage)) {
        Ok(graph) => answered(server, graph, asked, kind.as_deref()),
        Err(message) => refused(message),
    }
}

/// The words the run is about: her quote or the branch in a chat, the passage under review, the part
/// being closed.
fn passage(server: &Vivarium, work: &Directory) -> Result<String, String> {
    let chat = server.chat();
    if let Some(quote) = chat.as_ref().and_then(|chat| chat.quote.clone()) {
        return Ok(quote);
    }
    if chat.as_ref().is_some_and(|chat| chat.part().is_none()) {
        return Err(
            "this question is about the whole work, with no passage: give root, or from and to"
                .to_owned(),
        );
    }
    let branch = chat
        .and_then(|chat| chat.part_now(work))
        .or_else(|| server.scope.as_ref().map(|scope| scope.branch.clone()))
        .or_else(|| server.closing().map(|scope| scope.branch.clone()))
        .ok_or("that tool needs an active editorial run")?;
    let source = work
        .read(std::path::Path::new(&branch))
        .ok()
        .and_then(|bytes| String::from_utf8(bytes).ok())
        .ok_or("the branch cannot be read")?;
    let Some(scope) = &server.scope else {
        return Ok(markdown_prose(split(&source).body));
    };
    let verse = tree::is_verse(work.path(), &branch);
    let passage = scope
        .passage(source, verse)
        .map_err(|error| error.to_string())?;
    Ok(match scope.selection() {
        Some(_) => passage,
        None => markdown_prose(&passage),
    })
}

fn graph(server: &Vivarium, work: &Directory, passage: &str) -> Result<RootGraph, String> {
    let chat = server.chat();
    let types: &[RootType] = match (&server.story, &chat) {
        (Some(host), _) => &host.root_types,
        (None, Some(chat)) => &chat.root_types,
        (None, None) => &[],
    };
    let label = kit::preparation(&server.kit).map(|config| config.relationship_label);
    let at = story::run_branch(server);
    story::read_graph(work, &server.kit, (types, label.as_deref()), passage, at)
        .ok_or_else(|| "the open work has moved".to_owned())
}

/// The links of the kind asked for, or all of them.
struct View<'a> {
    graph: &'a RootGraph,
    links: Vec<(&'a str, &'a str)>,
    kinds: Vec<&'a str>,
}

impl<'a> View<'a> {
    fn new(graph: &'a RootGraph, kind: Option<&str>) -> Self {
        let kept = graph
            .links
            .iter()
            .filter(|link| kind.is_none_or(|kind| link.is(kind)));
        let (links, kinds) = kept
            .map(|link| ((link.from.as_str(), link.to.as_str()), link.kind.as_str()))
            .unzip();
        Self {
            graph,
            links,
            kinds,
        }
    }

    fn link(&self, at: usize) -> Value {
        let (from, to) = self.links[at];
        json!({ "from": from, "to": to, "kind": self.kinds[at] })
    }

    /// The links with an end in `core`, those with both first.
    fn touching(&self, core: &BTreeSet<&str>) -> Vec<usize> {
        let ends = |at: &usize| {
            let (from, to) = self.links[*at];
            usize::from(core.contains(from)) + usize::from(core.contains(to))
        };
        let mut found: Vec<usize> = (0..self.links.len()).filter(|at| ends(at) > 0).collect();
        // What the author said of two roots, before a mere link in a text.
        found.sort_by_key(|at| (std::cmp::Reverse(ends(at)), self.kinds[*at] == TEXT_LINK));
        found
    }

    /// One line for each root, in the order given.
    fn roots(&self, ids: &[&str]) -> Vec<Value> {
        ids.iter()
            .filter_map(|id| self.graph.root(id))
            .map(|root| {
                let mut line = json!({
                    "id": root.id, "name": root.name, "type": root.type_id,
                    "summary": story::shortened(&root.summary, SUMMARY),
                });
                if let Some(says) = &root.says {
                    line["says"] = json!(says);
                }
                if root.deprecated {
                    line["status"] = json!("deprecated");
                }
                if self.graph.mentioned().contains(&root.id) {
                    line["namedInPassage"] = json!(true);
                }
                line
            })
            .collect()
    }

    /// The live id of a root the model asked for, or what to tell it.
    fn known(&self, work: &Directory, id: &str) -> Result<&'a str, String> {
        let live = roots::live_id(work, id);
        let live = live.as_deref().unwrap_or(id);
        if self.graph.withholds(live) {
            return Err(format!(
                "the author set {live} to never go to the team, so the graph leaves it out"
            ));
        }
        self.graph.root(live).map(|root| root.id.as_str()).ok_or_else(|| {
            format!(
                "there is no root with the id {id} in this work: list_roots gives the ids, and search_work with in \"roots\" finds one by its words"
            )
        })
    }
}

/// The named roots and their neighbours.
fn of_passage(view: &View<'_>) -> Map<String, Value> {
    let named: BTreeSet<&str> = view.graph.mentioned().iter().map(String::as_str).collect();
    let links = view.touching(&named);
    let mut ids: Vec<&str> = named.iter().copied().collect();
    let mut seen = named.clone();
    for (from, to) in links.iter().map(|at| view.links[*at]) {
        ids.extend([from, to].into_iter().filter(|id| seen.insert(id)));
    }
    object(view.roots(&ids), links.iter().map(|at| view.link(*at)))
}

fn around(view: &View<'_>, root: &str, depth: usize) -> Map<String, Value> {
    let reached = within(&view.links, root, depth);
    let inner: BTreeSet<&str> = reached
        .iter()
        .filter(|(_, far)| *far < depth)
        .map(|(id, _)| *id)
        .collect();
    let distance: BTreeMap<&str, usize> = reached.iter().copied().collect();
    let mut links = view.touching(&inner);
    // The links of the root itself first.
    links.sort_by_key(|at| {
        let (from, to) = view.links[*at];
        distance.get(from).min(distance.get(to)).copied()
    });
    let near: BTreeSet<&str> = links
        .iter()
        .filter(|at| view.kinds[**at] != TEXT_LINK)
        .flat_map(|at| [view.links[*at].0, view.links[*at].1])
        .collect();
    let mut ids: Vec<&str> = reached.iter().map(|(id, _)| *id).collect();
    ids.sort_by_key(|id| (distance.get(id).copied(), !near.contains(id)));
    object(view.roots(&ids), links.iter().map(|at| view.link(*at)))
}

fn path(view: &View<'_>, from: &str, to: &str) -> Map<String, Value> {
    let Some(steps) = shortest_path(&view.links, from, to) else {
        let mut found = object(view.roots(&[from, to]), std::iter::empty());
        found.insert("path".to_owned(), json!([]));
        found.insert(
            "noPath".to_owned(),
            json!("no links join these two roots, in either direction"),
        );
        return found;
    };
    let mut ids = vec![from];
    let walked = steps.iter().map(|step| {
        let (start, end) = view.links[step.link];
        ids.push(if step.forward { end } else { start });
        let mut link = view.link(step.link);
        link["walked"] = json!(if step.forward { "forward" } else { "backward" });
        link
    });
    let walked: Vec<Value> = walked.collect();
    let mut found = Map::new();
    found.insert("path".to_owned(), Value::Array(walked));
    found.insert("roots".to_owned(), Value::Array(view.roots(&ids)));
    found
}

fn object(roots: Vec<Value>, links: impl Iterator<Item = Value>) -> Map<String, Value> {
    let mut found = Map::new();
    found.insert("roots".to_owned(), Value::Array(roots));
    found.insert("links".to_owned(), links.collect());
    found
}

fn answered(
    server: &Vivarium,
    graph: RootGraph,
    asked: Asked,
    kind: Option<&str>,
) -> CallToolResult {
    let view = View::new(&graph, kind);
    let Some(work) = server.work_dir() else {
        return refused("the open work has moved");
    };
    let mut labelled = "Relaciones".to_owned();
    let found = match asked {
        Asked::Passage => Ok(of_passage(&view)),
        Asked::Around { root, depth } => view.known(work, &root).map(|id| {
            if let Some(root) = view.graph.root(id) {
                labelled = format!("Relaciones: {}", root.name);
            }
            let mut found = around(&view, id, depth);
            found.insert("parts".to_owned(), Value::Array(parts(server, id)));
            found
        }),
        Asked::Path { from, to } => view
            .known(work, &from)
            .and_then(|from| Ok((from, view.known(work, &to)?)))
            .map(|(from, to)| path(&view, from, to)),
    };
    let mut found = match found {
        Ok(found) => found,
        Err(message) => return refused(message),
    };
    if kind.is_some() && view.links.is_empty() {
        found.insert("kinds".to_owned(), json!(kinds(&graph)));
    }
    server.note([labelled]);
    answer(fitted(found).to_string())
}

fn parts(server: &Vivarium, id: &str) -> Vec<Value> {
    story::Ctx::new(server).map_or_else(|_| Vec::new(), |ctx| story::parts_naming(&ctx, id))
}

fn kinds(graph: &RootGraph) -> Vec<&str> {
    let kinds: BTreeSet<&str> = graph.links.iter().map(|link| link.kind.as_str()).collect();
    kinds.into_iter().take(KINDS).collect()
}

/// Keeps each list within its cap, and the whole answer within the budget by shortening the longest
/// list from its end, and says how many of each were left out.
fn fitted(mut found: Map<String, Value>) -> Value {
    let mut left = BTreeMap::<&str, usize>::new();
    for (name, cap) in [("roots", ROOTS), ("links", LINKS), ("parts", PARTS)] {
        if let Some(list) = found.get_mut(name).and_then(Value::as_array_mut)
            && list.len() > cap
        {
            left.insert(name, list.len() - cap);
            list.truncate(cap);
        }
    }
    found.insert(
        "note".to_owned(),
        json!("One line for each root: read_root gives a root whole."),
    );
    let mut size = Value::Object(found.clone()).to_string().chars().count();
    while size > BUDGET {
        let longest = ["roots", "links", "parts"]
            .into_iter()
            .max_by_key(|name| found.get(*name).map_or(0, |list| list.to_string().len()));
        let Some((name, item)) =
            longest.and_then(|name| Some((name, found.get_mut(name)?.as_array_mut()?.pop()?)))
        else {
            break;
        };
        *left.entry(name).or_default() += 1;
        size = size.saturating_sub(item.to_string().chars().count() + 1);
    }
    if !left.is_empty() {
        found.insert("leftOut".to_owned(), json!(left));
    }
    Value::Object(found)
}
