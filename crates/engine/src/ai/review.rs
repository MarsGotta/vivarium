//! A review owns its worker, MCP server and integrity check.

mod discussion;
mod scope;
pub(crate) use discussion::{Answer, Discussion};
pub(crate) use scope::Scope;

use std::io;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Sender;
use std::sync::{Arc, Condvar, Mutex};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use tokio_util::sync::CancellationToken;

use super::claude::ResetAt;
use super::{Ran, Vivarium, claude, context};
use crate::comments::{CommentRange, Place};
use crate::engine::EngineEvent;
use crate::kit::ReviewCriterion;
use crate::payload::{
    ClaudeStatus, CodexStatus, ConsistencyProvider, ReviewProgress, ReviewStage, SameModelReason,
};
use crate::second_reading::SecondReadingTrigger;
use crate::settings::Model;
use crate::settings::Task;
use crate::store::ReviewIntegrity;

/// The longest a run lasts, whatever it says it is doing. A silent one ends sooner, where it is read.
const LONGEST: Duration = Duration::from_secs(3600);

/// Rings each time an editorial run's thread ends, for what waits until no run is active.
static ENDED: (Mutex<u64>, Condvar) = (Mutex::new(0), Condvar::new());

/// Waits until a run ends, or `at_most` passes: whoever waits checks again either way.
pub(crate) fn wait_for_a_run_to_end(at_most: Duration) {
    let ended = crate::engine::lock(&ENDED.0);
    drop(ENDED.1.wait_timeout(ended, at_most));
}

fn ring() {
    *crate::engine::lock(&ENDED.0) += 1;
    ENDED.1.notify_all();
}
const AUDIT_INTERVAL: Duration = Duration::from_millis(250);

pub(crate) struct AgentRun {
    cancel: CancellationToken,
    thread: Option<JoinHandle<()>>,
    active: Arc<AtomicBool>,
}

impl AgentRun {
    pub(crate) fn active(&self) -> bool {
        self.active.load(Ordering::Acquire)
    }

    /// A run that is in progress and asks nothing of anyone, for the tests of what makes way for what.
    #[cfg(test)]
    pub(crate) fn in_progress_for_test() -> Self {
        Self {
            cancel: CancellationToken::new(),
            thread: None,
            active: Arc::new(AtomicBool::new(true)),
        }
    }
}

