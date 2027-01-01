//! One editorial run at a time, whichever it is: how a run gets the place the work server holds for it, and how it ends before its
//! time.
//!
//! A run that is told to stop ends its program and looks at the whole work for the last time, which takes a moment. It keeps its
//! place meanwhile, so that no other starts, and nothing of the engine is held, so that whatever else needs the work goes on.

use std::sync::mpsc::{self, Receiver};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

use tokio_util::sync::CancellationToken;

use crate::base::error::EngineError;
use crate::base::locks::lock;
use crate::engine::Engine;
use crate::team::api::service::WorkServer;
use crate::team::assistants::Assistant;
use crate::team::payload::ReviewStage;
use crate::team::runs::{self, Errand, Launch, MonitoredRun};
use crate::team::tools::Vivarium;

/// How soon a run that is ending is looked at again.
const LOOK_AGAIN: Duration = Duration::from_millis(10);

/// What kind of run holds the place, with what it is about when one of its kind is asked for by name: what stops or
/// looks for one does not reach another.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Lane {
    Review,
    /// The close of a part and the proposing of a decision's changes, which are stopped together.
    Close,
    Migration,
    Canon,
    Presence,
    Lessons,
    ViewMarks,
    /// The draft being written for this part.
    Draft(String),
    /// The reply being written in this conversation. The run is that one reply: unlike every other, the program that
    /// gives it may stay for the next question, on a thread of its own (`assistants/claude/live.rs`).
    Chat(String),
}

const fn lane_of(errand: &Errand) -> Lane {
    match errand {
        Errand::Canon(_) => Lane::Canon,
        Errand::Presence(_) => Lane::Presence,
        Errand::Lessons(_) => Lane::Lessons,
        Errand::Marks(_) => Lane::ViewMarks,
        Errand::Migration(_) => Lane::Migration,
        Errand::Propagation { .. } => Lane::Close,
        Errand::Close(_) => Lane::Close,
    }
}

/// What the assistants have at work: the one place that knows what is running.
///
/// `MonitoredRun::stop` tells a run to end and does not wait. Dropping one stops it and joins its thread, and that is done
/// while the work server is held: so what a run calls back takes the state and never `server`.
#[derive(Default)]
pub(crate) struct Runs {
    /// The last run, at work or over. Only one is at work at a time, so there is one place for it.
    last: Option<(Lane, MonitoredRun)>,
    /// What stops the fill of a new root, while one is under way: a run with no thread of its own, which goes on the
    /// task that asked for it.
    filling: Arc<Mutex<Option<CancellationToken>>>,
}

/// The filling of a root, which counts as the run at work for as long as this is kept.
pub(crate) struct Filling(Arc<Mutex<Option<CancellationToken>>>);

impl Drop for Filling {
    fn drop(&mut self) {
        lock(&self.0).take();
    }
}

impl Runs {
    /// Keeps the run that has just started, in place of the one that ran before.
    pub(crate) fn keep(&mut self, lane: Lane, run: MonitoredRun) {
        self.last = Some((lane, run));
    }

    /// Gives the filling of a root its place; `stop` is what ends it.
    pub(crate) fn fill(&self, stop: CancellationToken) -> Filling {
        *lock(&self.filling) = Some(stop);
        Filling(self.filling.clone())
    }

    /// Stops the fill of a root that is under way.
    pub(crate) fn stop_fill(&self) {
        if let Some(stop) = &*lock(&self.filling) {
            stop.cancel();
        }
    }

    /// Sends a run on its errand. How it ends comes through what is given back.
    pub(crate) fn start(
        &mut self,
        vivarium: Vivarium,
        assistant: Assistant,
        launch: Launch,
    ) -> Result<Receiver<ReviewStage>, EngineError> {
        let lane = lane_of(&launch.errand);
        let (send, receive) = mpsc::channel();
        self.keep(lane, runs::start_errand(vivarium, assistant, launch, send)?);
        Ok(receive)
    }

    /// The last run, when it is of this kind.
    pub(crate) fn of(&self, lane: &Lane) -> Option<&MonitoredRun> {
        let last = self.last.as_ref().filter(|(kept, _)| kept == lane);
        last.map(|(_, run)| run)
    }

    pub(crate) fn take(&mut self, lane: &Lane) -> Option<MonitoredRun> {
        let taken = self.last.take_if(|(kept, _)| kept == lane);
        taken.map(|(_, run)| run)
    }

