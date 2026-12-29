//! The two tasks that take one turn and no tool: a turn of the conversation that starts a tree and the
//! fields of a root being created. Everything either may use is in the prompt, and its answer is held to
//! a schema. Claude Code does it here; Codex, in its own module.

use std::{process::Stdio, time::Duration};

use serde::Deserialize;
use serde_json::Value;
use tokio_util::sync::CancellationToken;

use super::{Claude, process, restrict_agent};
use crate::EngineError;
use crate::ai::record::Fault;

/// How long one of these turns may take: it prints nothing until it ends, so there is no sign to wait on.
pub(in crate::ai) const TURN_TIMEOUT: Duration = Duration::from_secs(600);

#[derive(Deserialize)]
struct ResultMessage {
    is_error: bool,
    structured_output: Option<Value>,
    /// The models the turn used, by name.
    #[serde(default, rename = "modelUsage")]
    model_usage: serde_json::Map<String, Value>,
}

/// What a turn answered, still to be read, and the model that said it, when one did.
pub(in crate::ai) struct Said {
    pub(in crate::ai) answer: Value,
    pub(in crate::ai) model: Option<String>,
}

impl Claude {
    pub(in crate::ai) async fn one_turn(
        &self,
        (prompt, schema, folder): (&str, &Value, &str),
        tuning: &[String],
        stop: &CancellationToken,
        fault: &mut Fault,
    ) -> Result<Option<Said>, EngineError> {
        let directory = tempfile::Builder::new()
            .prefix(folder)
            .tempdir_in("/private/tmp")?;
        let mut command = self.command(stop).await?;
        let schema = schema.to_string();
        command
            .current_dir(directory.path())
            .args(["-p", "--output-format", "json", "--json-schema", &schema])
            .stdin(Stdio::piped())
            .stderr(Stdio::piped());
        restrict_agent(&mut command, r#"{"mcpServers":{}}"#, None);
        command.args(tuning);
        let heard =
            process::output_heard(&mut command, stop, TURN_TIMEOUT, prompt.as_bytes()).await;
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
