//! A run that only proposes: what it is sent to do, and the one way every such run goes. A first look at the files, the
//! server with the tools of the errand, the program, watched to its end, and a last look.

use std::io;
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::sync::mpsc::Sender;

use rmcp::model::Tool;
use tokio_util::sync::CancellationToken;

use crate::store::{Directory, ReviewIntegrity};
use crate::team::assistants::{Assistant, ResetAt, Task, Turn};
use crate::team::payload::ReviewStage;
use crate::team::runs::lessons;
use crate::team::runs::monitored::{self, MonitoredRun};
use crate::team::tools::{self, Vivarium};
use crate::team::{closing, memory, proposals};

/// What a run is sent to do, with what it needs for it.
pub(crate) enum Errand {
    /// To say who speaks the lines of a canon document that no transcript marks.
    Canon(proposals::CanonScope),
    /// To say who is in some scenes where no name says so.
    Presence(proposals::PresenceScope),
    /// To propose a preference of the author from what she rejected or corrected.
    Lessons(lessons::Scope),
    /// To propose the marks a document's view lacks, or one example of its tone.
    Marks(proposals::MarksScope),
    /// To propose the roots that the bible of a folder being brought in holds in prose.
    Migration(proposals::MigrationScope),
    /// To propose, place by place, the change that tells a version the author replaced no more.
    Propagation {
        prompt: String,
        scope: closing::CloseScope,
    },
    /// To propose what a part that was published or approved leaves to write down.
    Close(closing::CloseScope),
}

impl Errand {
    /// The name of the thread the run goes on.
    const fn thread(&self) -> &'static str {
        match self {
            Self::Canon(_) => "vivarium-canon",
            Self::Presence(_) => "vivarium-presence",
            Self::Lessons(_) => "vivarium-lessons",
            Self::Marks(_) => "vivarium-view-marks",
            Self::Migration(_) => "vivarium-migration",
            Self::Propagation { .. } => "vivarium-propagate",
            Self::Close(_) => "vivarium-close",
        }
    }

    /// The task whose model and flags, as Settings has them, the run takes.
    const fn task(&self) -> Task {
        match self {
            Self::Canon(_) => Task::Migration,
            Self::Presence(_) => Task::Presence,
            Self::Lessons(_) => Task::Light,
            Self::Marks(_) => Task::Migration,
            Self::Migration(_) => Task::Migration,
            Self::Propagation { .. } => Task::Close,
            Self::Close(_) => Task::Close,
        }
    }

    /// What the run is asked, in English. A close is asked around the material of its part, which its tools then
    /// take as read.
    fn prompt(&self, tools: &Vivarium) -> String {
        match self {
            Self::Canon(scope) => proposals::canon_prompt(&scope.document),
            Self::Presence(scope) => scope.prompt.clone(),
            Self::Lessons(scope) => scope.prompt.clone(),
            Self::Marks(scope) => proposals::asked(&scope.ask, &scope.name),
            Self::Migration(scope) => proposals::migration_prompt(&scope.folder),
            Self::Propagation { prompt, .. } => prompt.clone(),
            Self::Close(scope) => closing::asked(scope, tools),
        }
    }

    /// The fixed layer a close is given, as the chat is: who the team is, the author, the work and the memories.
    fn layer(&self, work: &Directory) -> Option<String> {
        matches!(self, Self::Close(_))
            .then(|| memory::fixed_layer(work))
            .flatten()
    }

    /// The tools the run is offered.
    pub(crate) fn tools(&self) -> Option<Vec<Tool>> {
        match self {
            Self::Canon(_) => tools::for_canon(),
            Self::Presence(_) => tools::for_presence(),
            Self::Lessons(_) => tools::for_lessons(),
            Self::Marks(scope) => proposals::tools(&scope.ask),
            Self::Migration(_) => tools::for_migration(),
            Self::Propagation { .. } => tools::for_propagation(),
            Self::Close(_) => tools::for_close(),
        }
    }
}

/// An errand as its run and its tools see it, with what stops them.
pub(crate) struct Sent {
    pub(crate) errand: Errand,
    pub(crate) stop: CancellationToken,
}

/// What a run does once it ended, before anything else may start.
pub(crate) enum Ending {
    Nothing,
    /// To be told how it ended, whatever way that was.
    Told(Box<dyn FnOnce(ReviewStage) + Send>),
    /// What is left to do once it ended well, which it fails when that cannot be done.
    Completes(closing::Completion),
}

