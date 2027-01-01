//! Chat uses the same restricted process as review and sends the conversation over stdin.

use std::net::SocketAddr;
use std::path::Path;
use std::process::Stdio;

use serde_json::Value;
use tokio::io::AsyncWriteExt;
use tokio::process::{Child, Command};
use tokio_util::sync::CancellationToken;

use crate::base::assistants::ClaudeStatus;
use crate::team::assistants::ask::Turn;
use crate::team::assistants::claude::stream::Init;
use crate::team::assistants::claude::{self, Claude, PromptFile, restricted_command};
use crate::team::assistants::process;
use crate::team::assistants::pulse::Pulse;
use crate::team::assistants::reply::ChatOutput;
use crate::team::chat::ChatStage;
use crate::team::payload::ReviewStage;
use crate::team::tools::Running;

impl Claude {
    pub(crate) async fn chat(
        &self,
        server: &Running,
        turn: &Turn,
        stop: &CancellationToken,
        report: impl FnMut(ChatOutput<'_>),
    ) -> ChatStage {
        if let Some(stage) = unready(self.status(stop).await) {
            return stage;
        }
        let Ok(directory) = process::run_folder("chat") else {
            return ChatStage::Error;
        };
        let Ok(command) = self.command(stop).await else {
            return ChatStage::Error;
        };
        let system = match turn
            .system
            .as_deref()
            .map(|text| PromptFile::create(self.cache(), directory.path(), text))
        {
            Some(Ok(file)) => Some(file),
            Some(Err(_)) => return ChatStage::Error,
            None => None,
        };
        let mut command = chat_command(
            command,
            directory.path(),
            (server.address, &server.token),
            (system.as_ref().map(PromptFile::path), &turn.tuning),
        );
        command.stdin(Stdio::piped()).stdout(Stdio::piped());
        let Ok(child) = process::spawn(&mut command, stop) else {
            return ChatStage::Error;
        };
        let ends = (ChatStage::Stopped, ChatStage::Done);
        process::followed(child, stop, ends, async |child| {
            exchange(child, &turn.prompt, &self.pulse, report).await
        })
        .await
    }
}

/// How a reply ends that Claude Code cannot be asked for, when it cannot.
pub(super) fn unready(status: ClaudeStatus) -> Option<ChatStage> {
    match status {
        ClaudeStatus::Connected { .. } => None,
        ClaudeStatus::Error => Some(ChatStage::Error),
        _ => Some(ChatStage::Disconnected),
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
    let mut command = restricted_command(command, directory, address, token);
    command.args(tuning);
    if let Some(file) = system {
        command.arg("--append-system-prompt-file").arg(file);
    }
    command.arg("--include-partial-messages");
    command
}

async fn exchange(
    child: &mut Child,
    prompt: &str,
    pulse: &Pulse,
    report: impl FnMut(ChatOutput<'_>),
) -> ChatStage {
    let (Some(mut input), Some(output)) = (child.stdin.take(), child.stdout.take()) else {
        return ChatStage::Error;
    };
    let mut stream = claude::stream::Stream::new(output, pulse.clone());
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

async fn read(
    stream: &mut claude::stream::Stream,
    mut report: impl FnMut(ChatOutput<'_>),
) -> ChatStage {
    let init = match stream.initialized().await {
        Init::Ready(init) => init,
        Init::Refused => return ChatStage::LaunchRefused,
        Init::Failed => return ChatStage::Error,
    };
    report(ChatOutput::Connected(init["model"].as_str()));
    report(ChatOutput::Unknown(claude::stream::unknown_tools(&init)));
    let mut said = Said::default();
    while let Some(event) = stream.next().await {
        if let Some(stage) = receive(&event, &mut said, &mut report) {
            return stage;
        }
    }
    ChatStage::Error
}

/// What a reply has said so far. Claude Code tells one text at a time: the pieces as they are written, and
/// then the whole of it.
#[derive(Default)]
pub(super) struct Said {
    /// The pieces of the text under way have been told already.
    partial: bool,
    /// Something was said before.
    any: bool,
}

impl Said {
    /// The pieces of one text are joined as they come. A text that follows another, as after a tool, is a
    /// paragraph of its own.
    fn say(&mut self, text: &str, report: &mut impl FnMut(ChatOutput<'_>)) {
        if text.is_empty() {
            return;
        }
        if self.any && !self.partial {
            report(ChatOutput::Text("\n\n"));
        }
        report(ChatOutput::Text(text));
        self.any = true;
        self.partial = true;
    }
}

pub(super) fn receive(
    event: &Value,
    said: &mut Said,
    report: &mut impl FnMut(ChatOutput<'_>),
) -> Option<ChatStage> {
    match event["type"].as_str() {
        Some("stream_event") => {
            if let Some(text) = delta_text(event) {
                said.say(text, report);
            }
        }
        Some("assistant") if event["error"] == "authentication_failed" => {
            return Some(ChatStage::Disconnected);
        }
        Some("assistant") => {
            if !said.partial {
                assistant_text(event, said, report);
            }
            said.partial = false;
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

fn assistant_text(event: &Value, said: &mut Said, report: &mut impl FnMut(ChatOutput<'_>)) {
    for text in claude::stream::content(event)
        .filter(|part| part["type"] == "text")
        .filter_map(|part| part["text"].as_str())
    {
        said.partial = false;
        said.say(text, report);
    }
}

fn result(event: &Value, report: &mut impl FnMut(ChatOutput<'_>)) -> ChatStage {
    match claude::stream::result(event) {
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

    use serde_json::json;

    use super::*;

    /// What a reply reads as from the events Claude Code prints.
    fn heard(events: &[Value]) -> String {
        let mut said = Said::default();
        let mut text = String::new();
        for event in events {
            receive(event, &mut said, &mut |output| {
                if let ChatOutput::Text(part) = output {
                    text.push_str(part);
                }
            });
        }
        text
    }

    #[test]
    fn what_is_said_after_a_tool_is_a_paragraph_of_its_own() {
        let piece = |text: &str| json!({ "type": "stream_event", "event": { "delta": { "type": "text_delta", "text": text } } });
        let whole =
            |content: Value| json!({ "type": "assistant", "message": { "content": [content] } });
        let text = |text: &str| whole(json!({ "type": "text", "text": text }));
        let tool = || whole(json!({ "type": "tool_use", "name": "mcp__vivarium__read_outline" }));
        let pieces = [
            tool(),
            piece("Leo la "),
            piece("Escaleta."),
            text("Leo la Escaleta."),
            tool(),
            piece(""),
            piece("No puedo "),
            piece("borrarla."),
            text("No puedo borrarla."),
        ];
        assert_eq!(heard(&pieces), "Leo la Escaleta.\n\nNo puedo borrarla.");
        let wholes = [text("Leo la Escaleta."), tool(), text("No puedo borrarla.")];
        assert_eq!(heard(&wholes), "Leo la Escaleta.\n\nNo puedo borrarla.");
    }

    /// The whole command line of a chat turn, pinned: the restricted launch, the fixed layer in a file and
    /// nothing the design forbids.
    #[test]
    fn a_chat_turn_launches_with_the_read_only_contract_and_its_fixed_layer_in_a_file() {
        let command = chat_command(
            crate::team::assistants::process::command(
                "/fixture/bin/claude",
                OsStr::new("/fixture/bin"),
            ),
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
            crate::team::assistants::process::command(
                "/fixture/bin/claude",
                OsStr::new("/fixture/bin"),
            ),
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
            crate::team::assistants::process::command(
                "/fixture/bin/claude",
                OsStr::new("/fixture/bin"),
            ),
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
                crate::team::assistants::process::command(
                    "/fixture/bin/claude",
                    OsStr::new("/fixture/bin"),
                ),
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
