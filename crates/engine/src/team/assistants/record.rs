//! What the record of errors keeps of the assistants: that a run was asked for and how it ended, never
//! a word that went to them or came back.

use std::fmt::Debug;
use std::future::Future;
use std::time::Instant;

use tokio::io::{AsyncRead, AsyncReadExt};

use crate::base::trouble_log::{Level, Line, error_kind, note};

/// How much of what an assistant printed on stderr is read for its kind.
const HEARD: u64 = 16 * 1024;

/// A task about to be launched, with the model and the effort among its flags.
pub(super) fn asked(task: &impl Debug, model: &impl Debug, flags: &[String]) {
    let mut line = Line::new("run", "asked")
        .code(&format!("{task:?}"))
        .id("tool", &format!("{model:?}"));
    for pair in flags.windows(2) {
        if pair[0] == "--model" || pair[0] == "-m" {
            line = line.id("model", &pair[1]);
        } else if pair[0] == "--effort" {
            line = line.id("effort", &pair[1]);
        }
    }
    for (key, name) in [("model", "model="), ("effort", "model_reasoning_effort=")] {
        let set = flags.iter().find_map(|flag| flag.strip_prefix(name));
        if let Some(value) = set {
            line = line.id(key, value.trim_matches('"'));
        }
    }
    note(Level::Info, line);
}

/// Runs one, and writes how it ended and how long it took.
pub(crate) async fn timed<S: Debug>(
    tool: &'static str,
    kind: &'static str,
    run: impl Future<Output = S>,
) -> S {
    let began = Instant::now();
    let stage = run.await;
    let ms = u64::try_from(began.elapsed().as_millis()).unwrap_or(u64::MAX);
    ended(tool, kind, &format!("{stage:?}"), ms);
    stage
}

fn ended(tool: &'static str, kind: &'static str, stage: &str, ms: u64) {
    let level = match stage {
        "Done" | "Cancelled" | "Stopped" => Level::Info,
        _ => Level::Error,
    };
    let line = Line::new("run", "end")
        .code(stage)
        .word("tool", tool)
        .word("kind", kind);
    note(level, line.took(ms));
}

/// Reads what a child prints on stderr, apart, and keeps only that there was something and its kind.
pub(super) fn overhear(
    tool: &'static str,
    stderr: Option<impl AsyncRead + Unpin + Send + 'static>,
) {
    let Some(stderr) = stderr else { return };
    tokio::spawn(async move {
        let mut stderr = stderr;
        let mut bytes = Vec::new();
        let read = (&mut stderr).take(HEARD).read_to_end(&mut bytes).await;
        // What is past the limit is read and let go, so that the child is never left waiting.
        let rest = tokio::io::copy(&mut stderr, &mut tokio::io::sink()).await;
        if (read.is_err() || rest.is_err()) || !bytes.is_empty() {
            let kind = error_kind(&String::from_utf8_lossy(&bytes));
            let line = Line::new("run", "stderr").word("tool", tool);
            note(Level::Warn, line.word("kind", kind));
        }
    });
}

/// A tool call Vivarium refused: its name and no more.
pub(crate) fn refused(name: &str) {
    let line = Line::new("tool", "refused").code(name);
    note(Level::Warn, line);
}

/// Codex was chosen and is not there, so that Claude Code is asked instead.
pub(super) fn codex_away() {
    note(Level::Warn, Line::new("run", "codex-away"));
}

/// A turn with no tool that gave no answer: how it ended, and the kind of what was printed, never its words.
pub(super) fn turn_failed(stage: &impl Debug, tool: &impl Debug, task: &'static str, fault: Fault) {
    let mut line = Line::new("run", "turn-failed")
        .code(&format!("{stage:?}"))
        .id("tool", &format!("{tool:?}"))
        .word("task", task)
        .word("kind", fault.kind);
    if let Some(exit) = fault.exit {
        line = line.num("exit", exit);
    }
    note(Level::Error, line);
}

/// What a turn that failed is known by.
pub(super) struct Fault {
    pub(super) exit: Option<i32>,
    pub(super) kind: &'static str,
}

impl Default for Fault {
    fn default() -> Self {
        Self {
            exit: None,
            kind: "no-answer",
        }
    }
}

impl Fault {
    /// Of a process that ran: its exit code and the kind of what it printed.
    pub(super) fn of(exit: Option<i32>, printed: &str) -> Self {
        Self {
            exit,
            kind: error_kind(printed),
        }
    }
}

/// An assistant said an error in the middle of a run: its kind.
pub(super) fn agent_error(tool: &'static str, message: &str) {
    let line = Line::new("run", "agent-error").word("tool", tool);
    note(Level::Warn, line.word("kind", error_kind(message)));
}

/// A run was taken for lost, having printed nothing for so long, or was ended for lasting too long.
pub(crate) fn cut_off(why: &'static str, after: std::time::Duration) {
    let line = Line::new("run", why).num(
        "after-minutes",
        u32::try_from(after.as_secs() / 60).unwrap_or(u32::MAX),
    );
    note(Level::Error, line);
}

/// The tool chosen is not there, so that Claude Code does the task.
pub(super) fn claude_stands_in() {
    note(Level::Warn, Line::new("run", "claude-stands-in"));
}
