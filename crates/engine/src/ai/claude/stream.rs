//! Only the protocol fields Vivarium needs. Model text is never shown or logged.

use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::time::Duration;

use serde_json::Value;
use tokio::io::{AsyncBufReadExt, BufReader, Lines};
use tokio::process::ChildStdout;

use crate::payload::ReviewStage;

const INIT_TIMEOUT: Duration = Duration::from_secs(45);

pub(super) struct Stream(Lines<BufReader<ChildStdout>>);

/// What Claude Code's `system/init` event says about the run that is starting.
pub(super) enum Init {
    /// Only Vivarium's server is connected, with only Vivarium's tools.
    Ready(Value),
    /// The run carries a tool, an MCP server or a plugin Vivarium did not give it.
    Refused,
    /// Vivarium's server did not connect, or no init arrived.
    Failed,
}

impl Stream {
    pub(super) fn new(output: ChildStdout) -> Self {
        Self(BufReader::new(output).lines())
    }

    pub(super) async fn next(&mut self) -> Option<Value> {
        while let Ok(Some(line)) = self.0.next_line().await {
            #[cfg(debug_assertions)]
            super::debug_log(&format!("stdout {line}"));
            if let Ok(value) = serde_json::from_str(&line) {
                return Some(value);
            }
        }
        None
    }

    pub(super) async fn init(&mut self) -> bool {
        matches!(self.initialized().await, Init::Ready(_))
    }

    pub(super) async fn initialized(&mut self) -> Init {
        let event = tokio::time::timeout(INIT_TIMEOUT, self.await_init())
            .await
            .ok()
            .flatten();
        event.map_or(Init::Failed, verdict)
    }

    async fn await_init(&mut self) -> Option<Value> {
        while let Some(event) = self.next().await {
            match (event["type"].as_str(), event["subtype"].as_str()) {
                (Some("system"), Some("init")) => return Some(event),
                (Some("result"), _) => return None,
                _ => {}
            }
        }
        None
    }

    pub(super) async fn finish(
        &mut self,
        mut report: impl FnMut(ReviewStage),
        close: bool,
        (reset, calls): (&AtomicU64, &AtomicUsize),
    ) -> ReviewStage {
        let mut pending = HashMap::new();
        while let Some(event) = self.next().await {
            match event["type"].as_str() {
                Some("result") => return finish_result(&event, &pending),
                Some("rate_limit_event") if event["rate_limit_info"]["status"] == "rejected" => {
                    let at = event["rate_limit_info"]["resetsAt"].as_u64().unwrap_or(0);
                    reset.store(at, Ordering::Release);
                    return ReviewStage::UsageLimit;
                }
                Some("assistant") if !register_tools(&event, &mut pending, &mut report, close) => {
                    return ReviewStage::McpUnavailable;
                }
                Some("assistant") => {
                    let called = content(&event)
                        .filter(|part| part["type"] == "tool_use")
                        .count();
                    calls.fetch_add(called, Ordering::AcqRel);
                }
                Some("user") if !tool_results(&event, &mut pending, close) => {
                    return ReviewStage::McpUnavailable;
                }
                _ => {}
            }
        }
        ReviewStage::Error
    }
}

fn finish_result(event: &Value, pending: &HashMap<String, bool>) -> ReviewStage {
    let stage = result(event);
    if stage == ReviewStage::Done && !pending.is_empty() {
        ReviewStage::McpUnavailable
    } else {
        stage
    }
}

pub(super) fn content(event: &Value) -> impl Iterator<Item = &Value> {
    event["message"]["content"].as_array().into_iter().flatten()
}

fn register_tools(
    event: &Value,
    pending: &mut HashMap<String, bool>,
    report: &mut impl FnMut(ReviewStage),
    close: bool,
) -> bool {
    content(event)
        .filter(|part| part["type"] == "tool_use")
        .all(|part| {
            let Some(id) = part["id"].as_str() else {
                return false;
            };
            let Some(stage) = tool_stage(part, close) else {
                return false;
            };
            report(stage);
            // A read the server refuses (the model looks at another branch for context, or asks for a
            // skill that is not there) is answered with the refusal and the run goes on; the scope
            // still demands the reviewed branch read.
            pending.insert(id.to_owned(), may_be_refused(part["name"].as_str()));
            true
        })
}

