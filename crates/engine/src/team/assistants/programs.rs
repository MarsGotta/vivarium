//! Tracks connection jobs so quitting can cancel and drain them on the blocking thread.

use std::collections::BTreeMap;
use std::sync::{Arc, Condvar, Mutex, OnceLock};

use tokio_util::sync::CancellationToken;

use crate::base::assistants::{ClaudeStatus, CodexStatus, Connected, Model};
use crate::base::error::EngineError;
use crate::base::locks::lock;
use crate::team::assistants::catalogue::{ModelCatalogue, Shelves};
use crate::team::assistants::choice::Assistant;
use crate::team::assistants::claude::{self, Claude};
use crate::team::assistants::codex::Codex;
use crate::team::assistants::one_turn::{self, OneTurn};

#[derive(Default)]
pub(crate) struct Programs {
    stop: CancellationToken,
    state: Mutex<Active>,
    drained: Condvar,
    pub(super) claude: Claude,
    pub(super) codex: Codex,
    models: Shelves,
    pub(super) stood_in: OnceLock<Box<dyn Fn() + Send + Sync>>,
}

#[derive(Default)]
struct Active {
    count: usize,
    /// What stops the sign-in under way with each tool: there is one at a time.
    signing_in: BTreeMap<Model, CancellationToken>,
    /// Stops the turns about new trees that this Mac asks for; a phone's are not among them.
    tree: Option<CancellationToken>,
}

struct Job {
    programs: Arc<Programs>,
    signing_in: Option<Model>,
    cancel: CancellationToken,
}

impl Programs {
    /// Says who is told that an assistant at work, whichever it is, has given a sign of life.
    pub(crate) fn tell_signs(&self, told: impl Fn() + Clone + Send + Sync + 'static) {
        self.claude.pulse.tell(told.clone());
        self.codex.pulse.tell(told);
    }

    /// Says who is told that Claude Code does a task the author started because Codex is away.
    pub(crate) fn tell_stand_in(&self, told: impl Fn() + Send + Sync + 'static) {
        let _ = self.stood_in.set(Box::new(told));
    }

    pub(crate) async fn run(self: &Arc<Self>, auth: Option<bool>) -> ClaudeStatus {
        let Some(job) = self.register(auth.map(|_| Model::Claude)) else {
            return ClaudeStatus::Error;
        };
        // A dropped IPC request must not drop a running child before it is reaped.
        tokio::spawn(async move {
            match auth {
                Some(sign_in) => job.programs.claude.auth(sign_in, &job.cancel).await,
                None => job.programs.claude.status(&job.cancel).await,
            }
        })
        .await
        .unwrap_or(ClaudeStatus::Error)
    }

    pub(crate) async fn run_codex(self: &Arc<Self>, login: bool) -> CodexStatus {
        let Some(job) = self.register(login.then_some(Model::Codex)) else {
            return CodexStatus::Error;
        };
        tokio::spawn(async move {
            if login {
                job.programs.codex.login(&job.cancel).await
            } else {
                job.programs.codex.status(&job.cancel).await
            }
        })
        .await
        .unwrap_or(CodexStatus::Error)
    }

    /// Which of the two can answer: what each said last, and both asked at once when both have to be.
    pub(crate) async fn connected(self: &Arc<Self>) -> Connected {
        let (claude, codex) = tokio::join!(self.claude_connected(), self.codex_connected());
        Connected { claude, codex }
    }

    async fn claude_connected(self: &Arc<Self>) -> bool {
        match self.claude.known.get() {
            Some(known) => known,
            None => matches!(self.run(None).await, ClaudeStatus::Connected { .. }),
        }
    }

    pub(crate) async fn codex_connected(self: &Arc<Self>) -> bool {
        match self.codex.known.get() {
            Some(known) => known,
            None => self.run_codex(false).await == CodexStatus::Connected,
        }
    }

    /// A turn failed, and being signed out may be why: who is connected is asked again when next needed.
    pub(crate) fn forget_connected(&self) {
        self.claude.known.forget();
        self.codex.known.forget();
    }

    /// The models each tool offers. A tool that is asked is waited for when the app quits.
    pub(crate) async fn model_catalogue(self: &Arc<Self>) -> ModelCatalogue {
        let Some(job) = self.register(None) else {
            return ModelCatalogue::default();
        };
        tokio::spawn(async move {
            let programs = &job.programs;
            programs
                .models
                .read(&programs.claude, &programs.codex, &job.cancel)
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

    /// What stops something that quitting stops too.
    pub(crate) fn child_stop(&self) -> CancellationToken {
        self.stop.child_token()
    }

    /// One turn with no tool, which quitting stops and waits for; the fill of a root can also be stopped
    /// by itself. So can this Mac's turns about a new tree.
    pub(crate) async fn one_turn<T>(
        self: &Arc<Self>,
        assistant: Assistant,
        asked: (String, OneTurn),
    ) -> Result<T, EngineError>
    where
        T: serde::de::DeserializeOwned + schemars::JsonSchema + Send + 'static,
    {
        let job = self
            .register(None)
            .ok_or_else(|| std::io::Error::other("Claude jobs are closing"))?;
        let stop = match &asked.1 {
            OneTurn::RootFill(stop) => stop.clone(),
            OneTurn::TreeReply => {
                let tree = &mut lock(&self.state).tree;
                tree.get_or_insert_with(|| self.child_stop()).clone()
            }
            OneTurn::PhoneTreeReply => job.cancel.clone(),
        };
        // A dropped IPC request must not drop a running child before it is reaped.
        tokio::spawn(async move {
            let _job = job;
            one_turn::ask(assistant, asked, stop).await
        })
        .await
        .map_err(std::io::Error::other)?
    }

    fn register(self: &Arc<Self>, signing_in: Option<Model>) -> Option<Job> {
        let mut active = lock(&self.state);
        let taken = signing_in.is_some_and(|tool| active.signing_in.contains_key(&tool));
        if self.stop.is_cancelled() || taken {
            return None;
        }
        let cancel = self.stop.child_token();
        if let Some(tool) = signing_in {
            active.signing_in.insert(tool, cancel.clone());
        }
        active.count += 1;
        Some(Job {
            programs: self.clone(),
            signing_in,
            cancel,
        })
    }

    pub(crate) fn cancel_auth(&self, codex: bool) {
        let tool = if codex { Model::Codex } else { Model::Claude };
        if let Some(cancel) = lock(&self.state).signing_in.get(&tool) {
            cancel.cancel();
        }
    }

    /// Stops this Mac's turns about new trees that are under way.
    pub(crate) fn cancel_tree_reply(&self) {
        if let Some(cancel) = lock(&self.state).tree.take() {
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
    pub(crate) fn when_chat_idle(&self, then: claude::IdleEnd) {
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
        let mut active = lock(&self.programs.state);
        if let Some(tool) = self.signing_in {
            active.signing_in.remove(&tool);
        }
        active.count -= 1;
        self.programs.drained.notify_all();
    }
}
