//! The small runs that propose a preference for the author's review tray: one over the rejections of a
//! part she closed, one over the corrections she made to what the team proposed. Each is asked at a
//! natural close and never runs beside another editorial run: when one is active, the request waits in a
//! queue and starts as soon as nothing runs. Whatever she starts herself comes first (a chat question, a
//! review, a check, a draft, a close, a root fill): a preference run in progress then stops and waits
//! again, unless it already put a proposal in her tray, and then what it read is not read again. What a run
//! proposes only ever waits in her tray.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;

use crate::base::error::EngineError;
use crate::base::locks::lock;
use crate::base::trouble_log::Heeded;
use crate::engine::{Engine, lock_state};
use crate::store::{self, Directory};
use crate::team::api::room::Lane;
use crate::team::api::service::WorkServer;
use crate::team::assistants::{Ran, Task};
use crate::team::event::TeamEvent;
use crate::team::memory::{self, AgentLayer, Layers};
use crate::team::payload::ReviewStage;
use crate::team::runs::{
    self, Ending, Errand, LOOK_AGAIN, Launch, Lessons, MonitoredRun, Proposing, Running, asked_of,
    missing, rule_item,
};

impl WorkServer {
    /// Whatever the author starts comes first: a preference run in progress makes way for it.
    pub(crate) fn stop_lessons(&self) {
        if let Some(run) = self.runs.of(&Lane::Lessons).filter(|run| run.active()) {
            run.stop();
        }
    }

    /// The preference run that made way, once it has ended, waits in the queue for hers to end. One that
    /// already put a proposal in her tray is not run again over what it read.
    pub(crate) fn put_lessons_back(&mut self) {
        if !self
            .runs
            .of(&Lane::Lessons)
            .is_some_and(MonitoredRun::stopped)
        {
            return;
        }
        drop(self.runs.take(&Lane::Lessons));
        let Some(running) = self.queue.running.take() else {
            return;
        };
        if running.proposed.load(Ordering::Acquire) {
            return;
        }
        let request = (running.work, running.lessons);
        if !self.queue.waiting.contains(&request) {
            self.queue.waiting.insert(0, request);
        }
    }

    /// Whether a preference run may start: none is at work or ending, and no other has made way for one
    /// that the author is starting now.
    fn free_for_lessons(&self) -> bool {
        let made_way = self
            .runs
            .of(&Lane::Lessons)
            .is_some_and(MonitoredRun::stopped);
        !(made_way || self.runs.active() || self.runs.ending())
    }
}

impl Engine {
    /// A conversation whose live process went quiet is a natural close, as when she closes it.
    pub(crate) fn watch_quiet_chats(&self) {
        let weak = self.weak();
        self.programs
            .when_chat_idle(Arc::new(move |work_id: &str, conversation: &str| {
                if let Some(engine) = weak.engine() {
                    engine.session_ended(work_id, conversation);
                }
            }));
    }

    /// Asks for a preference run: it starts now when nothing runs, or waits for the run that is active.
    pub(crate) fn ask_lessons(&self, work_id: &str, lessons: Lessons) {
        let mut server = lock(&self.server);
        if self.programs.stopping() || server.work_id.as_deref() != Some(work_id) {
            return;
        }
        if !server.free_for_lessons() {
            self.wait_in_queue(&mut server, work_id, lessons);
            return;
        }
        self.start_quietly(&mut server, work_id, lessons);
    }

    fn wait_in_queue(&self, server: &mut WorkServer, work_id: &str, lessons: Lessons) {
        let request = (work_id.to_owned(), lessons);
        if !server.queue.waiting.contains(&request) {
            server.queue.waiting.push(request);
        }
        self.keep_watching(server);
    }

    /// A thread watches the queue while anything waits or a preference run is in progress: a run that
    /// stepped aside for the author starts again once nothing runs.
    fn keep_watching(&self, server: &mut WorkServer) {
        let queue = &mut server.queue;
        if queue.watching {
            return;
        }
        let weak = self.weak();
        queue.watching = thread::Builder::new()
            .name("vivarium-queue".to_owned())
            .spawn(move || {
                while weak.engine().is_some_and(|engine| engine.start_waiting()) {
                    runs::wait_for_a_run_to_end(LOOK_AGAIN);
                }
            })
            .is_ok();
    }

    /// Starts the next run that waits when nothing runs. Whether the queue still has to be watched.
    fn start_waiting(&self) -> bool {
        let mut server = lock(&self.server);
        let open = server.work_id.clone();
        server
            .queue
            .waiting
            .retain(|(work, _)| Some(work) == open.as_ref());
        let running = server
            .runs
            .of(&Lane::Lessons)
            .is_some_and(|run| run.active() || run.stopped());
        if self.programs.stopping() || (server.queue.waiting.is_empty() && !running) {
            server.queue.waiting.clear();
            server.queue.watching = false;
            return false;
        }
        if server.free_for_lessons() && !server.queue.waiting.is_empty() {
            let (work_id, lessons) = server.queue.waiting.remove(0);
            self.start_quietly(&mut server, &work_id, lessons);
        }
        true
    }

