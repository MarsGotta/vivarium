//! Only the protocol fields Vivarium needs. Model text is never shown or logged.

use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use serde_json::Value;
use tokio::io::{AsyncBufReadExt, BufReader, Lines};
use tokio::process::ChildStdout;

use crate::payload::ReviewStage;

const INIT_TIMEOUT: Duration = Duration::from_secs(45);

pub(super) struct Stream(Lines<BufReader<ChildStdout>>);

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
        self.initialized().await.is_some()
    }

    pub(super) async fn initialized(&mut self) -> Option<Value> {
        tokio::time::timeout(INIT_TIMEOUT, self.await_init())
            .await
            .ok()
            .flatten()
    }

    async fn await_init(&mut self) -> Option<Value> {
        while let Some(event) = self.next().await {
            match (event["type"].as_str(), event["subtype"].as_str()) {
                (Some("system"), Some("init")) => return connected(&event).then_some(event),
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
        reset: &AtomicU64,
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

fn connected(event: &Value) -> bool {
    let errors = &event["mcp_server_errors"];
    let clean = errors.is_null() || errors.as_array().is_some_and(Vec::is_empty);
    clean && event["mcp_servers"].as_array().is_some_and(|servers| {
        matches!(servers.as_slice(), [server] if server["name"] == "vivarium" && server["status"] == "connected")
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
    "list_skills",
    "read_skill",
    "query_graph",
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

    #[test]
    fn a_tool_without_a_stage_is_still_cut() {
        let mut pending = HashMap::new();
        let call = json!({ "message": { "content": [named("delete_everything")] } });
        assert!(!register_tools(&call, &mut pending, &mut |_| {}, false));
    }
}