/// The reads whose refusal is told to the model and is no failure of the run.
fn may_be_refused(name: Option<&str>) -> bool {
    matches!(
        name,
        Some(
            "mcp__vivarium__read_branch"
                | "mcp__vivarium__list_skills"
                | "mcp__vivarium__read_skill"
                | "mcp__vivarium__read_memory"
                | "mcp__vivarium__search_memory"
                | "mcp__vivarium__search_conversations"
        )
    )
}

fn tool_results(event: &Value, pending: &mut HashMap<String, bool>, close: bool) -> bool {
    content(event)
        .filter(|part| part["type"] == "tool_result")
        .all(|part| {
            let read = part["tool_use_id"]
                .as_str()
                .and_then(|id| pending.remove(id));
            read.is_some_and(|read| close || read || part["is_error"] != true)
        })
}

/// Built-in tools that read or write files, run commands, reach the web or start agents. A launch that
/// lists one of them is refused. `--allowedTools` with `dontAsk` already denies every tool but Vivarium's,
/// so this check is a second line, and a harmless built-in it has not seen (`EndConversation`) is let by.
const DENIED: [&str; 19] = [
    "bash",
    "bashoutput",
    "killshell",
    "killbash",
    "read",
    "write",
    "edit",
    "multiedit",
    "notebookedit",
    "glob",
    "grep",
    "ls",
    "webfetch",
    "websearch",
    "task",
    "agent",
    "skill",
    "slashcommand",
    "monitor",
];

/// What a launch's `system/init` allows: its own MCP server connected and nothing that `unexpected` names.
/// Every run reads it and stops before the model is asked anything when it is not `Ready`. The tools it
/// lists that are neither Vivarium's nor denied go to the debug trace, to see them after a real run.
pub(super) fn verdict(event: Value) -> Init {
    if unexpected(&event) {
        return Init::Refused;
    }
    #[cfg(debug_assertions)]
    {
        let unknown = unknown_tools(&event);
        if !unknown.is_empty() {
            super::debug_log(&format!(
                "init lists tools that are not Vivarium's: {unknown:?}"
            ));
        }
    }
    if connected(&event) {
        Init::Ready(event)
    } else {
        Init::Failed
    }
}

/// The tools of a launch that are none of Vivarium's and none denied: kept in the trace of a run and in
/// the turn's journal, so a real launch shows what Claude Code lists.
pub(super) fn unknown_tools(init: &Value) -> Vec<String> {
    tool_names(init)
        .filter(|name| !name.starts_with("mcp__vivarium__"))
        .map(str::to_owned)
        .collect()
}

fn tool_names(init: &Value) -> impl Iterator<Item = &str> {
    init["tools"].as_array().into_iter().flatten().map(|tool| {
        // A name that cannot be read is treated as a denied one.
        tool.as_str()
            .or_else(|| tool["name"].as_str())
            .unwrap_or("bash")
    })
}

fn denied(name: &str) -> bool {
    let name = name.to_ascii_lowercase();
    (name.starts_with("mcp__") && !name.starts_with("mcp__vivarium__"))
        || DENIED.contains(&name.as_str())
}

fn absent(list: &Value) -> bool {
    list.is_null() || list.as_array().is_some_and(Vec::is_empty)
}

fn connected(event: &Value) -> bool {
    let errors = &event["mcp_server_errors"];
    let clean = errors.is_null() || errors.as_array().is_some_and(Vec::is_empty);
    clean && event["mcp_servers"].as_array().is_some_and(|servers| {
        matches!(servers.as_slice(), [server] if server["name"] == "vivarium" && server["status"] == "connected")
    })
}

/// Whether the run lists an MCP server that is not Vivarium's, a plugin that is not part of Claude Code
/// itself, or a tool that touches files, commands, the web or agents (or an MCP tool that is not
/// Vivarium's). Claude Code is launched with none of them, so seeing one means the launch did not hold,
/// and the run stops before the model is asked anything. A harmless built-in it has not seen
/// (`EndConversation`) is let by.
fn unexpected(event: &Value) -> bool {
    let foreign_server = event["mcp_servers"]
        .as_array()
        .into_iter()
        .flatten()
        .any(|server| server["name"] != "vivarium");
    foreign_server || foreign_plugin(&event["plugins"]) || tool_names(event).any(denied)
}

