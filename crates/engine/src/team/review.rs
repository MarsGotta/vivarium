//! An editorial reading of a part: the review, the consistency check, the copy-edit and the second reading.
//! A run owns its worker, tool server and integrity check.

mod discussion;
mod readings;
mod scope;
mod second_reading;

pub(crate) use discussion::{Answer, Discussion};
pub use readings::{LastReading, ReadingDone, ReadingRequest};
pub(crate) use readings::{
    SETTING, changed as readings_changed, last_of, lenses_of, marks_of, select_review_lenses,
};
pub(crate) use scope::Scope;
pub(crate) use second_reading::{
    Asked, Held, HeldReading, TakenText, choose_reader, model_id, record_of,
};
pub use second_reading::{
    SecondReadingOutcome, SecondReadingRecord, SecondReadingRequest, SecondReadingRun,
    SecondReadingSkip, SecondReadingState, SecondReadingTrigger,
};

use std::io;
use std::sync::Arc;
use std::sync::atomic::Ordering;

use tokio_util::sync::CancellationToken;

use crate::base::assistants::Model;
use crate::kit::ReviewCriterion;
use crate::store::ReviewIntegrity;
use crate::team::assistants::{Assistant, Ran, ResetAt, State, Task, Turn};
use crate::team::event::{TeamEvent, Tell};
use crate::team::memory;
use crate::team::payload::{ConsistencyProvider, ReviewProgress, ReviewStage, SameModelReason};
use crate::team::runs::{self, MonitoredRun};
use crate::team::tools::{self, Vivarium};
use crate::writing::comments::{CommentRange, Place};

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

