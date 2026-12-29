//! Claude Code owns login. A review starts with only Vivarium's MCP tools.

mod chat;
mod jobs;
mod live;
pub(in crate::ai) mod one_turn;
pub(super) mod process;
mod prompt;
mod stream;
#[cfg(test)]
mod tests;

pub(super) use chat::ChatOutput;
pub(crate) use jobs::{Agent, Jobs, Note};
pub(super) use live::LiveTurn;
pub(super) use prompt::PromptFile;
pub(crate) use prompt::clear_stale;

use std::ffi::OsString;
use std::io;
use std::net::SocketAddr;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{ExitStatus, Stdio};
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::time::Duration;

use serde::Deserialize;
use tokio::io::AsyncWriteExt;
use tokio::process::{Child, ChildStdin, Command};
use tokio::sync::Mutex;
use tokio_util::sync::CancellationToken;

use crate::ai::Ran;
use crate::ai::pulse::Pulse;
use crate::payload::{ClaudeStatus, ReviewStage};
use stream::Init;

pub(crate) const TOKEN: &str = "VIVARIUM_MCP_TOKEN";
const MIN_VERSION: (u32, u32, u32) = (2, 1, 302);
const SHELL_TIMEOUT: Duration = Duration::from_secs(3);
const STATUS_TIMEOUT: Duration = Duration::from_secs(10);
const LOGIN_TIMEOUT: Duration = Duration::from_secs(300);

#[derive(Default)]
pub(crate) struct Claude {
    path: Mutex<Option<OsString>>,
    /// The app's cache folder, where the files of a run's fixed layer wait; none where there is none.
    cache: OnceLock<PathBuf>,
    pub(crate) pulse: Pulse,
    pub(in crate::ai) sessions: live::Sessions,
}

/// When the usage limit a run met is lifted, in seconds since 1970, if Claude said. Each run keeps
/// its own, so another run never reads or clears it.
#[derive(Default)]
pub(crate) struct ResetAt(AtomicU64);

impl ResetAt {
    pub(crate) fn get(&self) -> Option<u64> {
        Some(self.0.load(Ordering::Acquire)).filter(|at| *at > 0)
    }
}

impl Claude {
    /// Tells where the app keeps its cache. Only the first folder given counts.
    pub(crate) fn use_cache(&self, folder: PathBuf) {
        let _ = self.cache.set(folder);
    }

    pub(super) fn cache(&self) -> Option<&Path> {
        self.cache.get().map(PathBuf::as_path)
    }

    pub(super) async fn command(&self, stop: &CancellationToken) -> io::Result<Command> {
        let launch = self.launch(stop).await?;
        Ok(process::command(launch.program, &launch.path))
    }

    /// Where Claude Code is and the `PATH` to run it with.
    async fn launch(&self, stop: &CancellationToken) -> io::Result<live::Launch> {
        let mut cached = tokio::select! {
            biased;
            () = stop.cancelled() => return Err(io::ErrorKind::Interrupted.into()),
            cache = self.path.lock() => cache,
        };
        if let Some(path) = cached.as_deref()
            && let Some(program) = executable(path, "claude")
        {
            return Ok(live::Launch::new(program, path).caching(self.cache(), &self.pulse));
        }
        *cached = None;
        let path = process::login_path(stop, SHELL_TIMEOUT)
            .await
            .map_err(io::Error::other)?;
        let program = executable(&path, "claude").ok_or(io::ErrorKind::NotFound)?;
        let launch = live::Launch::new(program, &path).caching(self.cache(), &self.pulse);
        *cached = Some(path);
        Ok(launch)
    }

    /// Has the runs of a test start the `claude` found in `folder`.
    #[cfg(test)]
    pub(super) fn found_in(&self, folder: &Path) {
        *self.path.blocking_lock() = Some(folder.as_os_str().to_owned());
    }

    /// Whether Claude Code is on this Mac.
    pub(super) async fn installed(&self, stop: &CancellationToken) -> bool {
        !matches!(self.launch(stop).await, Err(error) if error.kind() == io::ErrorKind::NotFound)
    }