/// Whether the launch lists a plugin that did not ship inside Claude Code. Since 2.1.341 every launch lists
/// the plugins built into Claude Code (`"path": "builtin"`, source `<name>@builtin`): no settings source, folder
/// or flag of the author's brings them, and the tool list is still checked on its own. Any other plugin, or one
/// whose fields cannot be read, means the launch did not hold.
fn foreign_plugin(plugins: &Value) -> bool {
    if absent(plugins) {
        return false;
    }
    let Some(plugins) = plugins.as_array() else {
        return true;
    };
    plugins.iter().any(|plugin| {
        let built_in = plugin["path"] == "builtin"
            && plugin["source"]
                .as_str()
                .is_some_and(|source| source.ends_with("@builtin"));
        !built_in
    })
}

/// The tools that only read what the author's work holds.
const CONTEXT_READS: &[&str] = &[
    "list_branches",
    "list_legacy_files",
    "read_legacy_file",
    "read_where_we_are",
    "list_roots",
    "read_root",
    "read_voice",
    "read_story_state",
    "read_work_document",
    "read_knowledge",
    "read_decisions",
    "read_notebook",
    "read_craft_metrics",
    "read_timeline",
    "list_scenes",
    "read_character_functions",
    "read_setups",
    "read_scene",
    "read_style",
    "read_preferences",
    "read_task_context",
    "search_canon",
    "read_canon",
    "read_scene_checks",
    "read_practice_guide",
    "read_rejections",
    "list_skills",
    "read_skill",
    "query_graph",
    "search_work",
    "read_paragraphs",
    "read_memory",
    "search_memory",
    "search_conversations",
];

/// The tools that propose a change for the author to decide, offered to a close and the runs like it.
const CLOSE_PROPOSALS: &[&str] = &[
    "propose_change",
    "propose_group",
    "propose_voice",
    "propose_plan",
    "propose_decision",
    "propose_function",
    "propose_practice_entry",
    "propose_attribution",
    "propose_presence",
    "propose_preference",
    "propose_marks",
    "propose_example",
];

fn tool_stage(part: &Value, close: bool) -> Option<ReviewStage> {
    let name = part["name"].as_str()?;
    let Some(tool) = name.strip_prefix("mcp__vivarium__") else {
        // The CLI can emit this built-in terminal signal when MCP tools are enabled.
        return (name == "EndConversation").then_some(ReviewStage::Reviewing);
    };
    if matches!(tool, "read_branch" | "read_thread") {
        return Some(ReviewStage::ReadingBranch);
    }
    if CONTEXT_READS.contains(&tool) {
        return Some(ReviewStage::ReadingContext);
    }
    let proposes = close && CLOSE_PROPOSALS.contains(&tool);
    let comments = matches!(tool, "begin_lens" | "propose_comment" | "reply_to_comment");
    (proposes || comments).then_some(ReviewStage::Reviewing)
}

