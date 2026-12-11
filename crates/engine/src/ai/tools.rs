//! The tools the server offers, and what each one does.
//!
//! The list is an allowlist of work reads, review progress and comment proposals.
//! Nothing here writes prose, a root or any file other than a branch's comments file, and every read
//! answers with what the files hold as they are saved.

use std::sync::Arc;

use rmcp::model::{CallToolResult, ContentBlock, JsonObject, Tool, ToolAnnotations};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use vivarium_core::{markdown_prose, split};

use super::{chat, review::Discussion, server::Vivarium};
use crate::comments::{CommentLabel, Proposal};
use crate::engine::EngineEvent;
use crate::payload::CommentCreated;
use crate::roots;
use crate::tree;

const LIST_BRANCHES: &str = "list_branches";
const READ_BRANCH: &str = "read_branch";
const READ_WHERE_WE_ARE: &str = "read_where_we_are";
const LIST_ROOTS: &str = "list_roots";
const READ_ROOT: &str = "read_root";
const QUERY_GRAPH: &str = "query_graph";
const BEGIN_LENS: &str = "begin_lens";
const PROPOSE_COMMENT: &str = "propose_comment";
const READ_THREAD: &str = "read_thread";
const REPLY: &str = "reply_to_comment";

/// What `read_branch` takes.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct ReadBranch {
    /// The branch's identifier, as `list_branches` gives it.
    branch: String,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct ReadRoot {
    /// The work-relative root id from list_roots.
    root: String,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct BeginLens {
    /// The id of the next lens listed in the review prompt.
    lens: String,
}

/// What `propose_comment` takes.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct ProposeComment {
    /// The branch's identifier, as `list_branches` gives it.
    branch: String,
    /// The exact fragment of the branch's saved prose the comment is anchored to.
    quote: String,
    /// What the comment is about.
    label: CommentLabel,
    /// Required for continuidad: the contradicted root's id from query_graph or list_roots.
    root: Option<String>,
    /// Why it is said.
    rationale: String,
    /// The text that would go where the quote is, when the comment proposes one.
    #[serde(default)]
    proposal: Option<String>,
}

/// One branch, as `list_branches` answers.
#[derive(Serialize)]
struct BranchEntry {
    id: String,
    label: String,
    level: String,
    status: Option<&'static str>,
}

/// Every tool the server offers, in the order an agent sees them; none when a schema cannot be made.
pub(super) fn all(review: bool) -> Option<Vec<Tool>> {
    let mut tools = vec![
        read_tool(
            LIST_BRANCHES,
            "The branches of the open work, in tree order, with the level and the status each one's file records. Takes no arguments.",
            empty_schema(),
        ),
        read_tool(
            READ_BRANCH,
            "The saved prose of one branch or the author's selected passage. Takes the branch identifier from list_branches.",
            schema::<ReadBranch>()?,
        ),
        read_tool(
            READ_WHERE_WE_ARE,
            "What «Dónde estamos» says for the open work, exactly as it is saved on disk. Takes no arguments.",
            empty_schema(),
        ),
    ];
    if review {
        tools.extend(review_tools()?);
    }
    tools.push(Tool::new(
        PROPOSE_COMMENT,
        "Leaves a labelled comment on an exact fragment of the review passage. Quote the saved Markdown or the wording as shown in the editor. A continuidad comment requires the contradicted root's id.",
        schema::<ProposeComment>()?,
    ).with_annotations(ToolAnnotations::new().read_only(false).destructive(false)));
    Some(tools)
}

pub(super) fn discussion_tools() -> Option<Vec<Tool>> {
    Some(vec![
        read_tool(READ_THREAD, "Read the selected comment, its quote, and every message. Takes no arguments.", empty_schema()),
        read_tool(READ_ROOT, "Read a root of the open work by the id given in the thread.", schema::<ReadRoot>()?),
        Tool::new(REPLY, "Answer the selected thread. The optional proposal replaces only its quoted text when the author accepts it.",
            schema::<super::review::Answer>()?)
            .with_annotations(ToolAnnotations::new().read_only(false).destructive(false)),
    ])
}