    pub(super) async fn status(&self, stop: &CancellationToken) -> ClaudeStatus {
        let mut command = match self.command(stop).await {
            Ok(command) => command,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return ClaudeStatus::Missing,
            Err(_) => return ClaudeStatus::Error,
        };
        let found = process::output(command.arg("--version"), stop, STATUS_TIMEOUT).await;
        match found {
            Ok((exit, stdout)) if exit.success() => match version(&stdout) {
                Some(found) if found < MIN_VERSION => ClaudeStatus::Outdated,
                Some(_) => self.account_status(stop).await,
                None => ClaudeStatus::Error,
            },
            _ => ClaudeStatus::Error,
        }
    }

    async fn account_status(&self, stop: &CancellationToken) -> ClaudeStatus {
        let Ok(mut command) = self.command(stop).await else {
            return ClaudeStatus::Error;
        };
        match process::output(command.args(["auth", "status"]), stop, STATUS_TIMEOUT).await {
            Ok((exit, stdout)) => account(exit, &stdout),
            Err(_) => ClaudeStatus::Error,
        }
    }

    async fn auth(&self, sign_in: bool, stop: &CancellationToken) -> ClaudeStatus {
        let action = if sign_in { "login" } else { "logout" };
        let Ok(mut command) = self.command(stop).await else {
            return ClaudeStatus::Error;
        };
        let result = process::output(command.args(["auth", action]), stop, LOGIN_TIMEOUT).await;
        if stop.is_cancelled() {
            return ClaudeStatus::SignedOut;
        }
        match result {
            Ok((exit, _)) if exit.success() => self.account_status(stop).await,
            _ => ClaudeStatus::Error,
        }
    }

    /// A run with `tuning` flags (the model, the effort and the fallback of its duty) added to the launch,
    /// and `system`, the fixed layer, as the end of its system prompt when it has one.
    #[allow(clippy::too_many_arguments)]
    pub(super) async fn run_editorial(
        &self,
        server: &super::Running,
        prompt: &str,
        stop: &CancellationToken,
        report: impl FnMut(ReviewStage),
        close: bool,
        heard: (&ResetAt, &Ran),
        flags: (&[String], Option<&str>),
    ) -> ReviewStage {
        let run = self.editorial(server, prompt, stop, report, close, heard, flags);
        super::record::timed("claude", "task", run).await
    }

    #[allow(clippy::too_many_arguments)]
    async fn editorial(
        &self,
        server: &super::Running,
        prompt: &str,
        stop: &CancellationToken,
        report: impl FnMut(ReviewStage),
        close: bool,
        (reset, ran): (&ResetAt, &Ran),
        (tuning, system): (&[String], Option<&str>),
    ) -> ReviewStage {
        match self.status(stop).await {
            ClaudeStatus::Connected { .. } => {}
            ClaudeStatus::Missing => return ReviewStage::Missing,
            ClaudeStatus::Outdated => return ReviewStage::Outdated,
            ClaudeStatus::SignedOut => return ReviewStage::SignedOut,
            ClaudeStatus::Error => return ReviewStage::Error,
        }
        let Ok(directory) = tempfile::Builder::new()
            .prefix("vivarium-review-")
            .tempdir_in("/private/tmp")
        else {
            return ReviewStage::Error;
        };
        let Ok(command) = self.command(stop).await else {
            return ReviewStage::Error;
        };
        let layer = match system
            .map(|text| PromptFile::create(self.cache(), directory.path(), text))
            .transpose()
        {
            Ok(layer) => layer,
            Err(_) => return ReviewStage::Error,
        };
        let seen = AtomicUsize::new(0);
        let stage = observe(
            review_command_with(
                command,
                directory.path(),
                server.address,
                &server.token,
                (tuning, layer.as_ref().map(PromptFile::path)),
            ),
            prompt,
            stop,
            report,
            close,
            (&reset.0, &seen, &self.pulse),
            ran,
        )
        .await;
        reached(stage, seen.load(Ordering::Acquire), server)
    }
}

