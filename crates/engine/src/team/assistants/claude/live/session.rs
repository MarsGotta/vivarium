//! The thread of one conversation's process: it answers the replies it is sent, one at a time, and ends
//! the process when the conversation is closed, goes quiet or the app quits.

use std::sync::Arc;
use std::time::Duration;

use serde_json::Value;
use tokio::sync::mpsc::UnboundedReceiver;
use tokio::time::timeout;
use tokio_util::sync::CancellationToken;

use crate::base::locks::lock;
use crate::team::assistants::claude;
use crate::team::assistants::claude::chat::{Said, receive};
use crate::team::assistants::claude::live::process::{INTERRUPT_GRACE, Process};
use crate::team::assistants::claude::live::{Command, Event, Job, Owned, Shared};
use crate::team::assistants::claude::stream::Init;
use crate::team::assistants::reply::ChatOutput;
use crate::team::chat::{ChatStage, Slot};
use crate::team::tools::{self, Running};

/// How long a process has to take a question in, and a new one to say what it started with.
const INIT_TIMEOUT: Duration = Duration::from_secs(45);

enum Outcome {
    Stage(ChatStage),
    /// The process died, did not start or went silent: another one may start from the transcript.
    Lost,
}

struct Tools {
    running: Running,
    slot: Slot,
}

struct Live {
    quit: CancellationToken,
    shared: Arc<Shared>,
    process: Option<Process>,
    tools: Option<Tools>,
}

/// Answers the conversation's replies until it is closed, the app quits or nobody writes in it for `idle`.
/// Whether it ended because nobody wrote.
pub(super) async fn serve(
    mut inbox: UnboundedReceiver<Command>,
    idle: Duration,
    quit: CancellationToken,
    shared: Arc<Shared>,
) -> bool {
    let mut live = Live {
        quit,
        shared,
        process: None,
        tools: None,
    };
    let mut quiet = false;
    loop {
        let command = tokio::select! {
            biased;
            () = live.quit.cancelled() => return end(live, false).await,
            command = inbox.recv() => command,
            () = tokio::time::sleep(idle) => {
                // From here on a message starts a process of its own. One that came just before is still answered.
                quiet = true;
                inbox.close();
                continue;
            }
        };
        match command {
            Some(Command::Turn(job)) => live.turn(&job).await,
            Some(Command::Close) => return end(live, false).await,
            None => return end(live, quiet).await,
        }
    }
}

async fn end(mut live: Live, quiet: bool) -> bool {
    *lock(&live.shared.covered) = None;
    live.drop_process().await;
    quiet
}

fn emit(job: &Job, output: Owned) {
    let _ = job.events.send(Event::Output(output));
}

impl Live {
    async fn turn(&mut self, job: &Job) {
        if job.stop.is_cancelled() {
            let _ = job.events.send(Event::End(Some(ChatStage::Stopped)));
            return;
        }
        let reuse = self.reusable(job).await;
        let mut outcome = self.attempt(job, reuse).await;
        // A process that had answered before and is lost starts again from the transcript; one that was
        // already started from it and is lost leaves the reply to the turn-by-turn run.
        if reuse && matches!(outcome, Outcome::Lost) {
            emit(job, Owned::Restart);
            outcome = self.attempt(job, false).await;
        }
        let stage = match outcome {
            Outcome::Stage(stage) => Some(stage),
            Outcome::Lost => {
                emit(job, Owned::Restart);
                None
            }
        };
        self.publish();
        let _ = job.events.send(Event::End(stage));
    }

    /// Whether the process can be asked just this question: it is there, has seen the turn before it and
    /// has room left. Otherwise it goes.
    async fn reusable(&mut self, job: &Job) -> bool {
        let Some(process) = self.process.as_mut() else {
            return false;
        };
        // A change to the stable layer (identity, author, work, a memory, a skill) or to the words of the work applies
        // from the next message.
        let fits = process.alive()
            && process.covered.as_deref() == job.follows.after.as_deref()
            && process.layer == job.layer
            && !process.grown();
        if !fits {
            self.drop_process().await;
        }
        fits
    }

    async fn attempt(&mut self, job: &Job, reuse: bool) -> Outcome {
        if !reuse && !self.start(job).await {
            return Outcome::Lost;
        }
        let (Some(tools), Some(process)) = (&self.tools, self.process.as_mut()) else {
            return Outcome::Lost;
        };
        tools.slot.set(job.scope.clone());
        let message = if reuse {
            &job.follows.next
        } else {
            &job.turn.prompt
        };
        let taken = tokio::select! {
            biased;
            () = job.stop.cancelled() => Err(Outcome::Stage(ChatStage::Stopped)),
            () = self.quit.cancelled() => Err(Outcome::Stage(ChatStage::Stopped)),
            sent = timeout(INIT_TIMEOUT, process.send(message)) => match sent {
                Ok(Ok(())) => Ok(()),
                _ => Err(Outcome::Lost),
            },
        };
        if let Err(outcome) = taken {
            // It may hold half of the question, so it is asked nothing else.
            self.drop_process().await;
            return outcome;
        }
        if reuse {
            emit(job, Owned::Connected(process.model.clone()));
            // The launch listed its tools once; each reply's journal names the foreign ones again.
            emit(job, Owned::Unknown(process.unknown.clone()));
        }
        let reading = Reading {
            job,
            quit: &self.quit,
            lost: tools.running.stop.clone(),
        };
        let outcome = reading.run(process, !reuse).await;
        self.settle(job, outcome).await
    }