fn discuss(
    server: &Vivarium,
    thread: &Discussion,
    name: &str,
    arguments: JsonObject,
) -> CallToolResult {
    match name {
        READ_THREAD if arguments.is_empty() => answer(thread.read()),
        READ_ROOT => read_root(server, arguments),
        REPLY => {
            if parse(arguments).is_ok_and(|reply| thread.answer(reply)) {
                answer("reply recorded")
            } else {
                refused("read the thread and send one reply with text and an optional proposal")
            }
        }
        _ => refused("that tool is not available in a discussion"),
    }
}

pub(super) fn for_chat() -> Option<Vec<Tool>> {
    let mut tools = all(false)?;
    tools.pop();
    tools.extend(context_tools()?);
    tools.extend(chat::definitions()?);
    Some(tools)
}

fn review_tools() -> Option<Vec<Tool>> {
    let mut tools = Vec::from(context_tools()?);
    tools.push(
        Tool::new(
            BEGIN_LENS,
            "Records which review lens is starting.",
            schema::<BeginLens>()?,
        )
        .with_annotations(ToolAnnotations::new().read_only(false).destructive(false)),
    );
    Some(tools)
}

fn context_tools() -> Option<[Tool; 3]> {
    Some([
        read_tool(
            LIST_ROOTS,
            "The ids and names of this work's roots. Takes no arguments.",
            empty_schema(),
        ),
        read_tool(
            READ_ROOT,
            "Reads one root as saved Markdown, including its fields. Takes its id from list_roots.",
            schema::<ReadRoot>()?,
        ),
        read_tool(
            QUERY_GRAPH,
            "Returns the review passage's mentioned roots, their directly linked neighbors and the links between them. Includes those roots' saved Markdown. Takes no arguments.",
            empty_schema(),
        ),
    ])
}

pub(super) fn for_close() -> Option<Vec<Tool>> {
    let mut tools = all(true)?;
    tools.retain(|tool| !matches!(tool.name.as_ref(), PROPOSE_COMMENT | BEGIN_LENS));
    tools.push(Tool::new(
        "propose_change",
        "Proposes an exact replacement in the body of a root or where-we-are.md. For an addition, include the original quote in its replacement. An empty quote is allowed only for a missing or empty where-we-are.md.",
        schema::<super::close::Change>()?,
    ).with_annotations(ToolAnnotations::new().read_only(false).destructive(false)));
    Some(tools)
}

/// A tool that only reads, and says so.
pub(super) fn read_tool(
    name: &'static str,
    description: &'static str,
    input_schema: Arc<JsonObject>,
) -> Tool {
    Tool::new(name, description, input_schema)
        .with_annotations(ToolAnnotations::new().read_only(true))
}

pub(super) fn schema<T: JsonSchema + 'static>() -> Option<Arc<JsonObject>> {
    rmcp::handler::server::tool::schema_for_input::<T>().ok()
}

pub(super) fn empty_schema() -> Arc<JsonObject> {
    rmcp::handler::server::common::schema_for_empty_input()
}

/// What the tool called `name` answers with.
pub(super) fn call(server: &Vivarium, name: &str, arguments: JsonObject) -> CallToolResult {
    if let Some(thread) = server
        .scope
        .as_ref()
        .and_then(|scope| scope.discussion.as_ref())
    {
        return discuss(server, thread, name, arguments);
    }
    if server.close.is_some() {
        return call_close(server, name, arguments);
    }
    call_work(server, name, arguments)
}

/// The tools of a review or a chat.
fn call_work(server: &Vivarium, name: &str, arguments: JsonObject) -> CallToolResult {
    match name {
        LIST_BRANCHES => list_branches(server),
        READ_BRANCH => read_branch(server, arguments),
        READ_WHERE_WE_ARE => read_where_we_are(server),
        LIST_ROOTS => list_roots(server),
        READ_ROOT => read_root(server, arguments),
        QUERY_GRAPH => query_graph(server, arguments),
        PROPOSE_COMMENT => propose_comment(server, arguments),
        BEGIN_LENS => begin_lens(server, arguments),
        other => chat::call(server, other, arguments),
    }
}

