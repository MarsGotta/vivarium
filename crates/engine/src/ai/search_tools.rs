//! `search_work`: finding words in the manuscript and the roots, as the files are saved. What comes
//! back is the author's own words around each hit, so the model can quote or cite them.

use std::collections::BTreeSet;
use std::path::Path;

use rmcp::model::{CallToolResult, JsonObject, Tool};
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::{Value, json};
use vivarium_core::{Document, RootHeader, SearchWords, excerpt, split, with_media_stand_ins};

use super::Vivarium;
use super::tools::{answer, can_read_node, parse, read_tool, refused, schema};
use crate::payload::RootType;
use crate::roots;
use crate::store::Directory;
use crate::tree::{self, Node};

pub(super) const SEARCH_WORK: &str = "search_work";
/// The most hits one search gives.
const HITS: usize = 30;
/// The longest stretch of her words one hit quotes.
const QUOTE: usize = 300;
/// The longest search; a longer one is a passage, not words to look for.
const ASKED: usize = 300;
/// The longest answer, well inside what one page carries.
const BUDGET: usize = 18_000;

#[derive(Clone, Copy, Debug, Default, Deserialize, JsonSchema, PartialEq)]
#[serde(rename_all = "lowercase")]
enum Within {
    Text,
    Roots,
    #[default]
    All,
}

/// What `search_work` takes.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct Search {
    /// The words to find. All of them must be in the same paragraph or field, whatever their accents
    /// and capitals. Put a phrase between «» or "" to find it as written.
    words: String,
    /// Where to look: "text" (the manuscript and its plans), "roots" or "all" (the default).
    #[serde(default, rename = "in")]
    within: Within,
    /// Only this root's fields and text: a root id.
    root: Option<String>,
    /// Only this branch and what is inside it: a branch id from `list_branches`.
    branch: Option<String>,
    /// The most hits to give, up to 30.
    limit: Option<u32>,
}

pub(super) fn definition() -> Option<Tool> {
    Some(read_tool(
        SEARCH_WORK,
        "Finds words in the saved manuscript and roots. Each hit gives where it is (and the paragraph's place in a branch, from 0) and her exact saved words around it, to quote or cite; best hits first. It only looks in the branches this run may read.",
        schema::<Search>()?,
    ))
}

/// One place that holds the words, with how well.
struct Hit {
    score: usize,
    found: Value,
}

/// A search under way: what is looked for and what has been found.
struct Looking {
    words: SearchWords,
    hits: Vec<Hit>,
}

impl Looking {
    /// Adds a hit when `passage` holds the words; `place` says where it is.
    fn look(&mut self, passage: &str, place: impl FnOnce() -> Value) {
        if let Some(hit) = self.words.find(passage) {
            let mut found = place();
            found["text"] = json!(excerpt(passage, &hit.at, QUOTE));
            self.hits.push(Hit {
                score: hit.score,
                found,
            });
        }
    }
}

pub(super) fn call(server: &Vivarium, arguments: JsonObject) -> CallToolResult {
    let Ok(asked) = parse::<Search>(arguments) else {
        return refused("search_work takes words, and optionally in, root, branch and limit");
    };
    let Some(work) = server.work_dir() else {
        return refused("no work is open");
    };
    let words = Some(&asked.words)
        .filter(|words| words.chars().count() <= ASKED)
        .and_then(|words| SearchWords::parse(words));
    let Some(words) = words else {
        return refused("give search_work a few words to find");
    };
    if asked.root.is_some() && asked.branch.is_some() {
        return refused("narrow search_work to a root or to a branch, not both");
    }
    let mut looking = Looking {
        words,
        hits: Vec::new(),
    };
    if let Err(message) = search(server, work, &asked, &mut looking) {
        return refused(message);
    }
    if !work.is_current() {
        return refused("the open work has moved");
    }
    server.note(["Búsqueda en la obra".to_owned()]);
    answer(listed(looking.hits, asked.limit).to_string())
}

fn search(
    server: &Vivarium,
    work: &Directory,
    asked: &Search,
    looking: &mut Looking,
) -> Result<(), String> {
    if asked.root.is_none() && (asked.within != Within::Roots || asked.branch.is_some()) {
        search_text(server, work, asked.branch.as_deref(), looking)?;
    }
    if asked.branch.is_none() && (asked.within != Within::Text || asked.root.is_some()) {
        search_roots(server, work, asked.root.as_deref(), looking)?;
    }
    Ok(())
}

fn search_text(
    server: &Vivarium,
    work: &Directory,
    only: Option<&str>,
    looking: &mut Looking,
) -> Result<(), String> {
    let nodes = tree::scan_open(work, &server.kit);
    let only = only
        .map(|branch| {
            nodes
                .iter()
                .position(|node| node.id == branch)
                .filter(|at| !node_is_closed(server, &nodes, *at))
                .ok_or_else(|| format!("there is no branch called {branch} in this work"))
        })
        .transpose()?;
    for (at, node) in nodes.iter().enumerate() {
        let inside = only.is_none_or(|only| lineage(&nodes, at).any(|above| above == only));
        if inside && can_read_node(server, node) {
            search_branch(work, node, looking);
        }
    }
    Ok(())
}

/// Whether neither the branch at `at` nor anything inside it may be read, so it is not to be named.
fn node_is_closed(server: &Vivarium, nodes: &[Node], at: usize) -> bool {
    !nodes.iter().enumerate().any(|(index, node)| {
        lineage(nodes, index).any(|above| above == at) && can_read_node(server, node)
    })
}