    /// Keeps the process for the next question only when the reply ended at rest.
    async fn settle(&mut self, job: &Job, outcome: Outcome) -> Outcome {
        match self.process.as_mut() {
            Some(process) if process.settled && matches!(outcome, Outcome::Stage(_)) => {
                process.covered = Some(job.follows.turn.clone());
            }
            _ => self.drop_process().await,
        }
        outcome
    }

    /// Starts a process with tools of its own, which have handed nothing over yet.
    async fn start(&mut self, job: &Job) -> bool {
        self.drop_process().await;
        self.tools = tools_for(job);
        let Some(tools) = &self.tools else {
            return false;
        };
        let started = Process::spawn(
            &job.launch,
            (tools.running.address, &tools.running.token),
            (job.turn.system.as_deref(), &job.turn.tuning),
            job.layer,
        );
        self.process = started.ok();
        self.process.is_some()
    }

    fn publish(&self) {
        let covered = self
            .process
            .as_ref()
            .filter(|process| !process.grown())
            .and_then(|process| Some((process.covered.clone()?, process.layer)));
        *lock(&self.shared.covered) = covered;
    }

    async fn drop_process(&mut self) {
        if let Some(process) = self.process.take() {
            process.terminate().await;
        }
    }
}

fn tools_for(job: &Job) -> Option<Tools> {
    let slot = Slot::new(job.scope.clone());
    let server = job.server.clone().for_chat_slot(slot.clone())?;
    Some(Tools {
        running: tools::start(server)?,
        slot,
    })
}

/// What a reply is read with, and what ends the reading.
struct Reading<'a> {
    job: &'a Job,
    quit: &'a CancellationToken,
    lost: CancellationToken,
}

/// Where the reading of a reply stands.
struct Progress {
    said: Said,
    awaiting_init: bool,
    /// Whether the model has begun to answer this reply.
    heard: bool,
}

impl Reading<'_> {
    async fn run(&self, process: &mut Process, fresh: bool) -> Outcome {
        let mut progress = Progress {
            said: Said::default(),
            awaiting_init: fresh,
            heard: false,
        };
        loop {
            let event = tokio::select! {
                biased;
                () = self.job.stop.cancelled() => return self.interrupted(process).await,
                () = self.quit.cancelled() => return Outcome::Stage(ChatStage::Stopped),
                () = self.lost.cancelled() => return Outcome::Lost,
                () = init_deadline(progress.awaiting_init) => return Outcome::Lost,
                event = process.stream.next() => event,
            };
            let Some(event) = event else {
                // A process started for this reply that dies after it began to answer is a failed reply, not
                // a process to start again: what it said stays.
                return if fresh && progress.heard {
                    Outcome::Stage(ChatStage::Error)
                } else {
                    Outcome::Lost
                };
            };
            if let Some(outcome) = self.handle(process, &mut progress, &event) {
                return outcome;
            }
        }
    }

    fn handle(
        &self,
        process: &mut Process,
        progress: &mut Progress,
        event: &Value,
    ) -> Option<Outcome> {
        match (event["type"].as_str(), event["subtype"].as_str()) {
            (Some("system"), Some("init")) => return self.initialized(process, progress, event),
            // A reply that starts before the launch was seen is a launch that was not checked.
            (Some("assistant" | "result" | "stream_event"), _) if progress.awaiting_init => {
                return Some(Outcome::Stage(ChatStage::Error));
            }
            (Some("result"), _) => process.settled = true,
            _ => {}
        }
        progress.heard |= matches!(event["type"].as_str(), Some("assistant" | "stream_event"));
        process.note_reply(event);
        let stage = receive(event, &mut progress.said, &mut |output| {
            emit(self.job, Owned::new(output));
        })?;
        Some(Outcome::Stage(stage))
    }

    /// The launch check: a process that brings anything but Vivarium's own tools ends the conversation's session.
    fn initialized(
        &self,
        process: &mut Process,
        progress: &mut Progress,
        init: &Value,
    ) -> Option<Outcome> {
        progress.awaiting_init = false;
        let init = match claude::stream::verdict(init.clone()) {
            Init::Ready(init) => init,
            Init::Refused => return Some(Outcome::Stage(ChatStage::LaunchRefused)),
            Init::Failed => return Some(Outcome::Stage(ChatStage::Error)),
        };
        process.model = init["model"].as_str().map(str::to_owned);
        emit(
            self.job,
            Owned::new(ChatOutput::Connected(process.model.as_deref())),
        );
        process.unknown = claude::stream::unknown_tools(&init);
        emit(self.job, Owned::Unknown(process.unknown.clone()));
        None
    }

    /// Stops the reply and keeps the process, when it says it stopped soon enough.
    async fn interrupted(&self, process: &mut Process) -> Outcome {
        tokio::select! {
            biased;
            () = self.quit.cancelled() => {}
            _ = timeout(INTERRUPT_GRACE, drain(process)) => {}
        }
        Outcome::Stage(ChatStage::Stopped)
    }
}

/// Asks the process to stop and reads what is left of the reply.
async fn drain(process: &mut Process) {
    if process.interrupt().await.is_err() {
        return;
    }
    while let Some(event) = process.stream.next().await {
        if event["type"] == "result" {
            process.settled = true;
            return;
        }
    }
}

async fn init_deadline(waiting: bool) {
    if waiting {
        tokio::time::sleep(INIT_TIMEOUT).await;
    } else {
        std::future::pending::<()>().await;
    }
}
