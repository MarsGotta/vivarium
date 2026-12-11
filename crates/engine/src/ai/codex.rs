//! Codex owns the ChatGPT session and receives only the tools for this run.

use std::ffi::OsString;
use std::io;
use std::net::SocketAddr;
use std::process::Stdio;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use serde_json::Value;
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::{Child, Command};
use tokio::sync::Mutex;
use tokio_util::sync::CancellationToken;

use super::claude::{TOKEN, executable, process};
use crate::payload::{CodexStatus, ReviewStage};

const STATUS_TIMEOUT: Duration = Duration::from_secs(10);
const AUTH_STORE: &str = "cli_auth_credentials_store=auto";
const LOGIN_TIMEOUT: Duration = Duration::from_secs(300);

#[derive(Default)]
pub(in crate::ai) struct Codex {
    path: Mutex<Option<OsString>>,
    expired: AtomicBool,
}

impl Codex {
    async fn command(&self, stop: &CancellationToken) -> io::Result<Command> {
        let mut path = self.path.lock().await;
        if let Some(cached) = path.as_deref()
            && let Some(program) = executable(cached, "codex")
        {
            return Ok(process::command(program, cached));
        }
        let resolved = process::login_path(stop, Duration::from_secs(3)).await?;
        let program = executable(&resolved, "codex").ok_or(io::ErrorKind::NotFound)?;
        let command = process::command(program, &resolved);
        *path = Some(resolved);
        Ok(command)
    }

    pub(in crate::ai) async fn status(&self, stop: &CancellationToken) -> CodexStatus {
        let mut command = match self.command(stop).await {
            Ok(command) => command,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return CodexStatus::Missing,
            Err(_) => return CodexStatus::Error,
        };
        let result = process::status_output(
            command.args(["-c", AUTH_STORE, "login", "status"]),
            stop,
            STATUS_TIMEOUT,
        )
        .await;
        let Ok((exit, stdout)) = result else {
            return CodexStatus::Error;
        };
        match (
            exit.code(),
            String::from_utf8_lossy(&stdout)
                .lines()
                .last()
                .map(str::trim),
        ) {
            (Some(0), Some("Logged in using ChatGPT")) if self.expired.load(Ordering::Acquire) => {
                CodexStatus::Expired
            }
            (Some(0), Some("Logged in using ChatGPT")) => CodexStatus::Connected,
            (Some(0 | 1), _) => CodexStatus::SignedOut,
            _ => CodexStatus::Error,
        }
    }

    pub(in crate::ai) async fn login(&self, stop: &CancellationToken) -> CodexStatus {
        let Ok(mut command) = self.command(stop).await else {
            return CodexStatus::Error;
        };
        let result = process::output(
            command.args([
                "-c",
                AUTH_STORE,
                "-c",
                "forced_login_method=chatgpt",
                "login",
            ]),
            stop,
            LOGIN_TIMEOUT,
        )
        .await;
        if stop.is_cancelled() {
            CodexStatus::SignedOut
        } else if result.is_ok_and(|(exit, _)| exit.success()) {
            self.expired.store(false, Ordering::Release);
            self.status(stop).await
        } else {
            CodexStatus::Error
        }
    }

    async fn disabled_features(&self, stop: &CancellationToken) -> Option<Vec<String>> {
        let home = tempfile::Builder::new()
            .prefix("vivarium-codex-home-")
            .tempdir_in("/private/tmp")
            .ok()?;
        let mut command = self.command(stop).await.ok()?;
        let (exit, listing) = process::output(
            command
                .env("CODEX_HOME", home.path())
                .args(["features", "list"]),
            stop,
            STATUS_TIMEOUT,
        )
        .await
        .ok()?;
        exit.success()
            .then(|| features_to_disable(&String::from_utf8_lossy(&listing)))
            .flatten()
    }

