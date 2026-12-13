//! Chat uses the same restricted process as review and sends the conversation over stdin.

use std::io::{self, Write};
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::{net::SocketAddr, process::Stdio};

use serde_json::Value;
use tokio::{
    io::AsyncWriteExt,
    process::{Child, Command},
};
use tokio_util::sync::CancellationToken;

use super::stream::Init;
use super::{Claude, agent_command, process, stream};
use crate::ai::chat::ChatStage;
use crate::payload::{ClaudeStatus, ReviewStage};

pub(in crate::ai) enum ChatOutput<'a> {
    Connected(Option<&'a str>),
    Text(&'a str),
    ResultText(&'a str),
    ResetAt(Option<u64>),
    /// The tools Claude Code's launch listed that are none of Vivarium's, for the turn's journal.
    Unknown(Vec<String>),
    /// The reply starts again from nothing: what came before it was lost with its process.
    Restart,
}

impl Claude {
    pub(in crate::ai) async fn chat(
        &self,
        address: SocketAddr,
        token: &str,
        prompt: &str,
        (system, tuning): (Option<&str>, &[String]),
        stop: &CancellationToken,
        report: impl FnMut(ChatOutput<'_>),
    ) -> ChatStage {
        match self.status(stop).await {
            ClaudeStatus::Connected { .. } => {}
            ClaudeStatus::Error => return ChatStage::Error,
            _ => return ChatStage::Disconnected,
        }
        let Ok(directory) = tempfile::Builder::new()
            .prefix("vivarium-chat-")
            .tempdir_in("/private/tmp")
        else {
            return ChatStage::Error;
        };
        let Ok(command) = self.command(stop).await else {
            return ChatStage::Error;
        };
        let system = match system.map(|text| system_prompt(directory.path(), text)) {
            Some(Ok(file)) => Some(file),
            Some(Err(_)) => return ChatStage::Error,
            None => None,
        };
        let mut command = chat_command(
            command,
            directory.path(),
            (address, token),
            (system.as_deref(), tuning),
        );
        command.stdin(Stdio::piped()).stdout(Stdio::piped());
        let Ok(mut child) = process::spawn(&mut command, stop) else {
            return ChatStage::Error;
        };
        let stage = tokio::select! {
            biased;
            () = stop.cancelled() => ChatStage::Stopped,
            stage = exchange(&mut child, prompt, report) => stage,
        };
        if stage != ChatStage::Done {
            process::terminate(&mut child).await;
        }
        stage
    }
}

/// The launch of one chat turn: the restricted review launch, the stable layer as the end of the system
/// prompt (a file outside the author's space) and the partial messages the chat shows as they arrive.
pub(super) fn chat_command(
    command: Command,
    directory: &Path,
    (address, token): (SocketAddr, &str),
    (system, tuning): (Option<&Path>, &[String]),
) -> Command {
    let mut command = agent_command(command, directory, address, token);
    command.args(tuning);
    if let Some(file) = system {
        command.arg("--append-system-prompt-file").arg(file);
    }
    command.arg("--include-partial-messages");
    command
}

/// The stable part of the turn's context, in a file of the run's private folder (outside the author's
/// space, and gone with the run), where Claude Code reads it as the end of its system prompt.
pub(super) fn system_prompt(directory: &Path, text: &str) -> io::Result<PathBuf> {
    let file = directory.join("system-prompt.md");
    let mut open = std::fs::OpenOptions::new();
    open.write(true).create_new(true).mode(0o600);
    open.open(&file)?.write_all(text.as_bytes())?;
    Ok(file)
}

async fn exchange(
    child: &mut Child,
    prompt: &str,
    report: impl FnMut(ChatOutput<'_>),
) -> ChatStage {
    let (Some(mut input), Some(output)) = (child.stdin.take(), child.stdout.take()) else {
        return ChatStage::Error;
    };
    let mut stream = stream::Stream::new(output);
    let send = async move { input.write_all(prompt.as_bytes()).await };
    let (stage, sent) = tokio::join!(read(&mut stream, report), send);
    if stage == ChatStage::Done
        && (sent.is_err() || !child.wait().await.is_ok_and(|exit| exit.success()))
    {
        ChatStage::Error
    } else {
        stage
    }
}

async fn read(stream: &mut stream::Stream, mut report: impl FnMut(ChatOutput<'_>)) -> ChatStage {
    let init = match stream.initialized().await {
        Init::Ready(init) => init,
        Init::Refused => return ChatStage::LaunchRefused,
        Init::Failed => return ChatStage::Error,
    };
    report(ChatOutput::Connected(init["model"].as_str()));
    report(ChatOutput::Unknown(stream::unknown_tools(&init)));
    let mut partial = false;
    while let Some(event) = stream.next().await {
        if let Some(stage) = receive(&event, &mut partial, &mut report) {
            return stage;
        }
    }
    ChatStage::Error
}

pub(super) fn receive(
    event: &Value,
    partial: &mut bool,
    report: &mut impl FnMut(ChatOutput<'_>),
) -> Option<ChatStage> {
    match event["type"].as_str() {
        Some("stream_event") => {
            if let Some(text) = delta_text(event) {
                report(ChatOutput::Text(text));
                *partial = true;
            }
        }
        Some("assistant") if event["error"] == "authentication_failed" => {
            return Some(ChatStage::Disconnected);
        }
        Some("assistant") => {
            if !*partial {
                assistant_text(event, report);
            }
            *partial = false;
        }
        Some("rate_limit_event") if event["rate_limit_info"]["status"] == "rejected" => {
            report(ChatOutput::ResetAt(
                event["rate_limit_info"]["resetsAt"].as_u64(),
            ));
            return Some(ChatStage::UsageLimit);
        }
        Some("result") => return Some(result(event, report)),
        _ => {}
    }
    None
}

fn delta_text(event: &Value) -> Option<&str> {
    let delta = &event["event"]["delta"];
    (delta["type"] == "text_delta")
        .then(|| delta["text"].as_str())
        .flatten()
}

fn assistant_text(event: &Value, report: &mut impl FnMut(ChatOutput<'_>)) {
    for text in stream::content(event)
        .filter(|part| part["type"] == "text")
        .filter_map(|part| part["text"].as_str())
    {
        report(ChatOutput::Text(text));
    }
}

fn result(event: &Value, report: &mut impl FnMut(ChatOutput<'_>)) -> ChatStage {
    match stream::result(event) {
        ReviewStage::Done => {
            if let Some(text) = event["result"].as_str() {
                report(ChatOutput::ResultText(text));
            }
            ChatStage::Done
        }
        ReviewStage::UsageLimit => ChatStage::UsageLimit,
        _ => ChatStage::Error,
    }
}

#[cfg(test)]
mod tests {
    use std::ffi::OsStr;

    use super::*;

    /// The whole command line of a chat turn, pinned: the restricted launch, the fixed layer in a file and
    /// nothing the design forbids.
    #[test]
    fn a_chat_turn_launches_with_the_read_only_contract_and_its_fixed_layer_in_a_file() {
        let command = chat_command(
            process::command("/fixture/bin/claude", OsStr::new("/fixture/bin")),
            Path::new("/private/tmp/vivarium-chat-fixture"),
            (SocketAddr::from(([127, 0, 0, 1], 32123)), "fixture-token"),
            (
                Some(Path::new(
                    "/private/tmp/vivarium-chat-fixture/system-prompt.md",
                )),
                &[],
            ),
        );
        let args: Vec<_> = command.as_std().get_args().collect();
        let expected = [
            "-p",
            "--output-format",
            "stream-json",
            "--verbose",
            "--strict-mcp-config",
            "--mcp-config",
            r#"{"mcpServers":{"vivarium":{"headers":{"Authorization":"Bearer ${VIVARIUM_MCP_TOKEN}"},"type":"http","url":"http://127.0.0.1:32123/mcp"}}}"#,
            "--setting-sources=",
            "--settings",
            r#"{"disableAllHooks":true,"autoMemoryEnabled":false}"#,
            "--tools",
            "",
            "--allowedTools",
            "mcp__vivarium__*",
            "--permission-mode",
            "dontAsk",
            "--no-session-persistence",
            "--append-system-prompt-file",
            "/private/tmp/vivarium-chat-fixture/system-prompt.md",
            "--include-partial-messages",
        ];
        assert_eq!(args, expected);
    }

    #[test]
    fn a_chat_turn_never_asks_for_what_the_design_forbids_and_keeps_memory_off() {
        let command = chat_command(
            process::command("/fixture/bin/claude", OsStr::new("/fixture/bin")),
            Path::new("/private/tmp/vivarium-chat-fixture"),
            (SocketAddr::from(([127, 0, 0, 1], 32123)), "fixture-token"),
            (
                Some(Path::new(
                    "/private/tmp/vivarium-chat-fixture/system-prompt.md",
                )),
                &[],
            ),
        );
        let args: Vec<_> = command.as_std().get_args().collect();
        let envs: Vec<_> = command.as_std().get_envs().collect();
        let memory_off = envs.iter().any(|(name, value)| {
            *name == "CLAUDE_CODE_DISABLE_AUTO_MEMORY" && *value == Some(OsStr::new("1"))
        });
        assert!(memory_off);
        for forbidden in [
            "--bare",
            "--add-dir",
            "--plugin-dir",
            "--trust",
            "bypassPermissions",
            "--dangerously-skip-permissions",
        ] {
            assert!(!args.iter().any(|arg| *arg == forbidden), "{forbidden}");
        }
        assert!(
            !envs.iter().any(|(name, _)| *name == "CLAUDE_CONFIG_DIR"),
            "the user's own configuration is never moved"
        );
    }

    #[test]
    fn a_turn_with_no_fixed_layer_asks_for_no_file() {
        let command = chat_command(
            process::command("/fixture/bin/claude", OsStr::new("/fixture/bin")),
            Path::new("/private/tmp/vivarium-chat-fixture"),
            (SocketAddr::from(([127, 0, 0, 1], 32123)), "t"),
            (None, &[]),
        );
        let args: Vec<_> = command.as_std().get_args().collect();
        assert!(!args.iter().any(|arg| *arg == "--append-system-prompt-file"));
        assert_eq!(
            args.last().copied(),
            Some(OsStr::new("--include-partial-messages"))
        );
    }

    #[test]
    fn a_chat_turn_adds_only_the_models_flags_of_its_duty_to_the_restricted_launch() {
        let launch = |tuning: &[String]| -> Vec<String> {
            chat_command(
                process::command("/fixture/bin/claude", OsStr::new("/fixture/bin")),
                Path::new("/private/tmp/vivarium-chat-fixture"),
                (SocketAddr::from(([127, 0, 0, 1], 32123)), "t"),
                (None, tuning),
            )
            .as_std()
            .get_args()
            .map(|arg| arg.to_string_lossy().into_owned())
            .collect()
        };
        let tuning: Vec<String> = [
            "--model",
            "opus",
            "--fallback-model",
            "sonnet",
            "--effort",
            "high",
        ]
        .map(str::to_owned)
        .into();
        let (plain, tuned) = (launch(&[]), launch(&tuning));
        let at = tuned
            .iter()
            .position(|arg| arg == "--no-session-persistence")
            .map_or(0, |at| at + 1);
        let mut without = tuned.clone();
        let flags: Vec<String> = without.drain(at..at + 6).collect();
        assert_eq!(without, plain, "nothing else changes");
        assert_eq!(flags, tuning, "after the restrictions, before the rest");
    }
}