fn call_close(server: &Vivarium, name: &str, arguments: JsonObject) -> CallToolResult {
    match name {
        LIST_BRANCHES => list_branches(server),
        READ_BRANCH => read_branch(server, arguments),
        READ_WHERE_WE_ARE => read_where_we_are(server),
        LIST_ROOTS => list_roots(server),
        READ_ROOT => read_root(server, arguments),
        QUERY_GRAPH => query_graph(server, arguments),
        "propose_change" => {
            let (Some(scope), Some(work), Ok(change)) = (
                &server.close,
                server.work_dir(),
                parse::<super::close::Change>(arguments),
            ) else {
                return refused(
                    "propose_change needs an active close, a path, an exact quote and a replacement",
                );
            };
            match (scope.write)(work, change) {
                Ok(id) => answer(serde_json::json!({ "id": id, "status": "pending" }).to_string()),
                Err(error) => refused(error.to_string()),
            }
        }
        other => refused(format!("there is no tool called {other}")),
    }
}

fn list_branches(server: &Vivarium) -> CallToolResult {
    let Some(work) = server.work_dir() else {
        return refused("no work is open");
    };
    let branches = tree::scan_open(work, &server.kit)
        .iter()
        .map(|node| BranchEntry {
            id: node.id.clone(),
            label: node.label.clone(),
            level: node.level.id.clone(),
            status: node.saved_status.map(|status| match status {
                vivarium_core::Status::Draft => "draft",
                vivarium_core::Status::Stable => "stable",
            }),
        })
        .collect::<Vec<_>>();
    if !work.is_current() {
        return refused("the open work has moved");
    }
    let listing = serde_json::json!({ "work": server.work, "branches": branches });
    match serde_json::to_string(&listing) {
        Ok(text) => answer(text),
        Err(error) => refused(format!("the branches cannot be shown: {error}")),
    }
}

fn read_branch(server: &Vivarium, arguments: JsonObject) -> CallToolResult {
    let Ok(asked) = parse::<ReadBranch>(arguments) else {
        return refused("read_branch takes the identifier of a branch, and nothing else");
    };
    let Some(work) = server.work_dir() else {
        return refused("no work is open");
    };
    if server
        .scope
        .as_ref()
        .is_some_and(|scope| !scope.permits(&asked.branch))
        || server
            .close
            .as_ref()
            .is_some_and(|scope| scope.branch != asked.branch)
        || server.branch_file(work, &asked.branch).is_none()
    {
        return refused(format!(
            "there is no branch called {} in this work",
            asked.branch
        ));
    }
    match branch_source(work, &asked.branch) {
        Ok(source) => {
            if let Some(chat) = &server.chat {
                let name = tree::scan_open(work, &server.kit)
                    .into_iter()
                    .find(|node| node.id == asked.branch)
                    .map_or_else(|| asked.branch.clone(), |node| node.label);
                chat.reading([name]);
                if chat.branch.id == asked.branch
                    && let Some(quote) = &chat.quote
                {
                    return answer(quote.clone());
                }
            }
            branch_passage(server, source)
        }
        Err(error) => refused(format!("the branch cannot be read: {error}")),
    }
}

fn branch_source(work: &crate::store::Directory, branch: &str) -> std::io::Result<String> {
    let bytes = work.read(std::path::Path::new(branch))?;
    if !work.is_current() {
        return Err(std::io::Error::other("the open work has moved"));
    }
    String::from_utf8(bytes).map_err(std::io::Error::other)
}

fn branch_passage(server: &Vivarium, source: String) -> CallToolResult {
    let Some(scope) = &server.scope else {
        return answer(split(&source).body);
    };
    match scope.passage(source) {
        Ok(passage) => answer(passage),
        Err(error) => refused(error.to_string()),
    }
}

fn list_roots(server: &Vivarium) -> CallToolResult {
    let Some(work) = server.work_dir() else {
        return refused("no work is open");
    };
    let roots = roots::root_sources(work)
        .into_iter()
        .map(|root| serde_json::json!({ "id": root.id, "name": root.name }))
        .collect::<Vec<_>>();
    answer(serde_json::json!({ "roots": roots }).to_string())
}

