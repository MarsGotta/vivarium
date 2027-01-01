//! The two tasks that take one turn and no tool: a turn of the conversation that starts a tree and the
//! fields of a root being created. Everything either may use is in the prompt, and its answer is held to
//! a schema. Claude Code does it here; Codex, in its own module.

use std::process::Stdio;

use serde::Deserialize;
use serde_json::Value;
use tokio_util::sync::CancellationToken;

use crate::base::error::EngineError;
use crate::team::assistants::ask::Turn;
use crate::team::assistants::claude::{Claude, restrict};
use crate::team::assistants::limits::TURN_TIMEOUT;
use crate::team::assistants::process;
use crate::team::assistants::record::Fault;
use crate::team::assistants::reply::Said;

#[derive(Deserialize)]
struct ResultMessage {
    is_error: bool,
    structured_output: Option<Value>,
    /// The models the turn used, by name.
    #[serde(default, rename = "modelUsage")]
    model_usage: serde_json::Map<String, Value>,
}

impl Claude {
    pub(crate) async fn one_turn(
        &self,
        turn: &Turn,
        (schema, task): (&Value, &str),
        stop: &CancellationToken,
        fault: &mut Fault,
    ) -> Result<Option<Said>, EngineError> {
        let directory = process::run_folder(task)?;
        let mut command = self.command(stop).await?;
        let schema = schema.to_string();
        command
            .current_dir(directory.path())
            .args(["-p", "--output-format", "json", "--json-schema", &schema])
            .stdin(Stdio::piped())
            .stderr(Stdio::piped());
        restrict(&mut command, r#"{"mcpServers":{}}"#, None);
        command.args(&turn.tuning);
        let prompt = turn.prompt.as_bytes();
        let heard = process::output_heard(&mut command, stop, TURN_TIMEOUT, prompt).await;
        let (exit, bytes, errors) = heard.inspect_err(|error| {
            *fault = Fault::of(None, &error.to_string());
        })?;
        let said = exit.success().then(|| read_reply(&bytes)).flatten();
        if said.is_none() {
            *fault = Fault::of(exit.code(), &printed(&bytes, &errors));
        }
        Ok(said)
    }
}

/// What a turn that failed printed: the message of its result, and stderr.
fn printed(bytes: &[u8], errors: &[u8]) -> String {
    let result = serde_json::from_slice::<Value>(bytes).ok();
    let message = result.as_ref().and_then(|value| value["result"].as_str());
    format!(
        "{} {}",
        message.unwrap_or_default(),
        String::from_utf8_lossy(errors)
    )
}

/// The answer of a turn that ended well. Claude Code may use a second, small model for its own
/// upkeep, so a model is named only when the turn used one.
fn read_reply(bytes: &[u8]) -> Option<Said> {
    let result: ResultMessage = serde_json::from_slice(bytes).ok()?;
    let answer = result.structured_output.filter(|_| !result.is_error)?;
    let mut used = result.model_usage.keys();
    let model = used.next().filter(|_| used.next().is_none()).cloned();
    Some(Said { answer, model })
}