    pub(crate) fn active(&self) -> bool {
        lock(&self.filling).is_some() || self.run().is_some_and(MonitoredRun::active)
    }

    pub(crate) fn ending(&self) -> bool {
        self.run().is_some_and(MonitoredRun::ending)
    }

    /// Only one editorial run at a time, and none once the app is closing: what her phone asks for then waits for the next
    /// time.
    pub(crate) fn may_start(&self, stopping: bool) -> Result<(), EngineError> {
        if stopping || self.active() {
            return Err(EngineError::Busy);
        }
        Ok(())
    }

    pub(crate) fn stop_all(&self) {
        if let Some(run) = self.run() {
            run.stop();
        }
    }

    /// Tells the runs of the work that is served to end: all but the bringing in of a folder, which is of the space.
    pub(crate) fn stop_served(&self) {
        if self.of(&Lane::Migration).is_none() {
            self.stop_all();
        }
    }

    /// What goes on when a work is served: the bringing in of a folder, and the filling of a root, which has no thread
    /// to end and keeps its place until its reply comes. The rest ends with the work it is left with, and is joined as
    /// that is dropped.
    pub(crate) fn leave_work(&mut self) -> Self {
        let migration = self.last.take_if(|(lane, _)| *lane == Lane::Migration);
        Self {
            last: migration,
            filling: self.filling.clone(),
        }
    }

    /// The conversation a reply is being written for, while there is one.
    pub(crate) fn active_conversation(&self) -> Option<&str> {
        match &self.last {
            Some((Lane::Chat(conversation), run)) if run.active() => Some(conversation),
            _ => None,
        }
    }

    fn run(&self) -> Option<&MonitoredRun> {
        self.last.as_ref().map(|(_, run)| run)
    }
}

impl Engine {
    /// The work server with room for a run the author starts, and its tools as the work is now; no other run starts while it is
    /// held. What she starts comes first: a preference run in progress makes way for hers, and one she has just stopped is waited
    /// for.
    ///
    /// # Errors
    /// While any other run is active, or once the app is closing.
    pub(crate) fn room_for_a_run(&self) -> Result<MutexGuard<'_, WorkServer>, EngineError> {
        let mut server = self.once_ended(WorkServer::stop_lessons);
        server.put_lessons_back();
        server.runs.may_start(self.programs.stopping())?;
        self.renew_tools(&mut server);
        Ok(server)
    }

    /// The tools are made with the work's own words, its levels and its templates, and she, her phone or another program may have
    /// changed them since: each run starts with the ones there are.
    pub(crate) fn renew_tools(&self, server: &mut WorkServer) {
        let work = server
            .vivarium
            .as_ref()
            .map(|tools| tools.directory().clone());
        let tools = server.work_id.clone().zip(work);
        if let Some(tools) = tools.and_then(|(id, work)| self.work_tools(id, work)) {
            server.vivarium = Some(tools);
        }
    }

    /// Whether what she asks for now will have room when it starts, a moment later: a preference run makes way for it then.
    pub(crate) fn will_have_room(&self) -> Result<(), EngineError> {
        let server = lock(&self.server);
        if server
            .runs
            .of(&Lane::Lessons)
            .is_some_and(MonitoredRun::active)
        {
            return Ok(());
        }
        server.runs.may_start(self.programs.stopping())
    }

    /// Stops the run that `which` names, when it is there, and waits for its end.
    pub(crate) fn stop_run(&self, which: impl Fn(&WorkServer) -> Option<&MonitoredRun>) {
        if let Some(run) = which(&lock(&self.server)) {
            run.stop();
        }
        drop(self.once_ended(|_| ()));
    }

    /// The work server as it starts, with nothing served: whatever the assistants were doing there ends.
    pub(crate) fn leave_work(&self) -> MutexGuard<'_, WorkServer> {
        let mut server = self.once_ended(|server| {
            server.runs.stop_fill();
            server.runs.stop_all();
        });
        *server = WorkServer::default();
        self.programs.close_chats_except(None);
        server
    }

    /// The work server once no run is on its way out. `stop` tells some to end, each time it is looked at.
    pub(crate) fn once_ended(&self, stop: impl Fn(&WorkServer)) -> MutexGuard<'_, WorkServer> {
        loop {
            let server = lock(&self.server);
            stop(&server);
            if !server.runs.ending() {
                return server;
            }
            drop(server);
            runs::wait_for_a_run_to_end(LOOK_AGAIN);
        }
    }
}