impl Ending {
    /// How the run is said to have ended, once this is done.
    fn after(self, stage: ReviewStage) -> ReviewStage {
        match self {
            Self::Nothing => stage,
            Self::Told(told) => {
                told(stage);
                stage
            }
            Self::Completes(complete) => {
                let failed = stage == ReviewStage::Done && complete().is_err();
                if failed { ReviewStage::Error } else { stage }
            }
        }
    }
}

/// A run to send: what it does, the files it is held to and what follows it.
pub(crate) struct Launch {
    pub(crate) errand: Errand,
    pub(crate) audit: Arc<ReviewIntegrity>,
    pub(crate) ending: Ending,
}

/// Starts the run on a thread of its own, which says through `result` how it ended.
pub(crate) fn start(
    vivarium: Vivarium,
    assistant: Assistant,
    Launch {
        errand,
        audit,
        ending,
    }: Launch,
    result: Sender<ReviewStage>,
) -> io::Result<MonitoredRun> {
    let stop = CancellationToken::new();
    let sent = Arc::new(Sent {
        errand,
        stop: stop.clone(),
    });
    monitored::spawn(sent.errand.thread(), stop, move |running, runtime| {
        let stage = runtime.block_on(run(vivarium, &assistant, &sent, &audit));
        let stage = ending.after(stage);
        running.store(false, Ordering::Release);
        let _ = result.send(stage);
    })
}

async fn run(
    vivarium: Vivarium,
    assistant: &Assistant,
    sent: &Arc<Sent>,
    audit: &Arc<ReviewIntegrity>,
) -> ReviewStage {
    let layer = sent.errand.layer(vivarium.directory());
    if let Err(stage) = monitored::first_look(audit, &sent.stop) {
        return stage;
    }
    // A close opens by itself when a part is published: with nobody to prepare it, nothing is read for it.
    if matches!(sent.errand, Errand::Close(_)) && !assistant.installed(&sent.stop).await {
        return ReviewStage::Missing;
    }
    let Some(tools) = vivarium.on_errand(sent.clone()) else {
        return ReviewStage::McpUnavailable;
    };
    let prompt = sent.errand.prompt(&tools);
    let Some(server) = tools::start(tools) else {
        return ReviewStage::McpUnavailable;
    };
    let asked = (layer.as_deref(), prompt.as_str());
    audited_run(
        server,
        (assistant, sent.errand.task()),
        asked,
        &sent.stop,
        audit,
    )
    .await
}

/// One editorial run that asks for proposals, with the model of `assistant`: the flags of its task, the
/// fixed layer when it has one, and the same stop, integrity check and stages whichever model does it.
async fn audited_run(
    server: tools::Running,
    (assistant, task): (&Assistant, Task),
    (layer, prompt): (Option<&str>, &str),
    stop: &CancellationToken,
    audit: &Arc<ReviewIntegrity>,
) -> ReviewStage {
    let run = proposing_run(&server, (assistant, task), (layer, prompt), stop);
    let stage = match monitored::held(audit, &server.stop, stop, run).await {
        Ok(ReviewStage::Done) => ReviewStage::Done,
        // Whatever it was doing when it was stopped, such as asking which program is there, it was stopped.
        Ok(_) if stop.is_cancelled() => ReviewStage::Cancelled,
        Ok(stage) => stage,
        Err(stage) => stage,
    };
    stop.cancel();
    drop(server);
    let stage = if monitored::unchanged(audit) {
        stage
    } else {
        ReviewStage::IntegrityError
    };
    assistant.note(stage);
    stage
}

/// The run of the program that does the task, or why it did not start. The author is told that Claude does what she gave to Codex when she started the task: the run
/// of her preferences starts by itself.
async fn proposing_run(
    server: &tools::Running,
    (assistant, task): (&Assistant, Task),
    (layer, prompt): (Option<&str>, &str),
    stop: &CancellationToken,
) -> ReviewStage {
    let tool = match assistant.settle(stop, task != Task::Light).await {
        Ok((tool, _)) => tool,
        Err(stage) => return stage,
    };
    let turn = Turn {
        prompt: prompt.to_owned(),
        system: layer.map(str::to_owned),
        tuning: assistant.tuning_for(task, tool),
    };
    let (reset, ran) = (ResetAt::default(), assistant.ran());
    assistant
        .programs()
        .monitored_run(tool, (server, &turn), stop, |_| {}, (&reset, &ran))
        .await
}

/// The server as a run on `errand` sees it, for the tests of what it may read and propose.
#[cfg(test)]
pub(crate) fn serving(vivarium: Vivarium, errand: Errand) -> Option<Vivarium> {
    let stop = CancellationToken::new();
    vivarium.on_errand(Arc::new(Sent { errand, stop }))
}