/// The node at `at` and the ones around it.
fn lineage(nodes: &[Node], at: usize) -> impl Iterator<Item = usize> {
    std::iter::successors(Some(at), |at| nodes.get(*at)?.parent)
}

fn search_branch(work: &Directory, node: &Node, looking: &mut Looking) {
    let Some(source) = work
        .read(Path::new(&node.id))
        .ok()
        .and_then(|bytes| String::from_utf8(bytes).ok())
    else {
        return;
    };
    let kind = if node.level.holds_plan && node.dir.is_some() {
        "plan"
    } else {
        "text"
    };
    let document = Document::parse_as(source, node.level.verse);
    for (paragraph, block) in document.blocks().iter().enumerate() {
        let passage = with_media_stand_ins(document.text_of(block));
        looking.look(&passage, || {
            json!({
                "kind": kind, "id": node.id, "label": node.label,
                "published": node.published(), "paragraph": paragraph,
            })
        });
    }
}

fn search_roots(
    server: &Vivarium,
    work: &Directory,
    only: Option<&str>,
    looking: &mut Looking,
) -> Result<(), String> {
    let types: &[RootType] = server.story.as_ref().map_or(&[], |host| &host.root_types);
    let only = only.map(|root| asked_root(work, root)).transpose()?;
    for root in roots::root_sources(work) {
        if only.as_ref().is_some_and(|only| *only != root.id) {
            continue;
        }
        // What she set to never go to the team is not searched either.
        let source = roots::for_the_model(&root.source);
        let parts = split(&source);
        let header = RootHeader::read(parts.front);
        if header
            .as_ref()
            .is_some_and(|header| header.context() == "never")
        {
            continue;
        }
        let place = |field: &str| json!({ "kind": "root", "id": root.id, "label": root.name, "field": field });
        if let Some(header) = &header {
            for (field, text) in fields(header, types) {
                looking.look(&text, || place(&field));
            }
        }
        let body = Document::parse(with_media_stand_ins(parts.body));
        for block in body.blocks() {
            looking.look(body.text_of(block), || place("text"));
        }
    }
    Ok(())
}

/// The live id of the one root to search, when the team may read it.
fn asked_root(work: &Directory, id: &str) -> Result<String, String> {
    let live = roots::live_id(work, id)
        .filter(|live| roots::agent_root(work, live).is_some())
        .ok_or_else(|| {
            format!("there is no root with the id {id} in this work: list_roots gives the ids")
        })?;
    let never = roots::agent_root(work, &live).is_some_and(|source| {
        RootHeader::read(split(&source).front).is_some_and(|header| header.context() == "never")
    });
    if never {
        return Err(format!(
            "the author set {live} to never go to the team, so it is not searched"
        ));
    }
    Ok(live)
}

/// What a root's header says in the author's words: its names, its kit's fields, her own fields and
/// the labels of her links. Paths and the app's own keys are not words to find.
fn fields(header: &RootHeader<'_>, types: &[RootType]) -> Vec<(String, String)> {
    let kind = types
        .iter()
        .find(|kind| header.text("type") == Some(kind.id.as_str()));
    let mut found = Vec::new();
    let mut seen = BTreeSet::new();
    let declared = kind
        .into_iter()
        .flat_map(|kind| kind.fields.iter())
        .map(|field| (field.key.as_str(), field.label.as_str()));
    let named = [("title", "title"), ("x-vivarium-alias", "alias")];
    for (key, label) in named.into_iter().chain(declared) {
        if seen.insert(key) {
            found.extend(
                header
                    .values(key)
                    .into_iter()
                    .filter(|value| !is_path(value))
                    .map(|value| (label.to_owned(), value)),
            );
        }
    }
    found.extend(own_words(header));
    found
}

fn own_words(header: &RootHeader<'_>) -> impl Iterator<Item = (String, String)> {
    let columns = ["label".to_owned(), "value".to_owned()];
    let own = header
        .records(roots::OWN_FIELDS, &columns)
        .into_iter()
        .filter_map(|row| match row.as_slice() {
            [Some(label), Some(value)] => Some(((*label).to_owned(), (*value).to_owned())),
            _ => None,
        });
    let links = header
        .records(roots::LINKS, &["label".to_owned()])
        .into_iter()
        .filter_map(|row| Some(("link".to_owned(), row.first().copied()??.to_owned())));
    own.chain(links)
}

fn is_path(value: &str) -> bool {
    value.ends_with(".md") && value.contains('/')
}

/// The best hits first, those that tie in the order of the tree, capped, and how many there were.
fn listed(mut hits: Vec<Hit>, limit: Option<u32>) -> Value {
    hits.sort_by_key(|hit| std::cmp::Reverse(hit.score));
    let total = hits.len();
    let limit = limit
        .and_then(|limit| usize::try_from(limit).ok())
        .map_or(HITS, |limit| limit.clamp(1, HITS));
    let mut size = 0;
    let shown: Vec<Value> = hits
        .into_iter()
        .take(limit)
        .map(|hit| hit.found)
        .take_while(|found| {
            size += found.to_string().chars().count() + 1;
            size <= BUDGET
        })
        .collect();
    let left = total - shown.len();
    json!({ "hits": shown, "total": total, "leftOut": left })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hits_are_capped_best_first_and_the_rest_are_counted() {
        let hits = (0..40)
            .map(|at| Hit {
                score: usize::from(at == 35) + 1,
                found: json!({ "at": at }),
            })
            .collect();
        let found = listed(hits, None);
        assert_eq!(found["total"], 40);
        assert_eq!(found["leftOut"], 10);
        assert_eq!(found["hits"][0]["at"], 35);
        assert_eq!(found["hits"][1]["at"], 0);
    }
}
