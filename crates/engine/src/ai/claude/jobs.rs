//! Tracks connection jobs so quitting can cancel and drain them on the blocking thread.

use std::sync::{Arc, Condvar, Mutex, OnceLock};

use tokio_util::sync::CancellationToken;

use super::Claude;
use crate::agent::Routing;
use crate::ai::Ran;
use crate::ai::catalogue::{ModelCatalogue, Shelves};
use crate::ai::codex::Codex;
use crate::engine::lock;
use crate::payload::{ClaudeStatus, CodexStatus, ReviewStage};
use crate::settings::Model;
use crate::settings::Task;

/// The place of the fill of a root among what can be stopped by itself.
const FILL: usize = 2;

#[derive(Default)]
pub(crate) struct Jobs {
    stop: CancellationToken,
    state: Mutex<Active>,
    drained: Condvar,
    pub(crate) claude: Claude,
    pub(in crate::ai) codex: Codex,
    models: Shelves,
    stood_in: OnceLock<Box<dyn Fn() + Send + Sync>>,
}

#[derive(Default)]
struct Active {
    count: usize,
    auth: [Option<CancellationToken>; 3],
}

struct Job {
    jobs: Arc<Jobs>,
    auth: Option<usize>,
    cancel: CancellationToken,
}

impl Jobs {
    /// Says who is told that an agent at work, whichever it is, has given a sign of life.
    pub(crate) fn tell_signs(&self, told: impl Fn() + Clone + Send + Sync + 'static) {
        self.claude.pulse.tell(told.clone());
        self.codex.pulse.tell(told);
    }

    /// Says who is told that Claude Code does a task the author started because Codex is away.
    pub(crate) fn tell_stand_in(&self, told: impl Fn() + Send + Sync + 'static) {
        let _ = self.stood_in.set(Box::new(told));
    }

    pub(crate) async fn run(self: &Arc<Self>, auth: Option<bool>) -> ClaudeStatus {
        let Some(job) = self.register(auth.map(|_| 0)) else {
            return ClaudeStatus::Error;
        };
        // A dropped IPC request must not drop a running child before it is reaped.
        tokio::spawn(async move {
            match auth {
                Some(sign_in) => job.jobs.claude.auth(sign_in, &job.cancel).await,
                None => job.jobs.claude.status(&job.cancel).await,
            }
        })
        .await
        .unwrap_or(ClaudeStatus::Error)
    }

    pub(crate) async fn run_codex(self: &Arc<Self>, login: bool) -> CodexStatus {
        let Some(job) = self.register(login.then_some(1)) else {
            return CodexStatus::Error;
        };
        tokio::spawn(async move {
            if login {
                job.jobs.codex.login(&job.cancel).await
            } else {
                job.jobs.codex.status(&job.cancel).await
            }
        })
        .await
        .unwrap_or(CodexStatus::Error)
    }

    /// The models each tool offers. A tool that is asked is waited for when the app quits.
    pub(crate) async fn model_catalogue(self: &Arc<Self>) -> ModelCatalogue {
        let Some(job) = self.register(None) else {
            return ModelCatalogue::default();
        };
        tokio::spawn(async move {
            let jobs = &job.jobs;
            jobs.models
                .read(&jobs.claude, &jobs.codex, &job.cancel)
                .await
        })
        .await
        .unwrap_or_default()
    }

    /// The lists the tools have already given: a launch reads them and never asks.
    pub(crate) fn known_models(&self) -> ModelCatalogue {
        self.models.known()
    }

    /// Has a tool's list asked again when it is next needed.
    pub(crate) fn forget_models(&self, tool: Model) {
        self.models.forget(tool);
    }

