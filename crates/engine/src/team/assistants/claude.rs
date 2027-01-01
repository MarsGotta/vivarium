//! Claude Code owns login. A review starts with only Vivarium's MCP tools.

mod chat;
mod live;
mod one_turn;
mod prompt;
mod stream;
#[cfg(test)]
mod tests;

pub(crate) use crate::team::assistants::claude::live::IdleEnd;
pub(super) use crate::team::assistants::claude::prompt::PromptFile;
pub(crate) use crate::team::assistants::claude::prompt::clear_stale;

use std::io;
use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::process::{ExitStatus, Stdio};
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};

use rmcp::model::Tool;
use serde::Deserialize;
use tokio::io::AsyncWriteExt;
use tokio::process::{Child, ChildStdin, Command};
use tokio_util::sync::CancellationToken;

use crate::base::assistants::ClaudeStatus;
use crate::team::assistants::ask::{State, Turn};
use crate::team::assistants::claude::stream::Init;
use crate::team::assistants::known::Known;
use crate::team::assistants::limits::{LOGIN_TIMEOUT, STATUS_TIMEOUT};
use crate::team::assistants::process::{self, Finder};
use crate::team::assistants::pulse::Pulse;
use crate::team::assistants::ran::Ran;
use crate::team::assistants::{TOKEN, claude, record};
use crate::team::payload::ReviewStage;
use crate::team::tools;

const MIN_VERSION: (u32, u32, u32) = (2, 1, 302);

#[derive(Default)]
pub(crate) struct Claude {
    program: Finder,
    /// The app's cache folder, where the files of a run's fixed layer wait; none where there is none.
    cache: OnceLock<PathBuf>,
    pub(crate) pulse: Pulse,
    pub(super) sessions: claude::live::Sessions,
    pub(super) known: Known,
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
    async fn launch(&self, stop: &CancellationToken) -> io::Result<claude::live::Launch> {
        let (program, path) = self.program.find("claude", stop).await?;
        Ok(claude::live::Launch::new(program, &path).caching(self.cache(), &self.pulse))
    }

    /// Has the runs of a test start the `claude` found in `folder`.
    #[cfg(test)]
    pub(super) fn found_in(&self, folder: &Path) {
        self.program.found_in(folder);
    }

    /// Whether Claude Code is on this Mac.
    pub(super) async fn installed(&self, stop: &CancellationToken) -> bool {
        !matches!(self.launch(stop).await, Err(error) if error.kind() == io::ErrorKind::NotFound)
    }

    pub(super) async fn status(&self, stop: &CancellationToken) -> ClaudeStatus {
        let status = self.ask_status(stop).await;
        self.known.hold(said(&status));
        status
    }

    async fn ask_status(&self, stop: &CancellationToken) -> ClaudeStatus {
        let mut command = match self.command(stop).await {
            Ok(command) => command,
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                return ClaudeStatus::Missing;
            }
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

    pub(super) async fn auth(&self, sign_in: bool, stop: &CancellationToken) -> ClaudeStatus {
        self.known.forget();
        let status = self.sign(sign_in, stop).await;
        self.known
            .hold(said(&status).filter(|_| !stop.is_cancelled()));
        status
    }

    async fn sign(&self, sign_in: bool, stop: &CancellationToken) -> ClaudeStatus {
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

    /// An editorial run. It may find the session gone: it is asked again before it is next counted on.
    pub(super) async fn run(
        &self,
        server: &tools::Running,
        turn: &Turn,
        stop: &CancellationToken,
        report: impl FnMut(ReviewStage),
        heard: (&ResetAt, &Ran),
    ) -> ReviewStage {
        let stage = self.editorial(server, turn, stop, report, heard).await;
        if matches!(stage, ReviewStage::SignedOut | ReviewStage::Error) {
            self.known.forget();
        }
        stage
    }

    async fn editorial(
        &self,
        server: &tools::Running,
        turn: &Turn,
        stop: &CancellationToken,
        report: impl FnMut(ReviewStage),
        (reset, ran): (&ResetAt, &Ran),
    ) -> ReviewStage {
        match State::from(self.status(stop).await) {
            State::Connected => {}
            away => return away.refusal(),
        }
        let Ok(directory) = process::run_folder("review") else {
            return ReviewStage::Error;
        };
        let Ok(command) = self.command(stop).await else {
            return ReviewStage::Error;
        };
        let layer = match turn
            .system
            .as_deref()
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
                (&turn.tuning, layer.as_ref().map(PromptFile::path)),
            ),
            &turn.prompt,
            stop,
            report,
            &server.tools,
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
fn reached(stage: ReviewStage, called: usize, server: &tools::Running) -> ReviewStage {
    if stage == ReviewStage::Done && called > server.calls.load(Ordering::Acquire) {
        ReviewStage::McpUnavailable
    } else {
        stage
    }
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

/// Whether a status settles that it can answer; nothing when it could not be told.
fn said(status: &ClaudeStatus) -> Option<bool> {
    match status {
        ClaudeStatus::Connected { .. } => Some(true),
        ClaudeStatus::Error => None,
        _ => Some(false),
    }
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
    let mut command = restricted_command(command, directory, address, token);
    // Nothing of it is shown: it is how a run that thinks for long is told from one that does not answer.
    command.arg("--include-partial-messages").args(tuning);
    if let Some(file) = system {
        command.arg("--append-system-prompt-file").arg(file);
    }
    command
}

fn restricted_command(
    mut command: Command,
    directory: &Path,
    address: SocketAddr,
    token: &str,
) -> Command {
    let mcp = serde_json::json!({"mcpServers": {"vivarium": {
        "type": "http",
        "url": format!("http://{address}{}", tools::PATH),
        "headers": {"Authorization": "Bearer ${VIVARIUM_MCP_TOKEN}"}
    }}});
    command.env(TOKEN, token).current_dir(directory).args([
        "-p",
        "--output-format",
        "stream-json",
        "--verbose",
    ]);
    restrict(&mut command, &mcp.to_string(), Some("mcp__vivarium__*"));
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
    restrict(&mut command, r#"{"mcpServers":{}}"#, None);
    command
}

fn restrict(command: &mut Command, mcp: &str, allowed: Option<&str>) {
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
    offered: &[Tool],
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
    record::overhear("claude", child.stderr.take());
    let asked = feed(child.stdin.take(), prompt);
    let ends = (ReviewStage::Cancelled, ReviewStage::Done);
    process::followed(child, stop, ends, async |child| {
        let read = read_review(child, report, offered, (counts, ran));
        tokio::join!(read, asked).0
    })
    .await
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
    offered: &[Tool],
    (counts, ran): ((&AtomicU64, &AtomicUsize, &Pulse), &Ran),
) -> ReviewStage {
    let Some(stdout) = child.stdout.take() else {
        return ReviewStage::Error;
    };
    let mut stream = claude::stream::Stream::new(stdout, counts.2.clone());
    let Init::Ready(init) = stream.initialized().await else {
        return ReviewStage::McpUnavailable;
    };
    ran.reported(init["model"].as_str());
    report(ReviewStage::ReadingBranch);
    let result = stream.finish(report, offered, (counts.0, counts.1)).await;
    if result == ReviewStage::Done && !child.wait().await.is_ok_and(|status| status.success()) {
        return ReviewStage::Error;
    }
    result
}