impl Drop for AgentRun {
    fn drop(&mut self) {
        self.cancel.cancel();
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

/// The passage the author chose to have read.
#[derive(Clone)]
pub(crate) struct Selected {
    pub(crate) place: Place,
    pub(crate) ranges: Vec<CommentRange>,
}

#[derive(Clone)]
pub(crate) struct ReviewTarget {
    pub(crate) consistency: bool,
    pub(crate) work_id: String,
    pub(crate) branch_id: String,
    pub(crate) selection: Option<Selected>,
    pub(crate) lenses: Vec<ReviewCriterion>,
    pub(crate) discussion: Option<Arc<Discussion>>,
    /// A run that carries on from one that stopped keeps no second comment on a quote already
    /// commented, so what the first run made is not made twice.
    pub(crate) skip_commented: bool,
    /// The run is the copy-editing pass: only its lens, as norm comments.
    pub(crate) copyedit: bool,
    /// Which of the kit's readings the run is, when the author asked for one.
    pub(crate) reading: Option<String>,
    /// Passages the fixed norm check already reports, which the copy-editing pass leaves alone.
    pub(crate) avoid: Vec<String>,
    /// The run is the independent second reading: what the app does when it ends.
    pub(crate) second_reading: Option<SecondReading>,
    /// What writes the run's entry in the agent's journal once it ends.
    pub(crate) journal: Option<RunJournal>,
    /// Who else follows the run besides the window: a paired phone that asked for it.
    pub(crate) watch: Option<RunWatch>,
}

/// Told every report of a run.
pub(crate) type RunWatch = Arc<dyn Fn(&ReviewProgress) + Send + Sync>;

/// Writes a run's journal entry, with the stage it ended in and the comments it left.
pub(crate) type RunJournal = Arc<dyn Fn(ReviewStage, u32, &Ran) + Send + Sync>;

/// How one of the readings of a second reading ended.
pub(crate) struct ReadingEnd {
    pub(crate) stage: ReviewStage,
    /// The comments that say what it found.
    pub(crate) found: Vec<String>,
    /// When the usage limit that stopped it is lifted, in seconds since 1970, when the model said.
    pub(crate) reset_at: Option<u64>,
}

/// What the app does when one of the readings of a second reading ends.
pub(crate) type SecondReadingDone = Arc<dyn Fn(ReadingEnd) + Send + Sync>;

#[derive(Clone)]
pub(crate) struct SecondReading {
    pub(crate) trigger: SecondReadingTrigger,
    pub(crate) done: SecondReadingDone,
}

/// One run after another on the text they all took at the start: each has its own agent and target, and the
/// next begins only when the one before ended well. The author sees them as one thing at work.
pub(crate) fn start(
    server: Vivarium,
    events: Sender<EngineEvent>,
    runs: Vec<(claude::Agent, ReviewTarget)>,
    audit: Arc<ReviewIntegrity>,
) -> io::Result<AgentRun> {
    let stop = CancellationToken::new();
    spawn("vivarium-review", stop.clone(), move |running, runtime| {
        // Worked out on the run's own thread, before it starts, so a long work never holds the author up.
        let layer = crate::agent::fixed_layer(server.directory());
        let last = runs.len().saturating_sub(1);
        for (at, (agent, target)) in runs.into_iter().enumerate() {
            let session = Session {
                layer: layer.clone(),
                server: server.clone(),
                agent,
                events: events.clone(),
                target,
                audit: audit.clone(),
                stop: stop.clone(),
                reset: ResetAt::default(),
            };
            let (scope, stage, route) = runtime.block_on(session.run());
            let over = at == last || stage != ReviewStage::Done;
            if over {
                running.store(false, Ordering::Release);
            }
            session.end(&scope, stage, route);
            if over {
                break;
            }
        }
    })
}

pub(super) fn spawn(
    name: &str,
    cancel: CancellationToken,
    job: impl FnOnce(Arc<AtomicBool>, tokio::runtime::Runtime) + Send + 'static,
) -> io::Result<AgentRun> {
    let active = Arc::new(AtomicBool::new(true));
    let running = active.clone();
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;
    let thread = thread::Builder::new()
        .name(name.to_owned())
        .spawn(move || {
            job(running, runtime);
            ring();
        })?;
    Ok(AgentRun {
        cancel,
        thread: Some(thread),
        active,
    })
}

#[derive(Clone, Copy, Default)]
struct Route {
    provider: Option<ConsistencyProvider>,
    fallback: bool,
    reason: Option<SameModelReason>,
}

impl Route {
    const fn new(provider: ConsistencyProvider, fallback: bool) -> Self {
        Self {
            provider: Some(provider),
            fallback,
            reason: None,
        }
    }

    const fn model(self) -> Model {
        match self.provider {
            Some(ConsistencyProvider::Codex) => Model::Codex,
            _ => Model::Claude,
        }
    }

    const fn because(mut self, reason: SameModelReason) -> Self {
        self.reason = Some(reason);
        self
    }
}

struct Session {
    /// The fixed layer every run of the team gets: identity, the author, the work and the memories.
    layer: Option<String>,
    server: Vivarium,
    agent: claude::Agent,
    events: Sender<EngineEvent>,
    target: ReviewTarget,
    audit: Arc<ReviewIntegrity>,
    stop: CancellationToken,
    reset: ResetAt,
}

impl Session {
    fn scope(&self) -> Arc<Scope> {
        Arc::new(Scope::new(self.target.clone(), self.stop.child_token()))
    }

    fn report(&self, scope: &Scope, stage: ReviewStage, route: Route) {
        let (lens, comments_by_lens) = scope.progress();
        let progress = ReviewProgress {
            work_id: self.target.work_id.clone(),
            branch_id: scope.branch.clone(),
            stage,
            comment_id: scope
                .discussion
                .as_ref()
                .map(|thread| thread.comment.id.clone()),
            lens,
            comments_by_lens,
            reading: self.target.reading.clone(),
            provider: route.provider,
            fallback: route.fallback,
            second_reading: self.target.second_reading.is_some(),
            same_model_reason: route.reason,
            reset_at: self.lifted_at(stage, route),
        };
        if let Some(watch) = &self.target.watch {
            watch(&progress);
        }
        let _ = self.events.send(EngineEvent::ReviewProgress(progress));
    }

    /// When the usage limit that stopped the run is lifted: only Claude Code says it.
    fn lifted_at(&self, stage: ReviewStage, route: Route) -> Option<u64> {
        (stage == ReviewStage::UsageLimit && route.provider != Some(ConsistencyProvider::Codex))
            .then(|| self.reset.get())
            .flatten()
    }

    /// The history says the reading ended before the window is told, so that what it reads is complete.
    fn end(&self, scope: &Arc<Scope>, stage: ReviewStage, route: Route) {
        let comments = scope.progress().1.iter().sum();
        if let Some(reading) = &self.target.second_reading {
            (reading.done)(ReadingEnd {
                stage,
                found: scope.all_found(),
                reset_at: self.lifted_at(stage, route),
            });
        }
        if let Some(journal) = &self.target.journal {
            journal(stage, comments, &self.agent.ran());
        }
        self.report(scope, stage, route);
    }

    async fn run(&self) -> (Arc<Scope>, ReviewStage, Route) {
        let codex_chosen = self.agent.model() == Model::Codex;
        if self.target.second_reading.is_some() {
            return self.only_with(codex_chosen).await;
        }
        match (self.target.consistency, codex_chosen) {
            (false, false) => {
                self.attempt(Route::new(ConsistencyProvider::Claude, false))
                    .await
            }
            (false, true) => self.review_with_codex().await,
            (true, false) => self.claude_only().await,
            (true, true) => self.consistency_with_codex().await,
        }
    }

    /// The second reading is made by the model it was asked of, or not at all: with another one it would not be the pair of
    /// eyes the author was told of.
    async fn only_with(&self, codex_chosen: bool) -> (Arc<Scope>, ReviewStage, Route) {
        if !codex_chosen {
            return self
                .attempt(Route::new(ConsistencyProvider::Claude, false))
                .await;
        }
        let route = Route::new(ConsistencyProvider::Codex, false);
        let away = match self.agent.jobs().codex.status(&self.stop).await {
            CodexStatus::Connected => return self.attempt(route).await,
            _ if self.stop.is_cancelled() => ReviewStage::Cancelled,
            CodexStatus::Missing => ReviewStage::Missing,
            CodexStatus::SignedOut | CodexStatus::Expired => ReviewStage::SignedOut,
            CodexStatus::Error => ReviewStage::Error,
        };
        (self.scope(), away, route)
    }

    /// The consistency check, when the author chose Codex for it.
    async fn consistency_with_codex(&self) -> (Arc<Scope>, ReviewStage, Route) {
        let codex = self.agent.jobs().codex.status(&self.stop).await;
        if codex == CodexStatus::Connected {
            let first = self
                .attempt(Route::new(ConsistencyProvider::Codex, false))
                .await;
            if matches!(
                first.1,
                ReviewStage::Done | ReviewStage::Cancelled | ReviewStage::IntegrityError
            ) {
                return first;
            }
            if self.claude_connected().await {
                let reason = if first.1 == ReviewStage::SignedOut {
                    SameModelReason::CodexExpired
                } else {
                    SameModelReason::CodexFailed
                };
                return self
                    .attempt(Route::new(ConsistencyProvider::Claude, true).because(reason))
                    .await;
            }
            return first;
        }
        if self.claude_connected().await {
            let reason = if codex == CodexStatus::Expired {
                SameModelReason::CodexExpired
            } else {
                SameModelReason::CodexOff
            };
            return self
                .attempt(
                    Route::new(ConsistencyProvider::Claude, codex == CodexStatus::Error)
                        .because(reason),
                )
                .await;
        }
        let stage = if self.stop.is_cancelled() {
            ReviewStage::Cancelled
        } else {
            ReviewStage::Missing
        };
        (self.scope(), stage, Route::default())
    }

    /// A review or a discussion saved for Codex. Settings shows Claude for the task while Codex is
    /// not connected, so the run goes with Claude then, and says so once.
    async fn review_with_codex(&self) -> (Arc<Scope>, ReviewStage, Route) {
        let codex = self.agent.jobs().codex.status(&self.stop).await;
        if codex == CodexStatus::Connected {
            return self
                .attempt(Route::new(ConsistencyProvider::Codex, false))
                .await;
        }
        let reason = if codex == CodexStatus::Expired {
            SameModelReason::CodexExpired
        } else {
            SameModelReason::CodexOff
        };
        self.attempt(Route::new(ConsistencyProvider::Claude, true).because(reason))
            .await
    }

    /// The consistency check, when the author chose Claude for it.
    async fn claude_only(&self) -> (Arc<Scope>, ReviewStage, Route) {
        if self.claude_connected().await {
            return self
                .attempt(
                    Route::new(ConsistencyProvider::Claude, false).because(SameModelReason::Chosen),
                )
                .await;
        }
        let stage = if self.stop.is_cancelled() {
            ReviewStage::Cancelled
        } else {
            ReviewStage::Missing
        };
        (self.scope(), stage, Route::default())
    }

    async fn claude_connected(&self) -> bool {
        matches!(
            self.agent.jobs().claude.status(&self.stop).await,
            ClaudeStatus::Connected { .. }
        )
    }

    async fn attempt(&self, route: Route) -> (Arc<Scope>, ReviewStage, Route) {
        let scope = self.scope();
        scope.read_by(route.model());
        self.agent.ran().by(route.model());
        let stage = self.audited(&scope, route).await;
        (scope, stage, route)
    }

    async fn audited(&self, scope: &Arc<Scope>, route: Route) -> ReviewStage {
        if scope.stop.is_cancelled() {
            return ReviewStage::Cancelled;
        }
        if self.audit.check(&scope.stop).is_err() {
            return interrupted_baseline(&scope.stop);
        }
        let Some(tools) = self.server.clone().for_review(scope.clone()) else {
            return ReviewStage::McpUnavailable;
        };
        let prompt = scope.prompt(&briefed(&tools, scope));
        let Some(server) = super::start(tools) else {
            return ReviewStage::McpUnavailable;
        };
        let stage = self.watch(scope, &server, (&prompt, route)).await;
        drop(server);
        self.finish(scope, stage)
    }

    async fn watch(
        &self,
        scope: &Scope,
        server: &super::Running,
        asked: (&str, Route),
    ) -> ReviewStage {
        let request = self.request(scope, server, asked);
        tokio::pin!(request);
        tokio::select! {
            biased;
            result = monitor(&self.audit, &server.stop, &scope.stop) => {
                scope.stop.cancel();
                request.await;
                result
            }
            stage = &mut request => stage,
        }
    }

    async fn request(
        &self,
        scope: &Scope,
        server: &super::Running,
        (prompt, route): (&str, Route),
    ) -> ReviewStage {
        let task = if self.target.consistency {
            Task::Consistency
        } else {
            Task::Review
        };
        let layer = self.layer.as_deref();
        if route.provider == Some(ConsistencyProvider::Codex) {
            scope.ready();
            self.report(scope, ReviewStage::ReadingBranch, route);
            let tuning = self.agent.tuning_for(task, Model::Codex);
            return self
                .agent
                .jobs()
                .codex
                .check(
                    server.address,
                    &server.token,
                    prompt,
                    (&tuning, layer),
                    &scope.stop,
                )
                .await;
        }
        let tuning = self.agent.tuning_for(task, Model::Claude);
        self.agent
            .jobs()
            .claude
            .run_editorial(
                server,
                prompt,
                &scope.stop,
                |stage| {
                    if stage == ReviewStage::ReadingBranch {
                        scope.ready();
                    }
                    self.report(scope, stage, route);
                },
                false,
                (&self.reset, &self.agent.ran()),
                (&tuning, layer),
            )
            .await
    }

    fn finish(&self, scope: &Scope, stage: ReviewStage) -> ReviewStage {
        if self.audit.check(&CancellationToken::new()).is_err() {
            return ReviewStage::IntegrityError;
        }
        let stage = scope.outcome(stage, self.stop.is_cancelled());
        if stage == ReviewStage::Done
            && scope
                .discussion
                .as_ref()
                .is_some_and(|thread| !thread.finish(scope.model()))
        {
            return ReviewStage::McpUnavailable;
        }
        if self.target.consistency
            && stage == ReviewStage::Done
            && !super::tools::keep_consistency(&self.server, scope)
        {
            return ReviewStage::Error;
        }
        stage
    }
}

/// The work's material for the message of a run, given to its tools as read. A discussion starts
/// with what a review does.
fn briefed(tools: &Vivarium, scope: &Scope) -> String {
    let briefing = context::gather(tools, &scope.branch, Some("review"));
    tools.give(briefing.receipts());
    if briefing.whole_part {
        scope.read_whole();
    }
    briefing.whole()
}

/// One editorial run that asks for proposals, with the model of `agent`: the flags of its task, the
/// fixed layer when it has one, and the same stop, integrity check and stages whichever model does it.
pub(super) async fn audited_run(
    server: super::Running,
    (agent, task): (&claude::Agent, Task),
    (layer, prompt): (Option<&str>, &str),
    stop: &CancellationToken,
    audit: &Arc<ReviewIntegrity>,
) -> ReviewStage {
    let stage = {
        let run = proposing_run(&server, (agent, task), (layer, prompt), stop);
        tokio::pin!(run);
        tokio::select! {
            biased;
            result = monitor(audit, &server.stop, stop) => {
                stop.cancel();
                run.await;
                result
            }
            stage = &mut run => stage,
        }
    };
    stop.cancel();
    drop(server);
    let stage = if audit.check(&CancellationToken::new()).is_err() {
        ReviewStage::IntegrityError
    } else {
        stage
    };
    agent.note(stage);
    stage
}

/// Codex's run when it is the model chosen and is connected; otherwise Claude Code's, which says why it
/// did not start. A Codex that is away leaves its tasks to Claude, as Settings shows it, and the author is
/// told when she started the task: the run of her preferences starts by itself.
async fn proposing_run(
    server: &super::Running,
    (agent, task): (&claude::Agent, Task),
    (layer, prompt): (Option<&str>, &str),
    stop: &CancellationToken,
) -> ReviewStage {
    let tool = match agent.settle(stop, task != Task::Light).await {
        Ok(tool) => tool,
        Err(stage) => return stage,
    };
    let tuning = agent.tuning_for(task, tool);
    if tool == Model::Codex {
        return agent
            .jobs()
            .codex
            .check(
                server.address,
                &server.token,
                prompt,
                (&tuning, layer),
                stop,
            )
            .await;
    }
    let (reset, ran) = (ResetAt::default(), agent.ran());
    agent
        .jobs()
        .claude
        .run_editorial(
            server,
            prompt,
            stop,
            |_| {},
            true,
            (&reset, &ran),
            (&tuning, layer),
        )
        .await
}

fn interrupted_baseline(stop: &CancellationToken) -> ReviewStage {
    if stop.is_cancelled() {
        ReviewStage::Cancelled
    } else {
        ReviewStage::IntegrityError
    }
}

pub(super) async fn monitor(
    audit: &Arc<ReviewIntegrity>,
    server: &CancellationToken,
    stop: &CancellationToken,
) -> ReviewStage {
    let check = async {
        loop {
            tokio::time::sleep(AUDIT_INTERVAL).await;
            let audit = audit.clone();
            let cancel = stop.clone();
            if !tokio::task::spawn_blocking(move || audit.check_changes(&cancel))
                .await
                .is_ok_and(|result| result.is_ok())
            {
                return interrupted_baseline(stop);
            }
        }
    };
    tokio::select! {
        stage = check => stage,
        () = server.cancelled() => ReviewStage::McpUnavailable,
        () = tokio::time::sleep(LONGEST) => {
            super::record::cut_off("over-the-cap", LONGEST);
            ReviewStage::Error
        }
    }
}
