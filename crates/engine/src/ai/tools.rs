//! The tools the server offers, and what each one does.
//!
//! The list is an allowlist: three reads of the open work and the one comment an agent may leave.
//! Nothing here writes prose, a root or any file other than a branch's comments file, and every read
//! answers with what the files hold as they are saved.

use std::sync::Arc;

use rmcp::model::{CallToolResult, ContentBlock, JsonObject, Tool, ToolAnnotations};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use vivarium_core::split;

use super::server::Vivarium;
use crate::comments::{CommentLabel, Proposal};
use crate::engine::EngineEvent;
use crate::payload::CommentCreated;
use crate::roots;
use crate::tree;

const LIST_BRANCHES: &str = "list_branches";
const READ_BRANCH: &str = "read_branch";
const READ_WHERE_WE_ARE: &str = "read_where_we_are";
const PROPOSE_COMMENT: &str = "propose_comment";

/// What `read_branch` takes.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct ReadBranch {
    /// The branch's identifier, as `list_branches` gives it.
    branch: String,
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
    #[serde(default)]
    label: Option<CommentLabel>,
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
pub(super) fn all() -> Option<Vec<Tool>> {
    Some(vec![
        read_tool(
            LIST_BRANCHES,
            "The branches of the open work, in tree order, with the level and the status each one's file records. Takes no arguments.",
            empty_schema(),
        ),
        read_tool(
            READ_BRANCH,
            "The prose of one branch as Markdown, exactly as it is saved on disk; its front matter is not prose. Takes the branch's identifier, as list_branches gives it.",
            schema::<ReadBranch>()?,
        ),
        read_tool(
            READ_WHERE_WE_ARE,
            "What «Dónde estamos» says for the open work, exactly as it is saved on disk. Takes no arguments.",
            empty_schema(),
        ),
        Tool::new(
            PROPOSE_COMMENT,
            "Leaves a comment on an exact fragment of saved prose. Quote the saved Markdown or the wording as shown in the editor. The comment is stored beside the branch for the author to review.",
            schema::<ProposeComment>()?,
        )
        .with_annotations(ToolAnnotations::new().read_only(false).destructive(false)),
    ])
}

/// A tool that only reads, and says so.
fn read_tool(name: &'static str, description: &'static str, input_schema: Arc<JsonObject>) -> Tool {
    Tool::new(name, description, input_schema)
        .with_annotations(ToolAnnotations::new().read_only(true))
}

fn schema<T: JsonSchema + 'static>() -> Option<Arc<JsonObject>> {
    rmcp::handler::server::tool::schema_for_input::<T>().ok()
}

fn empty_schema() -> Arc<JsonObject> {
    rmcp::handler::server::common::schema_for_empty_input()
}

/// What the tool called `name` answers with.
pub(super) fn call(server: &Vivarium, name: &str, arguments: JsonObject) -> CallToolResult {
    match name {
        LIST_BRANCHES => list_branches(server),
        READ_BRANCH => read_branch(server, arguments),
        READ_WHERE_WE_ARE => read_where_we_are(server),
        PROPOSE_COMMENT => propose_comment(server, arguments),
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
    if server.branch_file(work, &asked.branch).is_none() {
        return refused(format!(
            "there is no branch called {} in this work",
            asked.branch
        ));
    }
    let source = work
        .read(std::path::Path::new(&asked.branch))
        .and_then(|bytes| String::from_utf8(bytes).map_err(std::io::Error::other));
    match source {
        Ok(source) if work.is_current() => answer(split(&source).body),
        Ok(_) => refused("the open work has moved"),
        Err(error) => refused(format!("the branch cannot be read: {error}")),
    }
}

fn read_where_we_are(server: &Vivarium) -> CallToolResult {
    match server.work_dir().and_then(roots::where_we_are_prose) {
        Some(prose) => answer(prose),
        None => refused("this work has no «Dónde estamos»"),
    }
}

fn propose_comment(server: &Vivarium, arguments: JsonObject) -> CallToolResult {
    let Ok(asked) = parse::<ProposeComment>(arguments) else {
        return refused(
            "propose_comment takes a branch, the exact quote, an optional label (norma, oficio, voz, continuidad or gusto), a rationale and an optional proposal, and nothing else",
        );
    };
    let Some(work) = server.work_dir() else {
        return refused("no work is open");
    };
    let Some(file) = server.branch_file(work, &asked.branch) else {
        return refused(format!(
            "there is no branch called {} in this work",
            asked.branch
        ));
    };
    let proposal = Proposal {
        quote: &asked.quote,
        label: asked.label,
        rationale: &asked.rationale,
        proposal: asked.proposal.as_deref(),
        at: &(server.now)(),
    };
    match (server.write)(work, &file, &proposal) {
        Ok(comment) => {
            let kept = serde_json::to_string(&comment);
            let created = CommentCreated {
                work_id: server.work.clone(),
                branch_id: asked.branch,
                comment,
            };
            let _ = server.events.send(EngineEvent::CommentCreated(created));
            match kept {
                Ok(text) => answer(text),
                Err(error) => refused(format!("the comment was kept but cannot be shown: {error}")),
            }
        }
        Err(error) => refused(error.to_string()),
    }
}

/// The arguments of a tool call, as the tool's own type; none when they are not what it takes.
fn parse<T: for<'de> Deserialize<'de>>(arguments: JsonObject) -> Result<T, serde_json::Error> {
    serde_json::from_value(serde_json::Value::Object(arguments))
}

/// What a tool answers with when it worked.
fn answer(text: impl Into<String>) -> CallToolResult {
    CallToolResult::success(vec![ContentBlock::text(text.into())])
}

/// What a tool answers with when it did not: a message the agent can read, and no error of the
/// protocol, which would hide it.
fn refused(why: impl Into<String>) -> CallToolResult {
    CallToolResult::error(vec![ContentBlock::text(why.into())])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_allowlist_is_three_reads_and_one_comment() {
        let tools = all().unwrap_or_default();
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
    fn the_arguments_of_a_comment_are_the_ones_the_schema_names() {
        let tools = all().unwrap_or_default();
        let schema = tools[3].schema_as_json_value();
        assert_eq!(
            schema["required"],
            serde_json::json!(["branch", "quote", "rationale"])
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
        arguments["label"] = serde_json::json!("another label");
        assert!(
            parse::<ProposeComment>(arguments.as_object().cloned().unwrap_or_default()).is_err()
        );
        let unknown = serde_json::json!({ "branch": "b", "quote": "q", "rationale": "r", "path": "/etc/passwd" });
        assert!(parse::<ProposeComment>(unknown.as_object().cloned().unwrap_or_default()).is_err());
    }
}
