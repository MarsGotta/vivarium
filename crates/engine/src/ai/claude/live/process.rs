//! The process itself: how it is launched, what is said to it and what it says back.

use std::io;
use std::net::SocketAddr;
use std::process::Stdio;
use std::time::Duration;

use serde_json::{Value, json};
use tempfile::TempDir;
use tokio::io::AsyncWriteExt;
use tokio::process::{Child, ChildStdin};

use super::Launch;
use crate::ai::claude::PromptFile;
use crate::ai::claude::chat::chat_command;
use crate::ai::claude::{process, stream::Stream};

/// How long an interrupted reply may take to say it stopped before the process is ended instead.
pub(super) const INTERRUPT_GRACE: Duration = Duration::from_secs(5);

/// The context a conversation may fill before its process is replaced by one that starts from the
/// transcript, in tokens. An assumption: a little more than half of a 200 000-token window, where
/// Claude Code would otherwise compact on its own.
const CONTEXT_LIMIT: u64 = 120_000;

/// Roughly how many bytes of text make a token, for a stream that says nothing about its usage.
const BYTES_PER_TOKEN: usize = 3;

pub(super) struct Process {
    child: Child,
    input: ChildStdin,
    pub(super) stream: Stream,
    _directory: TempDir,
    /// The file of the fixed layer, removed with the process.
    _layer: Option<PromptFile>,
    /// The turn this process last answered to its end.
    pub(super) covered: Option<String>,
    /// Which stable layer the process was started with.
    pub(super) layer: u64,
    /// Whether the reply under way has ended with a `result`: only then is the stream at rest.
    pub(super) settled: bool,
    pub(super) model: Option<String>,
    /// The tools its launch listed that are not Vivarium's: told again with every reply it gives.
    pub(super) unknown: Vec<String>,
    footprint: Footprint,
    interrupts: u32,
}

/// How much of its context a process has used.
#[derive(Default)]
struct Footprint {
    tokens: u64,
    bytes: usize,
}

impl Process {
    pub(super) fn spawn(
        launch: &Launch,
        address: SocketAddr,
        token: &str,
        (system, tuning): (Option<&str>, &[String]),
    ) -> io::Result<Self> {
        let directory = tempfile::Builder::new()
            .prefix("vivarium-chat-")
            .tempdir_in("/private/tmp")?;
        let command = process::command(&launch.program, &launch.path);
        let layer = system
            .map(|text| PromptFile::create(launch.cache.as_deref(), directory.path(), text))
            .transpose()?;
        let mut command = live_command(
            command,
            directory.path(),
            (address, token),
            (layer.as_ref().map(PromptFile::path), tuning),
        );
        let mut child = process::spawn(&mut command, &tokio_util::sync::CancellationToken::new())?;
        let (Some(input), Some(output)) = (child.stdin.take(), child.stdout.take()) else {
            return Err(io::Error::other("the process has no pipes"));
        };
        Ok(Self {
            child,
            input,
            stream: Stream::new(output, launch.pulse.clone()),
            _directory: directory,
            _layer: layer,
            covered: None,
            layer: super::fingerprint(system, tuning),
            settled: false,
            model: None,
            unknown: Vec::new(),
            footprint: Footprint::default(),
            interrupts: 0,
        })
    }

    pub(super) async fn send(&mut self, text: &str) -> io::Result<()> {
        self.footprint.bytes += text.len();
        self.settled = false;
        self.write(&user_message(text)).await
    }

    /// Asks Claude Code to stop the reply under way, and keep the process.
    pub(super) async fn interrupt(&mut self) -> io::Result<()> {
        self.interrupts += 1;
        self.write(&interrupt_request(self.interrupts)).await
    }

    async fn write(&mut self, line: &str) -> io::Result<()> {
        self.input.write_all(line.as_bytes()).await?;
        self.input.flush().await
    }

    /// Whether the process is still running.
    pub(super) fn alive(&mut self) -> bool {
        matches!(self.child.try_wait(), Ok(None))
    }

    pub(super) fn note_reply(&mut self, event: &Value) {
        if let Some(text) = event["event"]["delta"]["text"].as_str() {
            self.footprint.bytes += text.len();
        }
        if event["type"] == "assistant"
            && let Some(tokens) = context_tokens(&event["message"]["usage"])
        {
            self.footprint.tokens = tokens;
        }
    }

    /// Whether the conversation has filled enough of the context for the next reply to start over.
    pub(super) fn grown(&self) -> bool {
        self.footprint.tokens > CONTEXT_LIMIT
            || u64::try_from(self.footprint.bytes / BYTES_PER_TOKEN).unwrap_or(u64::MAX)
                > CONTEXT_LIMIT
    }

    pub(super) async fn terminate(mut self) {
        process::terminate(&mut self.child).await;
    }
}

/// The context a request used: what it read fresh, wrote to the cache and read from it.
pub(super) fn context_tokens(usage: &Value) -> Option<u64> {
    let parts = [
        "input_tokens",
        "cache_creation_input_tokens",
        "cache_read_input_tokens",
    ];
    parts
        .iter()
        .map(|part| usage[*part].as_u64())
        .try_fold(0_u64, |total, part| part.map(|part| total + part))
        .or_else(|| usage["input_tokens"].as_u64())
}

/// The launch of a chat turn, kept for a conversation: the same restricted launch with the stable layer
/// in a file, input and output both as stream-json, and Claude Code's own compaction off (Vivarium starts
/// a new process from its transcript instead).
fn live_command(
    command: tokio::process::Command,
    directory: &std::path::Path,
    connection: (SocketAddr, &str),
    stable: (Option<&std::path::Path>, &[String]),
) -> tokio::process::Command {
    let mut command = chat_command(command, directory, connection, stable);
    command
        .args(["--input-format", "stream-json"])
        .env("DISABLE_AUTO_COMPACT", "1")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped());
    command
}

/// One question, as the stream-json input of Claude Code takes it: a line of JSON.
pub(super) fn user_message(text: &str) -> String {
    let message = json!({
        "type": "user",
        "message": {"role": "user", "content": text},
        "parent_tool_use_id": null,
    });
    format!("{message}\n")
}

/// The request that stops the reply under way and leaves the session open.
pub(super) fn interrupt_request(number: u32) -> String {
    let request = json!({
        "type": "control_request",
        "request_id": format!("vivarium-interrupt-{number}"),
        "request": {"subtype": "interrupt"},
    });
    format!("{request}\n")
}

#[cfg(test)]
pub(super) fn arguments(
    address: SocketAddr,
    stable: (Option<&std::path::Path>, &[String]),
) -> Vec<String> {
    let command = process::command("/fixture/bin/claude", std::ffi::OsStr::new("/fixture/bin"));
    let command = live_command(
        command,
        std::path::Path::new("/private/tmp/x"),
        (address, "token"),
        stable,
    );
    command
        .as_std()
        .get_args()
        .map(|argument| argument.to_string_lossy().into_owned())
        .collect()
}