fn query_graph(server: &Vivarium, arguments: JsonObject) -> CallToolResult {
    if !arguments.is_empty() {
        return refused("query_graph takes no arguments");
    }
    if let Some(chat) = &server.chat {
        return chat::graph(server, chat);
    }
    let Some(work) = server.work_dir() else {
        return refused("no work is open");
    };
    let (passage, selection) = if let Some(scope) = &server.scope {
        (
            branch_source(work, &scope.branch).and_then(|source| scope.passage(source)),
            scope.selection().is_some(),
        )
    } else if let Some(scope) = &server.close {
        (
            branch_source(work, &scope.branch).map(|source| split(&source).body.to_owned()),
            false,
        )
    } else {
        return refused("that tool needs an active editorial run");
    };
    let passage = match passage {
        Ok(passage) => passage,
        Err(error) => return refused(error.to_string()),
    };
    let prose = if selection {
        passage
    } else {
        markdown_prose(&passage)
    };
    match roots::review_graph(work, &prose) {
        Some(context) => answer(context.to_string()),
        None => refused("the open work has moved"),
    }
}

fn read_root(server: &Vivarium, arguments: JsonObject) -> CallToolResult {
    let Ok(asked) = parse::<ReadRoot>(arguments) else {
        return refused("read_root takes a root id");
    };
    if let Some(thread) = server
        .scope
        .as_ref()
        .and_then(|scope| scope.discussion.as_ref())
        && thread.comment.root.as_deref() != Some(asked.root.as_str())
    {
        return refused("that root is not part of this discussion");
    }
    match server
        .work_dir()
        .and_then(|work| roots::agent_root(work, &asked.root))
    {
        Some(source) => {
            if let Some(chat) = &server.chat {
                let name =
                    vivarium_core::field(split(&source).front, "title").unwrap_or(asked.root);
                chat.reading([name]);
            }
            answer(source)
        }
        None => refused("that root cannot be read in this work"),
    }
}

fn begin_lens(server: &Vivarium, arguments: JsonObject) -> CallToolResult {
    let Ok(asked) = parse::<BeginLens>(arguments) else {
        return refused("begin_lens takes a review lens");
    };
    if server
        .scope
        .as_ref()
        .is_some_and(|scope| scope.begin_lens(&asked.lens))
    {
        answer("lens recorded")
    } else {
        refused("that lens is not next in this review")
    }
}

fn read_where_we_are(server: &Vivarium) -> CallToolResult {
    match server.work_dir().and_then(roots::where_we_are_prose) {
        Some(prose) => {
            if let Some(chat) = &server.chat {
                chat.reading(["Dónde estamos".to_owned()]);
            }
            answer(prose)
        }
        None => refused("this work has no «Dónde estamos»"),
    }
}

fn propose_comment(server: &Vivarium, arguments: JsonObject) -> CallToolResult {
    let Ok(asked) = parse::<ProposeComment>(arguments) else {
        return refused(
            "propose_comment takes a branch, the exact quote, a label, a rationale, an optional proposal and a root id required for continuidad",
        );
    };
    if server
        .scope
        .as_ref()
        .is_some_and(|scope| !scope.permits_label(asked.label))
    {
        return refused("that comment label is not allowed by the active lens");
    }
    let Some(work) = server.work_dir() else {
        return refused("no work is open");
    };
    let Some(file) = server.branch_file(work, &asked.branch) else {
        return refused(format!(
            "there is no branch called {} in this work",
            asked.branch
        ));
    };
    if let Err(message) = validate_comment_root(work, &asked) {
        return refused(message);
    }
    let proposal = Proposal {
        quote: &asked.quote,
        label: Some(asked.label),
        root: asked.root.as_deref(),
        selection: server.scope.as_ref().and_then(|scope| scope.selection()),
        rationale: &asked.rationale,
        proposal: asked.proposal.as_deref(),
        at: &(server.now)(),
    };
    match (server.write)(work, &file, &proposal, server.scope.as_deref()) {
        Ok(comment) => {
            let kept = serde_json::json!({ "id": comment.id, "status": comment.status });
            let created = CommentCreated {
                work_id: server.work.clone(),
                branch_id: asked.branch,
                comment,
            };
            let _ = server
                .events
                .send(EngineEvent::CommentCreated(Box::new(created)));
            answer(kept.to_string())
        }
        Err(error) => refused(error.to_string()),
    }
}