    pub(in crate::ai) async fn check(
        &self,
        address: SocketAddr,
        token: &str,
        prompt: &str,
        stop: &CancellationToken,
    ) -> ReviewStage {
        let Some(disable) = self.disabled_features(stop).await else {
            return if stop.is_cancelled() {
                ReviewStage::Cancelled
            } else {
                ReviewStage::Error
            };
        };
        let Ok(directory) = tempfile::Builder::new()
            .prefix("vivarium-consistency-")
            .tempdir_in("/private/tmp")
        else {
            return ReviewStage::Error;
        };
        let Ok(mut command) = self.command(stop).await else {
            return ReviewStage::Error;
        };
        let mcp = format!(
            r#"mcp_servers={{vivarium={{url="http://{address}{}",required=true,bearer_token_env_var="{TOKEN}",default_tools_approval_mode="auto"}}}}"#,
            super::server::PATH,
        );
        command.current_dir(directory.path()).env(TOKEN, token);
        command.args(arguments(&mcp, prompt, &disable));
        let stage = observe(command, stop).await;
        if stage == ReviewStage::SignedOut {
            self.expired.store(true, Ordering::Release);
        }
        stage
    }
}

/// Features that stay on because they carry no tool: transport, display and account plumbing.
/// Everything else Codex reports as enabled is switched off for the run, so a feature a later
/// Codex adds is off until someone decides it is harmless.
const KEPT: &[&str] = &[
    "api_key_cyber_access_programs",
    "api_key_model_discovery",
    "auth_elicitation",
    "bedrock_setup_wizard",
    "cli_daybreak",
    "code_mode_host_output_truncation",
    "code_mode_interrupt",
    "collaboration_modes",
    "compaction_image_budget",
    "concurrent_reasoning_summaries",
    "content_item_kinds",
    "daemon_auto_start",
    "daemon_updates",
    "deferred_tool_world_state",
    "enable_request_compression",
    "fast_mode",
    "gateway_setup_wizard",
    "gcp_setup_wizard",
    "guardian_approval",
    "guardian_include_additional_context",
    "guardian_reuse_parent_compaction",
    "in_app_chat",
    "in_app_dictation",
    "in_app_updates",
    "in_app_voice",
    "incremental_tools",
    "incremental_tools_legacy",
    "incremental_tools_legacy_gcp",
    "instant_interrupt",
    "item_ids",
    "mcp_connection_sharing",
    "mcp_lazy_stdio_startup",
    "mcp_oauth_refresh_coordination",
    "mcp_shared_repl_cwd",
    "mentions_v2",
    "prediction_preserve_parent_tools",
    "realtime_conversation",
    "reasoning_effort_override",
    "resize_all_images",
    "retain_client_tool_outputs",
    "sqlite",
    "steer",
    "system_proxy_fallback",
    "terminal_resize_reflow",
    "tool_call_mcp_elicitation",
    "tool_search_always_defer_mcp_tools",
    "tui_app_server",
    "tui_workspace",
    "ultrafast_mode",
    "unbounded_connection_retries",
    "unified_exec",
    "unified_image_budget",
    "untrusted_as_tool_output",
    "workspace_dependencies",
    "worktrees",
    "write_stdin_approval",
];

/// The features to switch off, read from `codex features list`: every enabled one that is not in
/// [`KEPT`]. `None` when the listing does not look like one, so the run does not start.
fn features_to_disable(listing: &str) -> Option<Vec<String>> {
    let mut known = false;
    let mut disable = Vec::new();
    for line in listing.lines() {
        let words: Vec<&str> = line.split_whitespace().collect();
        let [name, stage @ .., state] = words.as_slice() else {
            continue;
        };
        if stage.is_empty() || !matches!(*state, "true" | "false") {
            continue;
        }
        known |= *name == "shell_tool";
        if *state == "true" && stage != ["removed"] && !KEPT.contains(name) {
            disable.push((*name).to_owned());
        }
    }
    known.then_some(disable)
}

fn arguments(mcp: &str, prompt: &str, disable: &[String]) -> Vec<String> {
    let mut arguments: Vec<String> = [
        "exec",
        "--ignore-user-config",
        "--ignore-rules",
        "--ephemeral",
        "--skip-git-repo-check",
        "--json",
        "--sandbox",
        "read-only",
        "-c",
        r#"approval_policy="never""#,
        "-c",
        r#"web_search="disabled""#,
        "-c",
        "forced_login_method=chatgpt",
        "-c",
        AUTH_STORE,
        "-c",
        "project_doc_max_bytes=0",
    ]
    .map(str::to_owned)
    .into();
    for feature in disable {
        arguments.extend(["--disable".to_owned(), feature.clone()]);
    }
    arguments.extend([
        "-c".to_owned(),
        mcp.to_owned(),
        "--".to_owned(),
        prompt.to_owned(),
    ]);
    arguments
}

