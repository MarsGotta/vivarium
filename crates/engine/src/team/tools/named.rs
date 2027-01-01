//! A root called by its name, or a part by its number, is found when only one fits. Every tool takes
//! its arguments through here, so that the answer to a wrong one says where the right one is.

use std::path::Path;

use rmcp::model::{CallToolResult, ContentBlock, JsonObject};
use serde_json::Value;
use vivarium_core::{READER, normalize_name};

use crate::roots;
use crate::store::Directory;
use crate::team::chat;
use crate::team::tools::server::Vivarium;
use crate::tree;

/// What an argument of a tool names.
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Kind {
    Root,
    Part,
    /// A root or a part, as the target of a card or a place to open.
    Either,
}

/// The arguments that name a root or a part, by tool; an empty tool stands for any.
const ARGUMENTS: [(&str, &str, Kind); 12] = [
    ("", "root", Kind::Root),
    ("", "branch", Kind::Part),
    ("query_graph", "from", Kind::Root),
    ("query_graph", "to", Kind::Root),
    ("read_character_functions", "character", Kind::Root),
    ("propose_document", "target", Kind::Either),
    ("propose_change", "path", Kind::Root),
    ("open_in_app", "place", Kind::Either),
    ("propose_discovery", "root", Kind::Root),
    ("propose_presence", "root", Kind::Root),
    ("propose_memory", "root", Kind::Root),
    ("propose_memory", "valid_from", Kind::Part),
];

/// Turns each name or number the arguments give into the id it stands for, or says which fit.
pub(crate) fn resolve(
    server: &Vivarium,
    tool: &str,
    arguments: &mut JsonObject,
) -> Result<(), String> {
    let Some(work) = server.work_dir() else {
        return Ok(());
    };
    for (of, key, kind) in ARGUMENTS {
        if !of.is_empty() && of != tool {
            continue;
        }
        let Some(given) = arguments.get(key).and_then(Value::as_str) else {
            continue;
        };
        if let Some(id) = only(server, work, given, kind)? {
            arguments.insert(key.to_owned(), Value::String(id));
        }
    }
    Ok(())
}

/// The one id `given` stands for; none when it is an id already, or when nothing fits it, which the
/// tool itself says.
pub(crate) fn only(
    server: &Vivarium,
    work: &Directory,
    given: &str,
    kind: Kind,
) -> Result<Option<String>, String> {
    if let Some(now) = moved_to(server, work, given) {
        return Ok(Some(now));
    }
    let is_file = given.ends_with(".md") || given == READER || given == "outline";
    if is_file || work.read(Path::new(given)).is_ok() {
        return Ok(None);
    }
    let wanted = normalize_name(given.trim());
    let mut found = Vec::new();
    if kind != Kind::Part {
        found.extend(roots_called(work, &wanted));
    }
    if kind != Kind::Root {
        found.extend(parts_called(server, work, &wanted));
    }
    match found.as_slice() {
        [] => Ok(None),
        [one] => Ok(Some(one.clone())),
        several => Err(format!(
            "«{given}» fits more than one: {}. Give one of these ids",
            several.join(", ")
        )),
    }
}

/// Where the part at `given` is now: a reply knows it by the place it was told when it began, and she may have moved
/// it since.
fn moved_to(server: &Vivarium, work: &Directory, given: &str) -> Option<String> {
    server.chat()?;
    let moves = chat::moves(work);
    let now = moves.current(given);
    (now != given).then(|| now.to_owned())
}

/// The roots that go to the team and are called so.
fn roots_called(work: &Directory, wanted: &str) -> Vec<String> {
    roots::root_sources(work)
        .into_iter()
        .filter(|root| !roots::withheld(&root.source) && !roots::kept_from_team(work, &root.id))
        .filter(|root| {
            std::iter::once(root.name.as_str())
                .chain(root.aliases())
                .any(|name| normalize_name(name) == wanted)
        })
        .map(|root| root.id)
        .collect()
}

/// The parts whose label, title or number is that.
fn parts_called(server: &Vivarium, work: &Directory, wanted: &str) -> Vec<String> {
    let nodes = tree::scan_open(work, &server.kit);
    let numbered = format!("{wanted} · ");
    (0..nodes.len())
        .filter(|&at| {
            let node = &nodes[at];
            let labels = [node.label.clone(), tree::short_label(&nodes, at)];
            let fits = |label: &String| {
                let label = normalize_name(label);
                label == wanted || label.starts_with(&numbered)
            };
            labels.iter().any(fits)
                || node
                    .title
                    .as_deref()
                    .is_some_and(|title| normalize_name(title) == wanted)
        })
        .map(|at| nodes[at].id.clone())
        .collect()
}

/// What a refusal about a root or a part that is not there is completed with.
const HINTS: [(&str, &str); 6] = [
    ("there is no branch called", "list_branches gives the ids"),
    ("there is no part called", "list_branches gives the ids"),
    ("the branch cannot be read", "list_branches gives the ids"),
    ("there is no root called", "list_roots gives the ids"),
    ("there is no root with the id", "list_roots gives the ids"),
    (
        "that root cannot be read in this work",
        "give a root's id or its name; list_roots gives them",
    ),
];

pub(crate) fn hinted(result: CallToolResult) -> CallToolResult {
    if result.is_error != Some(true) {
        return result;
    }
    let [ContentBlock::Text(said)] = result.content.as_slice() else {
        return result;
    };
    let hint = HINTS
        .iter()
        .find(|(start, _)| said.text.starts_with(start))
        .map(|(_, hint)| *hint)
        .filter(|hint| !said.text.contains(hint));
    match hint {
        Some(hint) => {
            CallToolResult::error(vec![ContentBlock::text(format!("{}: {hint}", said.text))])
        }
        None => result,
    }
}