    /// One turn with no tool, which quitting stops and waits for; the fill of a root can also be stopped
    /// by itself, and there is one at a time.
    pub(crate) async fn one_turn<T>(
        self: &Arc<Self>,
        agent: Agent,
        asked: (String, &'static str),
    ) -> Result<T, crate::EngineError>
    where
        T: serde::de::DeserializeOwned + schemars::JsonSchema + Send + 'static,
    {
        let slot = (asked.1 == crate::ai::one_turn::ROOT_FILL).then_some(FILL);
        let job = self
            .register(slot)
            .ok_or_else(|| std::io::Error::other("Claude jobs are closing"))?;
        let stop = job.cancel.clone();
        // A dropped IPC request must not drop a running child before it is reaped.
        tokio::spawn(async move {
            let _job = job;
            crate::ai::one_turn::ask(agent, asked, stop).await
        })
        .await
        .map_err(std::io::Error::other)?
    }

    fn register(self: &Arc<Self>, auth: Option<usize>) -> Option<Job> {
        let mut active = lock(&self.state);
        if self.stop.is_cancelled() || auth.is_some_and(|index| active.auth[index].is_some()) {
            return None;
        }
        let cancel = self.stop.child_token();
        if let Some(index) = auth {
            active.auth[index] = Some(cancel.clone());
        }
        active.count += 1;
        Some(Job {
            jobs: self.clone(),
            auth,
            cancel,
        })
    }

    pub(crate) fn cancel_auth(&self, codex: bool) {
        self.cancel_slot(usize::from(codex));
    }

    /// Stops the fill of a root that is under way.
    pub(crate) fn cancel_fill(&self) {
        self.cancel_slot(FILL);
    }

    fn cancel_slot(&self, slot: usize) {
        if let Some(cancel) = &lock(&self.state).auth[slot] {
            cancel.cancel();
        }
    }

    /// Has the runs of a test start the `codex` found in `folder`.
    #[cfg(test)]
    pub(crate) fn codex_found_in(&self, folder: &std::path::Path) {
        self.codex.found_in(folder);
    }

    /// The same for Claude Code.
    #[cfg(test)]
    pub(crate) fn claude_found_in(&self, folder: &std::path::Path) {
        self.claude.found_in(folder);
    }

    /// Tells the runs where the app keeps its cache, for the files their fixed layer waits in.
    pub(crate) fn use_cache(&self, folder: std::path::PathBuf) {
        self.claude.use_cache(folder);
    }

    pub(crate) fn stopping(&self) -> bool {
        self.stop.is_cancelled()
    }

    pub(crate) fn stop(&self) {
        self.stop.cancel();
    }

    pub(crate) fn wait(&self) {
        drop(
            self.drained
                .wait_while(lock(&self.state), |active| active.count > 0),
        );
        // The conversations' processes end with the app, whatever they are doing.
        self.claude.sessions.shutdown();
    }

    /// Ends the live process of a conversation the author closed.
    pub(crate) fn close_chat(&self, work: &str, conversation: &str) {
        self.claude.sessions.close(work, conversation);
    }

    /// What the engine does when a conversation's process ends because nobody wrote in it.
    pub(crate) fn when_chat_idle(&self, then: super::live::IdleEnd) {
        self.claude.sessions.when_idle(then);
    }

    /// The conversations, as work and conversation, whose live process is there.
    pub(crate) fn live_chats(&self) -> Vec<(String, String)> {
        self.claude.sessions.live()
    }

    /// Ends every live process that is not of this work, or every one when there is no work.
    pub(crate) fn close_chats_except(&self, work: Option<&str>) {
        match work {
            Some(work) => self.claude.sessions.close_other_than(work),
            None => self.claude.sessions.close_all(),
        }
    }
}

impl Drop for Job {
    fn drop(&mut self) {
        let mut active = lock(&self.jobs.state);
        if let Some(index) = self.auth {
            active.auth[index] = None;
        }
        active.count -= 1;
        self.jobs.drained.notify_all();
    }
}

/// The model that does a run, and the jobs it is started from.
pub(crate) struct Agent {
    jobs: Arc<Jobs>,
    model: Model,
    routing: Routing,
    ran: Ran,
    note: Option<Note>,
}

/// What writes down that a task ended, with how it ended and who did it.
pub(crate) type Note = Arc<dyn Fn(ReviewStage, &Ran) + Send + Sync>;

impl Agent {
    pub(crate) fn new(jobs: Arc<Jobs>, model: Model) -> Self {
        Self {
            jobs,
            model,
            routing: Routing::default(),
            ran: Ran::chosen(model),
            note: None,
        }
    }