/// One run after another on the text they all took at the start: each has its own assistant and target, and the
/// next begins only when the one before ended well. The author sees them as one thing at work.
pub(crate) fn start(
    server: Vivarium,
    tell: Tell,
    runs: Vec<(Assistant, ReviewTarget)>,
    audit: Arc<ReviewIntegrity>,
) -> io::Result<MonitoredRun> {
    let stop = CancellationToken::new();
    runs::spawn("vivarium-review", stop.clone(), move |running, runtime| {
        // Worked out on the run's own thread, before it starts, so a long work never holds the author up.
        let layer = memory::fixed_layer(server.directory());
        let last = runs.len().saturating_sub(1);
        for (at, (assistant, target)) in runs.into_iter().enumerate() {
            let session = Session {
                layer: layer.clone(),
                server: server.clone(),
                assistant,
                tell: tell.clone(),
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

/// Who makes a reading, and why it is Claude when it is not only because she chose so.
#[derive(Clone, Copy)]
struct Route {
    provider: ConsistencyProvider,
    fallback: bool,
    reason: Option<SameModelReason>,
}

impl Route {
    const CODEX: Self = Self {
        provider: ConsistencyProvider::Codex,
        fallback: false,
        reason: None,
    };

    const fn model(self) -> Model {
        match self.provider {
            ConsistencyProvider::Codex => Model::Codex,
            ConsistencyProvider::Claude => Model::Claude,
        }
    }
}

struct Session {
    /// The fixed layer every run of the team gets: identity, the author, the work and the memories.
    layer: Option<String>,
    server: Vivarium,
    assistant: Assistant,
    tell: Tell,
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
            provider: Some(route.provider),
            fallback: route.fallback,
            second_reading: self.target.second_reading.is_some(),
            same_model_reason: route.reason,
            reset_at: self.lifted_at(stage, route),
        };
        if let Some(watch) = &self.target.watch {
            watch(&progress);
        }
        (self.tell)(TeamEvent::ReviewProgress(progress));
    }

    /// When the usage limit that stopped the run is lifted: only Claude Code says it.
    fn lifted_at(&self, stage: ReviewStage, route: Route) -> Option<u64> {
        (stage == ReviewStage::UsageLimit && route.model() == Model::Claude)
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
            journal(stage, comments, &self.assistant.ran());
        }
        self.report(scope, stage, route);
    }

    async fn run(&self) -> (Arc<Scope>, ReviewStage, Route) {
        let instead = match self.assistant.settle(&self.stop, false).await {
            Ok((Model::Claude, instead)) => instead,
            Ok((Model::Codex, _)) => {
                let read = self.attempt(Route::CODEX).await;
                let Some(why) = self.again_with_claude(read.1).await else {
                    return read;
                };
                Some(why)
            }
            Err(stage) => return (self.scope(), stage, Route::CODEX),
        };
        let chosen = self.target.consistency.then_some(SameModelReason::Chosen);
        self.attempt(Route {
            provider: ConsistencyProvider::Claude,
            fallback: instead.is_some(),
            reason: instead.or(chosen),
        })
        .await
    }

    /// Why Claude makes again a reading that Codex began and did not end: only the one against the facts, which is
    /// not a second reading, and with Claude there to make it.
    async fn again_with_claude(&self, stage: ReviewStage) -> Option<SameModelReason> {
        let over = matches!(
            stage,
            ReviewStage::Done | ReviewStage::Cancelled | ReviewStage::IntegrityError
        );
        if over || !self.target.consistency || self.target.second_reading.is_some() {
            return None;
        }
        let claude = self
            .assistant
            .programs()
            .state(Model::Claude, &self.stop)
            .await;
        let why = if stage == ReviewStage::SignedOut {
            SameModelReason::CodexExpired
        } else {
            SameModelReason::CodexFailed
        };
        (claude == State::Connected).then_some(why)
    }

    async fn attempt(&self, route: Route) -> (Arc<Scope>, ReviewStage, Route) {
        let scope = self.scope();
        scope.read_by(route.model());
        self.assistant.ran().by(route.model());
        let stage = self.audited(&scope, route).await;
        (scope, stage, route)
    }

    async fn audited(&self, scope: &Arc<Scope>, route: Route) -> ReviewStage {
        if let Err(stage) = runs::first_look(&self.audit, &scope.stop) {
            return stage;
        }
        let Some(tools) = self.server.clone().for_review(scope.clone()) else {
            return ReviewStage::McpUnavailable;
        };
        let prompt = scope.prompt(&briefed(&tools, scope));
        let Some(server) = tools::start(tools) else {
            return ReviewStage::McpUnavailable;
        };
        let stage = self.watch(scope, &server, (&prompt, route)).await;
        drop(server);
        self.finish(scope, stage)
    }

    async fn watch(
        &self,
        scope: &Scope,
        server: &tools::Running,
        asked: (&str, Route),
    ) -> ReviewStage {
        let request = self.request(scope, server, asked);
        runs::held(&self.audit, &server.stop, &scope.stop, request)
            .await
            .unwrap_or_else(|stage| stage)
    }

    async fn request(
        &self,
        scope: &Scope,
        server: &tools::Running,
        (prompt, route): (&str, Route),
    ) -> ReviewStage {
        let task = if self.target.consistency {
            Task::Consistency
        } else {
            Task::Review
        };
        let turn = Turn {
            prompt: prompt.to_owned(),
            system: self.layer.clone(),
            tuning: self.assistant.tuning_for(task, route.model()),
        };
        self.assistant
            .programs()
            .monitored_run(
                route.model(),
                (server, &turn),
                &scope.stop,
                |stage| {
                    if stage == ReviewStage::ReadingBranch {
                        scope.ready();
                    }
                    self.report(scope, stage, route);
                },
                (&self.reset, &self.assistant.ran()),
            )
            .await
    }

    fn finish(&self, scope: &Scope, stage: ReviewStage) -> ReviewStage {
        if !runs::unchanged(&self.audit) {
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
            && !tools::keep_consistency(&self.server, scope)
        {
            return ReviewStage::Error;
        }
        stage
    }
}

/// The work's material for the message of a run, given to its tools as read. A discussion starts
/// with what a review does.
fn briefed(tools: &Vivarium, scope: &Scope) -> String {
    let briefing = tools::gather(tools, &scope.branch, Some("review"));
    tools.give(briefing.receipts());
    if briefing.whole_part {
        scope.read_whole();
    }
    briefing.whole()
}