async fn observe(mut command: Command, stop: &CancellationToken) -> ReviewStage {
    let Ok(mut child) = process::spawn(command.stdout(Stdio::piped()), stop) else {
        return ReviewStage::Error;
    };
    let stage = tokio::select! {
        biased;
        () = stop.cancelled() => ReviewStage::Cancelled,
        stage = finish(&mut child) => stage,
    };
    if stage != ReviewStage::Done {
        process::terminate(&mut child).await;
    }
    stage
}

async fn finish(child: &mut Child) -> ReviewStage {
    let Some(stdout) = child.stdout.take() else {
        return ReviewStage::Error;
    };
    let mut lines = BufReader::new(stdout).lines();
    let mut completed = false;
    let mut expired = false;
    while let Ok(Some(line)) = lines.next_line().await {
        let event: Value = serde_json::from_str(&line).unwrap_or_default();
        match event["type"].as_str() {
            Some("turn.completed") => completed = true,
            Some("error") => expired |= expired_session(&event["message"]),
            Some("turn.failed") => {
                return if expired || expired_session(&event["error"]["message"]) {
                    ReviewStage::SignedOut
                } else {
                    ReviewStage::Error
                };
            }
            _ => {}
        }
    }
    if completed && child.wait().await.is_ok_and(|exit| exit.success()) {
        ReviewStage::Done
    } else {
        ReviewStage::Error
    }
}

fn expired_session(message: &Value) -> bool {
    message.as_str().is_some_and(|text| {
        text.contains("401 Unauthorized") || text.contains("refresh_token_expired")
    })
}

#[cfg(test)]
mod tests {
    use std::error::Error;
    use std::process::Command;

    use super::{KEPT, arguments, features_to_disable};

    const LISTING: &str = "\
shell_tool                               stable             true
view_image                               stable             true
memories                                 stable             true
chronicle                                under development  true
sqlite                                   removed            true
goals                                    stable             false
mcp_connection_sharing                   stable             true
";

    #[test]
    fn every_enabled_feature_that_is_not_kept_is_disabled() -> Result<(), Box<dyn Error>> {
        let disabled = features_to_disable(LISTING).ok_or("no listing")?;
        assert_eq!(
            disabled,
            ["shell_tool", "view_image", "memories", "chronicle"]
        );
        assert!(features_to_disable("nothing like a listing").is_none());
        let arguments = arguments("mcp", "prompt", &disabled);
        for feature in &disabled {
            let at = arguments
                .iter()
                .position(|item| item == feature)
                .ok_or("a feature is not disabled")?;
            assert_eq!(arguments[at - 1], "--disable");
        }
        for flag in [
            "--ignore-user-config",
            "--ignore-rules",
            "--skip-git-repo-check",
            "project_doc_max_bytes=0",
            "forced_login_method=chatgpt",
        ] {
            assert!(arguments.iter().any(|item| item == flag), "{flag}");
        }
        Ok(())
    }

    /// With the installed Codex, the run leaves enabled only the features in `KEPT`.
    #[test]
    fn the_installed_codex_has_no_tool_feature_left_on() -> Result<(), Box<dyn Error>> {
        let home = tempfile::tempdir()?;
        let list = |disable: &[String]| {
            let mut command = Command::new("codex");
            command.env("CODEX_HOME", home.path());
            for feature in disable {
                command.args(["--disable", feature]);
            }
            command.args(["features", "list"]).output().ok()
        };
        let Some(output) = list(&[]).filter(|output| output.status.success()) else {
            return Ok(());
        };
        let Some(disable) = features_to_disable(&String::from_utf8_lossy(&output.stdout)) else {
            return Ok(());
        };
        let after = list(&disable).ok_or("codex stopped answering")?;
        assert!(after.status.success(), "codex refused a --disable");
        let left: Vec<String> = String::from_utf8_lossy(&after.stdout)
            .lines()
            .filter_map(|line| {
                let words: Vec<&str> = line.split_whitespace().collect();
                let name = words.first()?;
                (words.last() == Some(&"true") && !KEPT.contains(name)).then(|| (*name).to_owned())
            })
            .collect();
        assert_eq!(left, Vec::<String>::new());
        Ok(())
    }
}
