use std::{process::Stdio, time::Duration};

use serde::Deserialize;
use tokio_util::sync::CancellationToken;

use super::{Claude, process, restrict_agent};
use crate::{ClaudeStatus, EngineError, RootFill};

const TURN_TIMEOUT: Duration = Duration::from_secs(120);

#[derive(Deserialize)]
struct ResultMessage {
    is_error: bool,
    structured_output: Option<RootFill>,
}

impl Claude {
    /// One turn that proposes the fields of a root being created. It runs with no tools and no
    /// access to the author's files: everything it may use is in the prompt.
    pub(super) async fn fill_root(
        &self,
        prompt: &str,
        tuning: &[String],
        stop: &CancellationToken,
    ) -> Result<RootFill, EngineError> {
        if !matches!(self.status(stop).await, ClaudeStatus::Connected { .. }) {
            return Err(EngineError::Invalid("Claude is not connected".into()));
        }
        let directory = tempfile::Builder::new()
            .prefix("vivarium-fill-root-")
            .tempdir_in("/private/tmp")?;
        let mut command = self.command(stop).await?;
        let schema = serde_json::to_string(&schemars::schema_for!(RootFill))
            .map_err(std::io::Error::other)?;
        command
            .current_dir(directory.path())
            .args(["-p", "--output-format", "json", "--json-schema", &schema])
            .stdin(Stdio::piped());
        restrict_agent(&mut command, r#"{"mcpServers":{}}"#, None);
        command.args(tuning);
        let (exit, bytes) =
            process::output_with_input(&mut command, stop, TURN_TIMEOUT, prompt.as_bytes()).await?;
        let reply = exit.success().then(|| read_reply(&bytes)).flatten();
        reply.ok_or_else(|| {
            EngineError::Invalid("Claude did not return a complete root proposal".into())
        })
    }
}

fn read_reply(bytes: &[u8]) -> Option<RootFill> {
    let result: ResultMessage = serde_json::from_slice(bytes).ok()?;
    (!result.is_error)
        .then_some(result.structured_output)
        .flatten()
}
