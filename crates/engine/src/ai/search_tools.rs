//! `search_work`: finding words in the manuscript, the roots, the notebook and the work's documents, as
//! the files are saved. What comes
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
    Notebook,
    Documents,
    Material,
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
    /// Where to look: "text" (the manuscript, its plans and the working notes beside them), "roots",
    /// "notebook" (the decisions, revisions and notes), "documents" (the tone, the seed, the outline and
    /// where the work stands), "material" (interviews, transcripts, documents, web pages) or "all"
    /// (the default).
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
        "Finds words in everything saved of the work: the manuscript, the plans and working notes, the roots, the notebook (decisions, revisions, notes), the documents and the material. Look here before you say that something is not written down. Each hit gives where it is (and the paragraph's place in a branch, from 0) and her exact saved words around it, to quote or cite; best hits first. It only looks in the branches this run may read.",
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

    /// A decision still kept among the roots is an entry of the notebook too: what both give is left once.
    fn once(&mut self) {
        let place = |hit: &Hit| (hit.found["id"].clone(), hit.found["text"].clone());
        let roots: Vec<_> = self
            .hits
            .iter()
            .filter(|hit| hit.found["kind"] == "root")
            .map(place)
            .collect();
        self.hits
            .retain(|hit| hit.found["kind"] != "notebook" || !roots.contains(&place(hit)));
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
    // A root or a branch says by itself where to look.
    match (asked.root.as_deref(), asked.branch.as_deref()) {
        (Some(root), _) => search_roots(server, work, Some(root), looking),
        (None, Some(branch)) => search_text(server, work, Some(branch), looking),
        (None, None) => search_all(server, work, &asked.within, looking),
    }
}

fn search_all(
    server: &Vivarium,
    work: &Directory,
    within: &Within,
    looking: &mut Looking,
) -> Result<(), String> {
    match within {
        Within::Text => search_text(server, work, None, looking)?,
        Within::Roots => search_roots(server, work, None, looking)?,
        Within::Notebook => search_notebook(server, work, looking),
        Within::Documents => search_documents(work, looking),
        Within::Material => search_material(work, looking),
        Within::All => {
            for place in [
                Within::Text,
                Within::Roots,
                Within::Notebook,
                Within::Documents,
                Within::Material,
            ] {
                search_all(server, work, &place, looking)?;
            }
            looking.once();
        }
    }
    Ok(())
}

fn search_documents(work: &Directory, looking: &mut Looking) {
    for document in crate::decisions::DOCUMENTS {
        search_file(
            work,
            document,
            looking,
            |at| json!({ "kind": "document", "id": document, "paragraph": at }),
        );
    }
}

/// The lines of the material and of the other documents it is read with; one kept from the team is
/// not searched.
fn search_material(work: &Directory, looking: &mut Looking) {
    for document in crate::canon::open_documents(work) {
        let Ok(view) = crate::canon::view(work, &document.id) else {
            continue;
        };
        for line in view.lines {
            looking.look(&roots::words_for_a_model(&line.text), || {
                json!({ "kind": "material", "id": document.id, "label": document.title,
                        "line": line.id, "speaker": line.speaker, "time": line.time })
            });
        }
    }
}

/// The entries of the notebook: what each one says apart, and its text. One the author keeps from the
/// team is not searched.
fn search_notebook(server: &Vivarium, work: &Directory, looking: &mut Looking) {
    let Some(config) = crate::kit::decisions(&server.kit) else {
        return;
    };
    for entry in crate::notebook::read_entries(work, &config) {
        if roots::kept_from_team(work, &entry.id) {
            continue;
        }
        let place = |field: &str| json!({ "kind": "notebook", "id": entry.id, "label": entry.title, "field": field });
        let said = [
            ("title", Some(&entry.title)),
            ("decision", entry.decision.as_ref()),
            ("replaces", entry.replaces.as_ref()),
        ];
        for (field, text) in said {
            if let Some(text) = text {
                looking.look(&roots::words_for_a_model(text), || place(field));
            }
        }
        let body = Document::parse(roots::words_for_a_model(&entry.text));
        for block in body.blocks() {
            looking.look(body.text_of(block), || place("text"));
        }
    }
}

/// The paragraphs of a file of the work that is not a branch, without its header.
fn search_file(
    work: &Directory,
    path: &str,
    looking: &mut Looking,
    place: impl Fn(usize) -> Value,
) {
    let Some(source) = work
        .read(Path::new(path))
        .ok()
        .and_then(|bytes| String::from_utf8(bytes).ok())
    else {
        return;
    };
    let body = Document::parse(roots::words_for_a_model(split(&source).body));
    for (at, block) in body.blocks().iter().enumerate() {
        looking.look(body.text_of(block), || place(at));
    }
}

/// The working notes beside a plan.
fn search_notes(work: &Directory, plan: &Node, looking: &mut Looking) {
    let Some((folder, _)) = plan.id.rsplit_once('/') else {
        return;
    };
    let path = format!("{folder}/{}", tree::NOTES);
    search_file(
        work,
        &path,
        looking,
        |at| json!({ "kind": "notes", "id": path, "label": plan.label, "plan": plan.id, "paragraph": at }),
    );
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
            if node.level.holds_plan && node.dir.is_some() {
                search_notes(work, node, looking);
            }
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
                "published": node.firm, "paragraph": paragraph,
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
        // What she set to never go to the team is not searched either. It is asked of the file itself:
        // what the model gets of it may have lost its header.
        if roots::withheld(&root.source) {
            continue;
        }
        let told = roots::for_the_team(work, &root.id, &root.source);
        let told = super::tools::at_run_branch(server, work, &root.id, &told);
        let source = roots::for_the_model(&roots::seen_file(&told));
        let parts = split(&source);
        let header = RootHeader::read(parts.front);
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
    if roots::kept_from_team(work, id) {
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
    let material = shown.iter().any(|found| found["kind"] == "material");
    let mut told = json!({ "hits": shown, "total": total, "leftOut": left });
    if material {
        told["note"] = json!(super::story::AS_DATA);
    }
    told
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
