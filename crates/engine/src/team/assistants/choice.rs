//! Which program does a task, with the flags its settings ask for.

use std::sync::Arc;

use tokio_util::sync::CancellationToken;

use crate::base::assistants::Model;
use crate::team::assistants::ask::State;
use crate::team::assistants::models::Routing;
use crate::team::assistants::programs::Programs;
use crate::team::assistants::ran::Ran;
use crate::team::assistants::record;
use crate::team::assistants::tasks::Task;
use crate::team::payload::{ReviewStage, SameModelReason};

/// The model that does a run, and the jobs it is started from.
pub(crate) struct Assistant {
    programs: Arc<Programs>,
    model: Model,
    /// She named this program for what she asks, so no other takes its place.
    by_name: bool,
    routing: Routing,
    ran: Ran,
    note: Option<Note>,
}

/// What writes down that a task ended, with how it ended and who did it.
pub(crate) type Note = Arc<dyn Fn(ReviewStage, &Ran) + Send + Sync>;

impl Assistant {
    pub(crate) fn new(programs: Arc<Programs>, model: Model) -> Self {
        Self {
            programs,
            model,
            by_name: false,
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

    /// The same run, for a program that she named for it or that her settings give the task.
    pub(crate) fn by_name(mut self, by_name: bool) -> Self {
        self.by_name = by_name;
        self
    }

    /// The same run with a model of its own for one task.
    pub(crate) fn naming(mut self, task: Task, name: Option<&str>) -> Self {
        self.routing = self.routing.naming(task, name);
        self
    }

    /// The flags a task launches `model` with: the model, the effort and the fallback the settings ask for.
    /// Every launch asks here.
    pub(crate) fn tuning_for(&self, task: Task, model: Model) -> Vec<String> {
        let name = self.routing.route(task).model_of(model);
        let known = self.programs.known_models();
        let flags = self
            .routing
            .arguments(task, model, known.admitted(model, name));
        record::asked(&task, &model, &flags);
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

    /// The program that does a task, one rule for all of them: the one chosen for it, and Claude Code while the
    /// Codex chosen is not connected, as Settings shows it, and then why. What she asks of Codex by its name is
    /// done by Codex or by nobody, and the stage says why. `told` when nothing on her screen says that Claude
    /// does what she started, so that she is told.
    pub(crate) async fn settle(
        &self,
        stop: &CancellationToken,
        told: bool,
    ) -> Result<(Model, Option<SameModelReason>), ReviewStage> {
        if self.model == Model::Claude {
            return Ok((Model::Claude, None));
        }
        let state = self.programs.state(Model::Codex, stop).await;
        if state == State::Connected {
            return Ok((Model::Codex, None));
        }
        if stop.is_cancelled() {
            return Err(ReviewStage::Cancelled);
        }
        if self.by_name {
            return Err(state.refusal());
        }
        self.ran.by(Model::Claude);
        record::claude_stands_in();
        if told {
            self.tell_stood_in(stop).await;
        }
        let why = if state == State::Expired {
            SameModelReason::CodexExpired
        } else {
            SameModelReason::CodexOff
        };
        Ok((Model::Claude, Some(why)))
    }

    async fn tell_stood_in(&self, stop: &CancellationToken) {
        let there = self.programs.state(Model::Claude, stop).await == State::Connected;
        if there && let Some(told) = self.programs.stood_in.get() {
            told();
        }
    }

    pub(crate) fn programs(&self) -> &Programs {
        &self.programs
    }

    pub(crate) fn model(&self) -> Model {
        self.model
    }

    /// Whether something on this Mac can do the run: the Codex chosen for it, or Claude Code, which also
    /// does it while that Codex is away. Asked before anything is worked out for the run.
    pub(crate) async fn installed(&self, stop: &CancellationToken) -> bool {
        if self.model == Model::Codex {
            if self.programs.codex.installed(stop).await {
                return true;
            }
            record::codex_away();
        }
        self.programs.claude.installed(stop).await
    }
}
