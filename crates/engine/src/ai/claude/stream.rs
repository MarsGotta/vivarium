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
            // A read the server refuses (the model looks at another branch for context) is answered
            // with the refusal and the run goes on; the scope still demands the reviewed branch read.
            pending.insert(id.to_owned(), part["name"] == "mcp__vivarium__read_branch");
            true
        })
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

fn tool_stage(part: &Value, close: bool) -> Option<ReviewStage> {
    match part["name"].as_str()? {
        "mcp__vivarium__read_branch" | "mcp__vivarium__read_thread" => {
            Some(ReviewStage::ReadingBranch)
        }
        "mcp__vivarium__list_branches"
        | "mcp__vivarium__list_legacy_files"
        | "mcp__vivarium__read_legacy_file"
        | "mcp__vivarium__read_where_we_are"
        | "mcp__vivarium__list_roots"
        | "mcp__vivarium__read_root"
        | "mcp__vivarium__read_voice"
        | "mcp__vivarium__read_story_state"
        | "mcp__vivarium__read_work_document"
        | "mcp__vivarium__read_knowledge"
        | "mcp__vivarium__read_decisions"
        | "mcp__vivarium__read_notebook"
        | "mcp__vivarium__read_craft_metrics"
        | "mcp__vivarium__read_timeline"
        | "mcp__vivarium__list_scenes"
        | "mcp__vivarium__read_character_functions"
        | "mcp__vivarium__read_setups"
        | "mcp__vivarium__read_scene"
        | "mcp__vivarium__read_style"
        | "mcp__vivarium__read_preferences"
        | "mcp__vivarium__read_task_context"
        | "mcp__vivarium__search_canon"
        | "mcp__vivarium__read_canon"
        | "mcp__vivarium__read_scene_checks"
        | "mcp__vivarium__read_practice_guide"
        | "mcp__vivarium__query_graph" => Some(ReviewStage::ReadingContext),
        "mcp__vivarium__propose_change"
        | "mcp__vivarium__propose_group"
        | "mcp__vivarium__propose_voice"
        | "mcp__vivarium__propose_plan"
        | "mcp__vivarium__propose_decision"
        | "mcp__vivarium__propose_function"
        | "mcp__vivarium__propose_practice_entry"
        | "mcp__vivarium__propose_attribution"
        | "mcp__vivarium__propose_presence"
            if close =>
        {
            Some(ReviewStage::Reviewing)
        }
        "mcp__vivarium__begin_lens"
        | "mcp__vivarium__propose_comment"
        | "mcp__vivarium__reply_to_comment" => Some(ReviewStage::Reviewing),
        // The CLI can emit this built-in terminal signal when MCP tools are enabled.
        "EndConversation" => Some(ReviewStage::Reviewing),
        _ => None,
    }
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