pub(super) fn result(event: &Value) -> ReviewStage {
    if event["subtype"] == "success" && event["is_error"] == false {
        ReviewStage::Done
    } else if event["result"].as_str().is_some_and(|text| {
        let text = text.to_ascii_lowercase();
        text.contains("rate limit")
            || text.contains("usage limit")
            || text.contains("you've hit your limit")
    }) {
        ReviewStage::UsageLimit
    } else {
        ReviewStage::Error
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn init(tools: &Value, servers: &Value, plugins: &Value) -> Value {
        json!({ "type": "system", "subtype": "init", "tools": tools, "mcp_servers": servers, "plugins": plugins })
    }

    const OURS: &str = r#"[{"name":"vivarium","status":"connected"}]"#;

    fn servers(text: &str) -> Value {
        serde_json::from_str(text).unwrap_or_default()
    }

    #[test]
    fn a_run_with_only_vivariums_tools_and_server_goes_on() {
        let event = init(
            &json!(["mcp__vivarium__read_branch", "EndConversation"]),
            &servers(OURS),
            &json!([]),
        );
        assert!(!unexpected(&event));
        assert!(connected(&event));
        assert!(
            !unexpected(&json!({ "mcp_servers": servers(OURS) })),
            "an init that lists no tools names none"
        );
    }

    #[test]
    fn a_tool_that_is_not_vivariums_stops_the_run() {
        for tool in ["Bash", "Read", "mcp__other__thing", "WebSearch"] {
            let event = init(
                &json!(["mcp__vivarium__read_branch", tool]),
                &servers(OURS),
                &json!([]),
            );
            assert!(unexpected(&event), "{tool}");
        }
        assert!(unexpected(&init(&json!([3]), &servers(OURS), &json!([]))));
    }

    #[test]
    fn another_mcp_server_or_any_plugin_stops_the_run() {
        let two = servers(
            r#"[{"name":"vivarium","status":"connected"},{"name":"github","status":"connected"}]"#,
        );
        assert!(unexpected(&init(&json!([]), &two, &json!([]))));
        let plugin = json!([{ "name": "memory", "path": "/somewhere" }]);
        assert!(unexpected(&init(&json!([]), &servers(OURS), &plugin)));
    }

    use crate::ai::tools;

    fn named(tool: &str) -> Value {
        json!({ "type": "tool_use", "id": "t1", "name": format!("mcp__vivarium__{tool}") })
    }

    /// Every tool a review run offers must have a stage: a tool without one is cut as unavailable
    /// the first time a model calls it, so a new tool cannot be forgotten.
    #[test]
    fn every_tool_a_review_may_call_has_a_stage() {
        let runs = [
            ("review", tools::all(true), false),
            ("discussion", tools::discussion_tools(), false),
            ("close", tools::for_close(), true),
            ("propagation", tools::for_propagation(), true),
            ("canon", tools::for_canon(), true),
            ("presence", tools::for_presence(), true),
            ("migration", tools::for_migration(), true),
        ];
        for (run, list, close) in runs {
            let list = list.unwrap_or_default();
            assert!(!list.is_empty(), "{run} offers no tools");
            for tool in list {
                assert!(
                    tool_stage(&named(&tool.name), close).is_some(),
                    "{run}: {} has no stage",
                    tool.name
                );
            }
        }
    }

    #[test]
    fn a_consistency_run_that_reads_a_skill_is_not_cut() {
        let mut stages = Vec::new();
        let mut pending = HashMap::new();
        let call = json!({ "message": { "content": [named("list_skills"), {
            "type": "tool_use", "id": "t2", "name": "mcp__vivarium__read_skill" }] } });
        assert!(register_tools(
            &call,
            &mut pending,
            &mut |s| stages.push(s),
            false
        ));
        assert_eq!(stages, [ReviewStage::ReadingContext; 2]);
        // The server answered the unknown skill with a refusal; the run goes on.
        let refused = json!({ "message": { "content": [
            { "type": "tool_result", "tool_use_id": "t1", "is_error": false },
            { "type": "tool_result", "tool_use_id": "t2", "is_error": true }] } });
        assert!(tool_results(&refused, &mut pending, false));
        assert!(pending.is_empty());
    }

    // agent-run-layer-5
    #[test]
    fn a_memory_read_the_server_refuses_is_no_failure_of_a_review() {
        let mut pending = HashMap::new();
        let call = json!({ "message": { "content": [
            { "type": "tool_use", "id": "m1", "name": "mcp__vivarium__read_memory" },
            { "type": "tool_use", "id": "m2", "name": "mcp__vivarium__search_memory" },
            { "type": "tool_use", "id": "m3", "name": "mcp__vivarium__search_conversations" }] } });
        assert!(register_tools(&call, &mut pending, &mut |_| {}, false));
        let refused = json!({ "message": { "content": [
            { "type": "tool_result", "tool_use_id": "m1", "is_error": true },
            { "type": "tool_result", "tool_use_id": "m2", "is_error": true },
            { "type": "tool_result", "tool_use_id": "m3", "is_error": true }] } });
        assert!(tool_results(&refused, &mut pending, false));
    }

    #[test]
    fn a_tool_without_a_stage_is_still_cut() {
        let mut pending = HashMap::new();
        let call = json!({ "message": { "content": [named("delete_everything")] } });
        assert!(!register_tools(&call, &mut pending, &mut |_| {}, false));
    }
}
