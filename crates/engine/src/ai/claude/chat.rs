//! Chat uses the same restricted process as review and sends the conversation over stdin.

use std::{net::SocketAddr, process::Stdio};

use serde_json::Value;
use tokio::{io::AsyncWriteExt, process::Child};
use tokio_util::sync::CancellationToken;

use super::{Claude, agent_command, process, stream};
use crate::ai::chat::ChatStage;
use crate::payload::{ClaudeStatus, ReviewStage};

pub(in crate::ai) enum ChatOutput<'a> {
    Connected(Option<&'a str>),
    Text(&'a str),
    ResultText(&'a str),
    ResetAt(Option<u64>),
}

impl Claude {
    pub(in crate::ai) async fn chat(
        &self,
        address: SocketAddr,
        token: &str,
        prompt: &str,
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
        let mut command = agent_command(command, directory.path(), address, token);
        command
            .arg("--include-partial-messages")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped());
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
    let Some(init) = stream.initialized().await else {
        return ChatStage::Error;
    };
    report(ChatOutput::Connected(init["model"].as_str()));
    let mut partial = false;
    while let Some(event) = stream.next().await {
        if let Some(stage) = receive(&event, &mut partial, &mut report) {
            return stage;
        }
    }
    ChatStage::Error
}

fn receive(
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