    /// The same run with the routes of the layers on disk instead of the defaults.
    pub(crate) fn routed(mut self, routing: Routing) -> Self {
        self.routing = routing;
        self
    }

    /// The same run with a model of its own for one task.
    pub(crate) fn naming(mut self, task: Task, name: Option<&str>) -> Self {
        self.routing = self.routing.naming(task, name);
        self
    }

    /// The flags a task of this task launches its model with: the model, the effort and the fallback
    /// the settings ask for. Every launch asks here.
    pub(crate) fn tuning(&self, task: Task) -> Vec<String> {
        self.tuning_for(task, self.model)
    }

    /// The same flags for a run that goes to the other model than the one chosen, as a check does when
    /// the one chosen is not there.
    pub(crate) fn tuning_for(&self, task: Task, model: Model) -> Vec<String> {
        let name = self.routing.route(task).model_of(model);
        let known = self.jobs.known_models();
        let flags = self
            .routing
            .arguments(task, model, known.admitted(model, name));
        crate::ai::record::asked(&task, &model, &flags);
        flags
    }

    /// The same run, written down with `note` when it ends.
    pub(crate) fn noting(mut self, note: Note) -> Self {
        self.note = Some(note);
        self
    }

    /// Writes down that the run ended at `stage`.
    pub(crate) fn note(&self, stage: ReviewStage) {
        if let Some(note) = &self.note {
            note(stage, &self.ran);
        }
    }

    /// Who does the run, known once it starts.
    pub(crate) fn ran(&self) -> Ran {
        self.ran.clone()
    }

    /// The tool that does a task of the team: the one chosen when it is there, Claude Code while Codex is
    /// away, as Settings shows it. `told` when the author started it and is to know that Claude does it.
    pub(in crate::ai) async fn settle(
        &self,
        stop: &CancellationToken,
        told: bool,
    ) -> Result<Model, ReviewStage> {
        let Some(codex) = self.codex() else {
            return Ok(Model::Claude);
        };
        match codex.status(stop).await {
            CodexStatus::Connected => Ok(Model::Codex),
            CodexStatus::Error => Err(ReviewStage::Error),
            CodexStatus::Missing | CodexStatus::SignedOut | CodexStatus::Expired => {
                self.ran.by(Model::Claude);
                crate::ai::record::claude_stands_in();
                if told {
                    self.tell_stood_in(stop).await;
                }
                Ok(Model::Claude)
            }
        }
    }

    async fn tell_stood_in(&self, stop: &CancellationToken) {
        let there = matches!(
            self.jobs.claude.status(stop).await,
            ClaudeStatus::Connected { .. }
        );
        if there && let Some(told) = self.jobs.stood_in.get() {
            told();
        }
    }

    pub(crate) fn jobs(&self) -> &Jobs {
        &self.jobs
    }

    pub(crate) fn model(&self) -> Model {
        self.model
    }

    /// The Codex to run with, when the model is Codex.
    pub(in crate::ai) fn codex(&self) -> Option<&Codex> {
        match self.model {
            Model::Codex => Some(&self.jobs.codex),
            Model::Claude => None,
        }
    }

    /// Whether something on this Mac can do the run: the Codex chosen for it, or Claude Code, which also
    /// does it while that Codex is away. Asked before anything is worked out for the run.
    pub(in crate::ai) async fn installed(&self, stop: &CancellationToken) -> bool {
        if let Some(codex) = self.codex() {
            if codex.installed(stop).await {
                return true;
            }
            crate::ai::record::codex_away();
        }
        self.jobs.claude.installed(stop).await
    }

    /// The Claude Code to run with, when the model is Claude.
    pub(crate) fn claude(&self) -> Option<&Claude> {
        match self.model {
            Model::Claude => Some(&self.jobs.claude),
            Model::Codex => None,
        }
    }
}
