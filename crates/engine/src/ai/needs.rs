//! The steps a proposal cannot skip. What a run must have read before it proposes is asked for here, by
//! code, and a proposal made without it is refused with the call that is missing: a step that lives only
//! in a prompt is a step a model can forget.

use std::path::Path;

use rmcp::model::JsonObject;
use serde_json::Value;

use super::context;
use super::server::Vivarium;

const OUTLINE: &str = "outline.md";
const WHERE_WE_ARE: &str = "where-we-are.md";

/// What `name` asked with `arguments` still needs, said to the model, or nothing when it may go on.
pub(super) fn missing(server: &Vivarium, name: &str, arguments: &JsonObject) -> Option<String> {
    let needs = if server.chat().is_some() {
        of_a_chat(server, name, arguments)
    } else if server.scope.is_some() {
        of_a_review(server, name, arguments)
    } else {
        of_a_close(server, name, arguments)
    };
    let needs: Vec<String> = needs.into_iter().flatten().collect();
    (!needs.is_empty()).then(|| {
        format!(
            "{name} was not taken yet. First {}. Then propose it again, with what you read in mind.",
            needs.join(", and ")
        )
    })
}

type Needs = Vec<Option<String>>;

/// The part the reply is about, when it is about one.
fn open_part(server: &Vivarium) -> Option<String> {
    server.chat()?.part().map(str::to_owned)
}

fn of_a_chat(server: &Vivarium, name: &str, arguments: &JsonObject) -> Needs {
    match name {
        "propose_prose" => {
            let branch = open_part(server);
            vec![
                branch.and_then(|branch| the_quoted(server, &branch, arguments)),
                the_decisions(server),
            ]
        }
        // A draft quotes nothing: the author may go on writing while it is made.
        "propose_draft" => {
            let branch = open_part(server);
            vec![
                branch
                    .filter(|branch| !server.had(branch))
                    .and_then(|branch| the_file(server, &branch)),
                the_decisions(server),
            ]
        }
        "propose_document" => {
            vec![said(arguments, "target").and_then(|id| the_quoted(server, id, arguments))]
        }
        "propose_decision" => vec![the_read(server, "read_decisions")],
        _ => Vec::new(),
    }
}

fn of_a_review(server: &Vivarium, name: &str, arguments: &JsonObject) -> Needs {
    if name != "propose_comment" {
        return Vec::new();
    }
    let root = said(arguments, "root")
        .filter(|_| said(arguments, "label") == Some("continuidad"))
        .and_then(|root| the_file(server, root));
    let decisions = said(arguments, "proposal").and_then(|_| the_decisions(server));
    vec![root, decisions]
}

/// A close has the whole work to read before it proposes. A propagation, which proposes from the
/// sentences it is given, does not offer these tools or needs none.
fn of_a_close(server: &Vivarium, name: &str, arguments: &JsonObject) -> Needs {
    let Some(close) = server
        .close
        .as_ref()
        .filter(|_| server.offers("propose_voice"))
    else {
        return Vec::new();
    };
    match name {
        "propose_change" => vec![said(arguments, "path").and_then(|path| {
            if path == WHERE_WE_ARE {
                the_read(server, "read_where_we_are")
            } else {
                the_quoted(server, path, arguments)
            }
        })],
        "propose_plan" => vec![
            close
                .plan
                .as_ref()
                .and_then(|(path, _)| the_file(server, path)),
        ],
        "propose_decision" => vec![the_read(server, "read_decisions")],
        "propose_voice" => vec![the_read(server, "read_voice")],
        "propose_function" => vec![the_read(server, "read_character_functions")],
        "propose_discovery" => vec![the_read(server, "read_knowledge")],
        "propose_practice_entry" => vec![the_read(server, "read_practice_guide")],
        _ => Vec::new(),
    }
}

fn said<'a>(arguments: &'a JsonObject, field: &str) -> Option<&'a str> {
    arguments
        .get(field)
        .and_then(Value::as_str)
        .filter(|text| !text.is_empty())
}

/// The whole answer of the read called `tool`.
pub(in crate::ai) fn the_read(server: &Vivarium, tool: &str) -> Option<String> {
    (!server.has_read(tool)).then(|| format!("call {tool} and read its answer to the end"))
}

/// The plot decisions, with the phrases of the versions they replaced: from the message or from a read.
fn the_decisions(server: &Vivarium) -> Option<String> {
    let known = server.had(&context::piece("decisions"))
        || server.has_read("read_task_context")
        || server.has_read("read_decisions");
    (!known).then(|| {
        "call read_decisions, which has the phrases that must not be told any more".to_owned()
    })
}

/// The file `id`, for a proposal that quotes the words it changes. The author may be writing while the
/// model thinks: when the file was read and those words are still there, what she added elsewhere does
/// not send the model back to the start.
fn the_quoted(server: &Vivarium, id: &str, arguments: &JsonObject) -> Option<String> {
    let still_there = said(arguments, "quote").is_some_and(|quote| {
        let source = server
            .work_dir()
            .and_then(|work| work.read(Path::new(id)).ok());
        source
            .and_then(|bytes| String::from_utf8(bytes).ok())
            .is_some_and(|source| source.contains(quote))
    });
    if still_there && server.had(id) {
        return None;
    }
    the_file(server, id)
}

/// The file `id` of the work as it is saved now. An id that names no file of the work needs nothing
/// here: the tool itself says what is wrong with it.
pub(in crate::ai) fn the_file(server: &Vivarium, id: &str) -> Option<String> {
    let work = server.work_dir()?;
    let named = id == OUTLINE || id.starts_with("roots/") || server.branch_file(work, id).is_some();
    let bytes = named.then(|| work.read(Path::new(id)).ok()).flatten()?;
    let source = String::from_utf8(bytes).ok()?;
    if server.has_file(id, &source) {
        return None;
    }
    let call = the_call(id);
    Some(if server.had(id) {
        format!("{call}: its text has changed since you read it")
    } else {
        format!("{call}: you have not read it whole")
    })
}

/// The call that reads the file `id`.
fn the_call(id: &str) -> String {
    if id == OUTLINE {
        "call read_work_document with document \"outline\"".to_owned()
    } else if id.starts_with("roots/") {
        format!("call read_root with root {id:?}")
    } else {
        format!("call read_branch with branch {id:?}")
    }
}