/// A run that says it is done has had every tool call it made reach Vivarium. A call that never did
/// (the session to the tools was lost after the last one that did) is no finished run: what it would
/// have proposed never arrived, and the author is told the tools could not be reached.
fn reached(stage: ReviewStage, called: usize, server: &super::Running) -> ReviewStage {
    if stage == ReviewStage::Done && called > server.calls.load(Ordering::Acquire) {
        ReviewStage::McpUnavailable
    } else {
        stage
    }
}

pub(super) fn executable(path: &std::ffi::OsStr, name: &str) -> Option<PathBuf> {
    std::env::split_paths(path)
        .filter(|dir| dir.is_absolute())
        .map(|dir| dir.join(name))
        .find(|file| {
            file.metadata()
                .is_ok_and(|meta| meta.is_file() && meta.permissions().mode() & 0o111 != 0)
        })
}

fn version(stdout: &[u8]) -> Option<(u32, u32, u32)> {
    let version = std::str::from_utf8(stdout)
        .ok()?
        .split_whitespace()
        .next()?;
    let mut parts = version.split('.');
    let major = parts.next()?.parse().ok()?;
    let minor = parts.next()?.parse().ok()?;
    let patch = parts.next()?.split('-').next()?.parse().ok()?;
    Some((major, minor, patch))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Account {
    logged_in: bool,
    auth_method: Option<String>,
    email: Option<String>,
}

fn account(exit: ExitStatus, stdout: &[u8]) -> ClaudeStatus {
    let Ok(account) = serde_json::from_slice::<Account>(stdout) else {
        return ClaudeStatus::Error;
    };
    match (
        exit.code(),
        account.logged_in,
        account.auth_method.as_deref(),
    ) {
        (Some(0), true, Some("claude.ai")) => ClaudeStatus::Connected {
            account: account.email,
        },
        (Some(0), true, _) | (Some(1 | 0), false, _) => ClaudeStatus::SignedOut,
        _ => ClaudeStatus::Error,
    }
}

pub(crate) fn setup() -> io::Result<()> {
    let status = std::process::Command::new("/usr/bin/open")
        .arg("https://code.claude.com/docs/en/setup")
        .status()?;
    if status.success() {
        Ok(())
    } else {
        Err(io::Error::other("could not open Claude Code setup"))
    }
}

#[cfg(test)]
pub(crate) fn review_command(
    command: Command,
    directory: &Path,
    address: SocketAddr,
    token: &str,
) -> Command {
    review_command_with(command, directory, address, token, (&[], None))
}

/// The launch of an editorial run. What it asks goes on stdin: nothing of the author's is ever on a
/// command line, which any program of the computer can read.
fn review_command_with(
    command: Command,
    directory: &Path,
    address: SocketAddr,
    token: &str,
    (tuning, system): (&[String], Option<&Path>),
) -> Command {
    let mut command = agent_command(command, directory, address, token);
    // Nothing of it is shown: it is how a run that thinks for long is told from one that does not answer.
    command.arg("--include-partial-messages").args(tuning);
    if let Some(file) = system {
        command.arg("--append-system-prompt-file").arg(file);
    }
    command
}

fn agent_command(
    mut command: Command,
    directory: &Path,
    address: SocketAddr,
    token: &str,
) -> Command {
    let mcp = serde_json::json!({"mcpServers": {"vivarium": {
        "type": "http",
        "url": format!("http://{address}{}", super::server::PATH),
        "headers": {"Authorization": "Bearer ${VIVARIUM_MCP_TOKEN}"}
    }}});
    command.env(TOKEN, token).current_dir(directory).args([
        "-p",
        "--output-format",
        "stream-json",
        "--verbose",
    ]);
    restrict_agent(&mut command, &mcp.to_string(), Some("mcp__vivarium__*"));
    command
}

/// The launch that only asks Claude Code what it offers: as closed as a run's, with no tool, no server
/// and nothing kept.
pub(super) fn list_command(mut command: Command, directory: &Path) -> Command {
    command.current_dir(directory).args([
        "-p",
        "--input-format",
        "stream-json",
        "--output-format",
        "stream-json",
        "--verbose",
    ]);
    restrict_agent(&mut command, r#"{"mcpServers":{}}"#, None);
    command
}

fn restrict_agent(command: &mut Command, mcp: &str, allowed: Option<&str>) {
    // The settings turn memory off too; the variable is what the SDK's documentation asks for beside them.
    command.env("CLAUDE_CODE_DISABLE_AUTO_MEMORY", "1");
    command.args([
        "--strict-mcp-config",
        "--mcp-config",
        mcp,
        "--setting-sources=",
        "--settings",
        r#"{"disableAllHooks":true,"autoMemoryEnabled":false}"#,
        "--tools",
        "",
    ]);
    if let Some(allowed) = allowed {
        command.args(["--allowedTools", allowed]);
    }
    command.args(["--permission-mode", "dontAsk", "--no-session-persistence"]);
}

/// Debug builds only: appends to a file in the system temp folder, never in the author's space.
#[cfg(debug_assertions)]
pub(super) fn debug_log(line: &str) {
    use std::io::Write;
    if std::env::var_os("VIVARIUM_CLAUDE_DEBUG").is_none() {
        return;
    }
    let file = std::env::temp_dir().join("vivarium-claude-debug.log");
    if let Ok(mut file) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(file)
    {
        let _ = writeln!(file, "{line}");
    }
}

async fn observe(
    mut command: Command,
    prompt: &str,
    stop: &CancellationToken,
    report: impl FnMut(ReviewStage),
    close: bool,
    counts: (&AtomicU64, &AtomicUsize, &Pulse),
    ran: &Ran,
) -> ReviewStage {
    #[cfg(debug_assertions)]
    if std::env::var_os("VIVARIUM_CLAUDE_DEBUG").is_some() {
        let file = std::env::temp_dir().join("vivarium-claude-debug.err");
        if let Ok(file) = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(file)
        {
            command.stderr(file);
        }
    }
    command.stdin(Stdio::piped()).stdout(Stdio::piped());
    #[cfg(debug_assertions)]
    let heard = std::env::var_os("VIVARIUM_CLAUDE_DEBUG").is_none();
    #[cfg(not(debug_assertions))]
    let heard = true;
    if heard {
        command.stderr(Stdio::piped());
    }
    let Ok(mut child) = process::spawn(&mut command, stop) else {
        return ReviewStage::Error;
    };
    super::record::overhear("claude", child.stderr.take());
    let asked = feed(child.stdin.take(), prompt);
    let stage = tokio::select! {
        biased;
        () = stop.cancelled() => ReviewStage::Cancelled,
        (stage, ()) = async { tokio::join!(read_review(&mut child, report, close, (counts, ran)), asked) } => stage,
    };
    if stage != ReviewStage::Done {
        process::terminate(&mut child).await;
    }
    stage
}

/// Gives the child what it is asked, and closes its stdin. One that will not take it ends without a
/// result, and the run says so.
async fn feed(input: Option<ChildStdin>, prompt: &str) {
    if let Some(mut input) = input {
        let _ = input.write_all(prompt.as_bytes()).await;
    }
}

async fn read_review(
    child: &mut Child,
    mut report: impl FnMut(ReviewStage),
    close: bool,
    (counts, ran): ((&AtomicU64, &AtomicUsize, &Pulse), &Ran),
) -> ReviewStage {
    let Some(stdout) = child.stdout.take() else {
        return ReviewStage::Error;
    };
    let mut stream = stream::Stream::new(stdout, counts.2.clone());
    let Init::Ready(init) = stream.initialized().await else {
        return ReviewStage::McpUnavailable;
    };
    ran.reported(init["model"].as_str());
    report(ReviewStage::ReadingBranch);
    let result = stream.finish(report, close, (counts.0, counts.1)).await;
    if result == ReviewStage::Done && !child.wait().await.is_ok_and(|status| status.success()) {
        return ReviewStage::Error;
    }
    result
}