fn validate_comment_root(
    work: &crate::store::Directory,
    asked: &ProposeComment,
) -> Result<(), &'static str> {
    match (asked.label, asked.root.as_deref()) {
        (CommentLabel::Continuidad, Some(id))
            if roots::root_sources(work).iter().any(|root| root.id == id) =>
        {
            Ok(())
        }
        (CommentLabel::Continuidad, _) => {
            Err("continuidad requires a contradicted root of this work")
        }
        (_, Some(_)) => Err("only a continuidad comment can name a contradicted root"),
        (_, None) => Ok(()),
    }
}

/// The arguments of a tool call, as the tool's own type; none when they are not what it takes.
pub(super) fn parse<T: for<'de> Deserialize<'de>>(
    arguments: JsonObject,
) -> Result<T, serde_json::Error> {
    serde_json::from_value(serde_json::Value::Object(arguments))
}

/// What a tool answers with when it worked.
pub(super) fn answer(text: impl Into<String>) -> CallToolResult {
    CallToolResult::success(vec![ContentBlock::text(text.into())])
}

/// What a tool answers with when it did not: a message the agent can read, and no error of the
/// protocol, which would hide it.
pub(super) fn refused(why: impl Into<String>) -> CallToolResult {
    CallToolResult::error(vec![ContentBlock::text(why.into())])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_allowlist_is_three_reads_and_one_comment() {
        let tools = all(false).unwrap_or_default();
        let names: Vec<&str> = tools.iter().map(|tool| tool.name.as_ref()).collect();
        assert_eq!(
            names,
            [
                LIST_BRANCHES,
                READ_BRANCH,
                READ_WHERE_WE_ARE,
                PROPOSE_COMMENT
            ]
        );
        for tool in &tools[..3] {
            let read_only = tool
                .annotations
                .as_ref()
                .and_then(|notes| notes.read_only_hint);
            assert_eq!(
                read_only,
                Some(true),
                "{} does not say it only reads",
                tool.name
            );
        }
        let proposal = tools[3]
            .annotations
            .as_ref()
            .and_then(|notes| notes.read_only_hint);
        assert_ne!(proposal, Some(true), "propose_comment is not a read");
    }

    #[test]
    fn review_4_adds_read_only_roots_and_lens_progress() {
        let tools = all(true).unwrap_or_default();
        let names = tools
            .iter()
            .map(|tool| tool.name.as_ref())
            .collect::<Vec<_>>();
        assert_eq!(
            names,
            [
                LIST_BRANCHES,
                READ_BRANCH,
                READ_WHERE_WE_ARE,
                LIST_ROOTS,
                READ_ROOT,
                QUERY_GRAPH,
                BEGIN_LENS,
                PROPOSE_COMMENT
            ]
        );
        for tool in &tools[3..6] {
            assert_eq!(
                tool.annotations
                    .as_ref()
                    .and_then(|notes| notes.read_only_hint),
                Some(true)
            );
        }
    }

    #[test]
    fn the_arguments_of_a_comment_are_the_ones_the_schema_names() {
        let tools = all(false).unwrap_or_default();
        let schema = tools[3].schema_as_json_value();
        assert_eq!(
            schema["required"],
            serde_json::json!(["branch", "quote", "label", "rationale"])
        );
        assert!(schema["properties"]["label"].is_object());
        let mut arguments = serde_json::json!({
            "branch": "branches/part-2.md",
            "quote": "la campana",
            "label": "norma",
            "rationale": "porque sí",
            "proposal": "la campana"
        });
        assert!(
            parse::<ProposeComment>(arguments.as_object().cloned().unwrap_or_default()).is_ok()
        );
        let mut missing = arguments.as_object().cloned().unwrap_or_default();
        missing.remove("label");
        assert!(parse::<ProposeComment>(missing).is_err());
        arguments["label"] = serde_json::json!("another label");
        assert!(
            parse::<ProposeComment>(arguments.as_object().cloned().unwrap_or_default()).is_err()
        );
        let unknown = serde_json::json!({ "branch": "b", "quote": "q", "rationale": "r", "path": "/etc/passwd" });
        assert!(parse::<ProposeComment>(unknown.as_object().cloned().unwrap_or_default()).is_err());
    }
}
