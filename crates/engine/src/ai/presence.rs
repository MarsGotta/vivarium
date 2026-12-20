//! An editorial run that reads some scenes and proposes who is present in them when no name says so
//! (a character only a pronoun refers to). It runs on the fast model of its task. Its only mutation
//! tool queues each proposal, with the quote that supports it, for the author to accept or dismiss.
use std::io;
use std::sync::{Arc, atomic::Ordering, mpsc::Sender};

use schemars::JsonSchema;
use serde::Deserialize;
use tokio_util::sync::CancellationToken;

use super::{Vivarium, claude, codex, review};
use crate::payload::{CodexStatus, ReviewStage};
use crate::settings::Task;
use crate::{error::EngineError, store};

/// What `propose_presence` takes: one character in one scene, and the words of the scene that show it.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct Presence {
    /// The part's branch identifier, as list_scenes gives it.
    pub(crate) branch: String,
    /// The scene's place in the part, from 0, as list_scenes gives it.
    pub(crate) scene: u32,
    /// The character's root id, as list_roots gives it.
    pub(crate) root: String,
    /// An exact quote from that scene's saved text that shows the character is there (for example
    /// «ella le sujetó la mano»). A quote that is not in the scene is refused.
    pub(crate) evidence: String,
}

/// What a proposal came to: kept for the author, or dropped because the names already say it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Outcome {
    Queued,
    Covered,
    Dismissed,
}

pub(crate) type Writer = Box<dyn Fn(Presence) -> Result<Outcome, EngineError> + Send + Sync>;

pub(crate) struct Run {
    /// The parts the run may read.
    pub(crate) branches: Vec<String>,
    /// What the run is asked, written by the engine with the scenes and the characters in it.
    pub(crate) prompt: String,
    pub(crate) write: Writer,
    pub(crate) audit: Arc<store::ReviewIntegrity>,
    pub(crate) result: Sender<ReviewStage>,
}

pub(super) struct Scope {
    pub(super) branches: Vec<String>,
    pub(super) stop: CancellationToken,
    pub(super) write: Writer,
}

pub(crate) fn start(
    vivarium: Vivarium,
    agent: claude::Agent,
    Run {
        branches,
        prompt,
        write,
        audit,
        result,
    }: Run,
) -> io::Result<review::AgentRun> {
    let stop = CancellationToken::new();
    let scope = Arc::new(Scope {
        branches,
        stop: stop.clone(),
        write,
    });
    review::spawn("vivarium-presence", stop, move |running, runtime| {
        let stage = runtime.block_on(run(vivarium, &agent, &scope, &prompt, &audit));
        running.store(false, Ordering::Release);
        let _ = result.send(stage);
    })
}

async fn run(
    vivarium: Vivarium,
    agent: &claude::Agent,
    scope: &Arc<Scope>,
    prompt: &str,
    audit: &Arc<store::ReviewIntegrity>,
) -> ReviewStage {
    if audit.check(&scope.stop).is_err() {
        return ReviewStage::IntegrityError;
    }
    let Some(server) = vivarium.for_presence(scope.clone()).and_then(super::start) else {
        return ReviewStage::McpUnavailable;
    };
    if let Some(codex) = agent.codex() {
        let tuning = agent.tuning(Task::Presence);
        return with_codex(codex, server, (prompt, &tuning), scope, audit).await;
    }
    let Some(claude) = agent.claude() else {
        return ReviewStage::Error;
    };
    let tuning = agent.tuning(Task::Presence);
    review::audited_run(
        server,
        (claude, &tuning),
        None,
        prompt,
        &scope.stop,
        audit,
        &|_| {},
        true,
    )
    .await
}

/// The same run with Codex, with the flags of its task.
async fn with_codex(
    codex: &codex::Codex,
    server: super::Running,
    (prompt, tuning): (&str, &[String]),
    scope: &Arc<Scope>,
    audit: &Arc<store::ReviewIntegrity>,
) -> ReviewStage {
    match codex.status(&scope.stop).await {
        CodexStatus::Connected => {}
        CodexStatus::Missing => return ReviewStage::Missing,
        CodexStatus::Error => return ReviewStage::Error,
        CodexStatus::SignedOut | CodexStatus::Expired => return ReviewStage::SignedOut,
    }
    let stage = {
        let run = codex.check(
            server.address,
            &server.token,
            prompt,
            (tuning, None),
            &scope.stop,
        );
        tokio::pin!(run);
        tokio::select! {
            biased;
            result = review::monitor(audit, &server.stop, &scope.stop) => {
                scope.stop.cancel();
                run.await;
                result
            }
            stage = &mut run => stage,
        }
    };
    scope.stop.cancel();
    drop(server);
    if audit.check(&CancellationToken::new()).is_err() {
        return ReviewStage::IntegrityError;
    }
    stage
}

/// The server as a presence check sees it, for the tests of what the check may read and propose.
#[cfg(test)]
pub(crate) fn checking(
    vivarium: Vivarium,
    branches: Vec<String>,
    write: Writer,
) -> Option<Vivarium> {
    vivarium.for_presence(Arc::new(Scope {
        branches,
        stop: CancellationToken::new(),
        write,
    }))
}