    /// Nobody waits for a preference run, so one that cannot start is only written in the record of errors. What it
    /// was to read stays unread, for the run that the next natural close asks for.
    fn start_quietly(&self, server: &mut WorkServer, work_id: &str, lessons: Lessons) {
        self.start_lessons(server, work_id, lessons)
            .noted("agent", "lessons-not-started");
    }

    /// Starts the run that reads what she rejected or corrected, when there is something to read. It runs
    /// on the fast model of the checks, and its proposals wait in her review tray.
    fn start_lessons(
        &self,
        server: &mut WorkServer,
        work_id: &str,
        lessons: Lessons,
    ) -> Result<(), EngineError> {
        self.renew_tools(server);
        let vivarium = server
            .vivarium
            .clone()
            .ok_or_else(|| EngineError::NotFound(work_id.to_owned()))?;
        let work = vivarium.directory().clone();
        let (groups, read, prompt, origin) = asked_of(&lessons, &work);
        if groups.is_empty() {
            return Ok(());
        }
        let model = self.model_for_work(Task::Light, &work)?;
        let note = self.task_note(&work, "preferences", "");
        let assistant = self.assistant_for(model, &work).noting(note);
        let audit = self.state().store.review_integrity(work.clone());
        let proposed = Arc::new(AtomicBool::new(false));
        let ending = self.after_lessons(&work, work_id, (read.clone(), proposed.clone()));
        let proposing = Proposing {
            proposed: proposed.clone(),
            read,
        };
        let errand = Errand::Lessons(runs::LessonsScope {
            groups,
            prompt,
            write: self.tray_writer(&work, origin, assistant.ran(), proposing),
        });
        let launch = Launch {
            errand,
            audit,
            ending,
        };
        server.runs.start(vivarium, assistant, launch)?;
        server.queue.running = Some(Running {
            work: work_id.to_owned(),
            lessons,
            proposed,
        });
        self.keep_watching(server);
        Ok(())
    }

    /// Once a run has read the corrections to its end, they are not sent again, and the tray is told it may
    /// hold something new. Nothing is offered: that waits for the next natural close.
    fn after_lessons(
        &self,
        work: &Directory,
        work_id: &str,
        (read, proposed): (Vec<String>, Arc<AtomicBool>),
    ) -> Ending {
        let weak = Arc::downgrade(&self.state);
        let (work, work_id) = (work.clone(), work_id.to_owned());
        let (now, events) = (self.now.clone(), self.events.clone());
        Ending::Told(Box::new(move |stage| {
            let Some(state) = weak.upgrade().filter(|_| stage == ReviewStage::Done) else {
                return;
            };
            // A run that proposed has already marked what it read.
            if !proposed.load(Ordering::Acquire) {
                let mut state = lock_state(&state);
                let Ok(_files) = store::review::lock_at(&work) else {
                    return;
                };
                memory::corrections_considered(&mut state.store, &work, &read, &now())
                    .noted("agent", "correction-not-noted");
            }
            let _ = events.send(TeamEvent::TrayChanged(work_id).into());
        }))
    }

    /// Puts what the run proposes in the review tray of her space, as a rule for her preferences: nothing
    /// is written to them until she accepts it there. With its first proposal the run counts as having
    /// proposed, and the corrections it was given are read: a run that stops after it is not run again
    /// over them.
    pub(crate) fn tray_writer(
        &self,
        work: &Directory,
        origin: String,
        ran: Ran,
        proposing: Proposing,
    ) -> runs::LessonsWriter {
        let weak = Arc::downgrade(&self.state);
        let work = work.clone();
        let now = self.now.clone();
        Box::new(move |asked| {
            let state = weak.upgrade().ok_or_else(missing)?;
            let mut state = lock_state(&state);
            let _files = store::review::lock_at(&work)?;
            let layers = Layers::open(&work)?;
            if memory::tray_waiting(&layers, AgentLayer::Space).len() >= memory::TRAY_LIMIT {
                return Err(EngineError::Invalid(
                    "the author's tray already holds as many proposals as she can review at once"
                        .to_owned(),
                ));
            }
            if memory::known_rules(&work).holds(&asked.rule) {
                return Err(EngineError::Invalid(
                    "she already has that rule, has it waiting or declined it: propose no other wording of it"
                        .to_owned(),
                ));
            }
            let item = rule_item(asked, &origin, ran.author(), now())?;
            memory::keep_tray(&mut state.store, &layers, vec![(AgentLayer::Space, item)])?;
            if !proposing.proposed.swap(true, Ordering::AcqRel) {
                memory::corrections_considered(&mut state.store, &work, &proposing.read, &now())
                    .noted("agent", "correction-not-noted");
            }
            Ok(())
        })
    }
}
