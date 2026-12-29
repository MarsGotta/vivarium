//! The small runs that propose a preference for the author's review tray: one over the rejections of a
//! part she closed, one over the corrections she made to what the team proposed. Each is asked at a
//! natural close and never runs beside another editorial run: when one is active, the request waits in a
//! queue and starts as soon as nothing runs. Whatever she starts herself comes first (a chat question, a
//! review, a check, a draft, a close, a root fill): a preference run in progress then stops and waits
//! again, unless it already put a proposal in her tray, and then what it read is not read again. What a run
//! proposes only ever waits in her tray.

use crate::trouble_log::Heeded;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, Weak, mpsc};
use std::thread;
use std::time::Duration;

use super::{Engine, State, WorkServer, lock};
use crate::agent::{self, AgentLayer, Group, Layers, Stored, TrayExample, TrayKind, TrayOperation};
use crate::ai::{Ran, lessons, review};
use crate::error::EngineError;
use crate::payload::ReviewStage;
use crate::settings::Task;
use crate::store::{self, Directory};

/// How long the queue waits for a run to end before it looks again, for the runs that ring no bell.
const LOOK_AGAIN: Duration = Duration::from_secs(1);
/// The most proposals that wait in the tray at once; a preference run adds none past it.
const TRAY_LIMIT: usize = 40;

/// What a preference run reads.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Lessons {
    /// The rejections of a part she closed, by label.
    Close { branch: String, groups: Vec<Group> },
    /// The corrections no run has read yet.
    Corrections,
}

/// The preference runs that wait, the one that runs, and whether a thread waits for the runs to end.
#[derive(Default)]
pub(super) struct Queue {
    waiting: Vec<(String, Lessons)>,
    running: Option<Running>,
    watching: bool,
}

/// The preference run in progress: the work, what it reads, and whether it has proposed anything yet.
struct Running {
    work: String,
    lessons: Lessons,
    proposed: Arc<AtomicBool>,
}

/// What a run's writer needs to tell that the run has proposed: the flag the queue reads, and the
/// corrections it was given, which are read once it proposes.
#[derive(Default)]
pub(super) struct Proposing {
    pub(super) proposed: Arc<AtomicBool>,
    pub(super) read: Vec<String>,
}

impl Queue {
    /// What waits, in order, for the tests of the queue.
    #[cfg(test)]
    pub(super) fn waiting(&self) -> &[(String, Lessons)] {
        &self.waiting
    }

    /// A run in progress, as the tests put one: what it reads, and the flag that tells it proposed.
    #[cfg(test)]
    pub(super) fn running_for_test(&mut self, work: &str, lessons: Lessons) -> Arc<AtomicBool> {
        let proposed = Arc::new(AtomicBool::new(false));
        self.running = Some(Running {
            work: work.to_owned(),
            lessons,
            proposed: proposed.clone(),
        });
        proposed
    }
}

impl WorkServer {
    /// Whatever the author starts comes first: a preference run in progress stops and waits in the queue
    /// for her run to end. One that already put a proposal in her tray is not run again over what it read.
    pub(super) fn yield_lessons(&mut self) {
        if !self.lessons.as_ref().is_some_and(review::AgentRun::active) {
            return;
        }
        drop(self.lessons.take());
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
}

/// The engine as a thread that waits holds it: it keeps nothing of the engine alive.
struct Handle {
    state: Weak<Mutex<State>>,
    mention_work: Weak<Mutex<Option<Arc<super::mentions::Work>>>>,
    recording: Weak<Mutex<()>>,
    events: mpsc::Sender<super::EngineEvent>,
    kit: Arc<vivarium_core::Kit>,
    voice_kind: Arc<crate::kit::VoiceKind>,
    trash: Weak<std::sync::OnceLock<super::phone_trash::Trash>>,
    speller: Weak<std::sync::OnceLock<crate::language::Speller>>,
    server: Weak<Mutex<WorkServer>>,
    now: crate::ai::Now,
    claude: Weak<crate::ai::claude::Jobs>,
    migrating: Weak<Mutex<std::collections::BTreeSet<String>>>,
    space_gate: Weak<super::phone_space::SpaceGate>,
    phone: bool,
    phone_ai: Weak<super::phone_ai::PhoneAi>,
    search: Weak<crate::work_search::Memory>,
    cloud: Weak<super::cloud::Runtime>,
    views_seen: Weak<super::ViewsSeen>,
    book_cancels: Arc<std::sync::atomic::AtomicU64>,
    applying: Arc<Mutex<()>>,
}

impl Handle {
    fn engine(&self) -> Option<Engine> {
        let (speller, trash) = self.speller.upgrade().zip(self.trash.upgrade())?;
        let (phone_ai, search) = self.phone_ai.upgrade().zip(self.search.upgrade())?;
        let (cloud, views_seen) = self.cloud.upgrade().zip(self.views_seen.upgrade())?;
        let (claude, server) = self.claude.upgrade().zip(self.server.upgrade())?;
        Some(Engine {
            state: self.state.upgrade()?,
            mention_work: self.mention_work.upgrade()?,
            recording: self.recording.upgrade()?,
            events: self.events.clone(),
            kit: self.kit.clone(),
            voice_kind: self.voice_kind.clone(),
            trash,
            speller,
            server,
            now: self.now.clone(),
            claude,
            migrating: self.migrating.upgrade()?,
            space_gate: self.space_gate.upgrade()?,
            phone: self.phone,
            phone_ai,
            search,
            cloud,
            views_seen,
            book_cancels: self.book_cancels.clone(),
            applying: self.applying.clone(),
        })
    }
}

impl Engine {
    fn handle(&self) -> Handle {
        Handle {
            state: Arc::downgrade(&self.state),
            mention_work: Arc::downgrade(&self.mention_work),
            recording: Arc::downgrade(&self.recording),
            events: self.events.clone(),
            kit: self.kit.clone(),
            voice_kind: self.voice_kind.clone(),
            trash: Arc::downgrade(&self.trash),
            speller: Arc::downgrade(&self.speller),
            server: Arc::downgrade(&self.server),
            now: self.now.clone(),
            claude: Arc::downgrade(&self.claude),
            migrating: Arc::downgrade(&self.migrating),
            space_gate: Arc::downgrade(&self.space_gate),
            phone: self.phone,
            phone_ai: Arc::downgrade(&self.phone_ai),
            search: Arc::downgrade(&self.search),
            cloud: Arc::downgrade(&self.cloud),
            views_seen: Arc::downgrade(&self.views_seen),
            book_cancels: self.book_cancels.clone(),
            applying: self.applying.clone(),
        }
    }

    /// A conversation whose live process went quiet is a natural close, as when she closes it.
    pub(super) fn watch_quiet_chats(&self) {
        let handle = self.handle();
        self.claude
            .when_chat_idle(Arc::new(move |work_id: &str, conversation: &str| {
                if let Some(engine) = handle.engine() {
                    engine.session_ended(work_id, conversation);
                }
            }));
    }

    /// Asks for a preference run: it starts now when nothing runs, or waits for the run that is active.
    pub(super) fn ask_lessons(&self, work_id: &str, lessons: Lessons) {
        let mut server = lock(&self.server);
        if self.claude.stopping() || server.work_id.as_deref() != Some(work_id) {
            return;
        }
        if server.agent_active() {
            self.wait_in_queue(&mut server, work_id, lessons);
            return;
        }
        drop(self.start_lessons(&mut server, work_id, lessons));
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
        let handle = self.handle();
        queue.watching = thread::Builder::new()
            .name("vivarium-queue".to_owned())
            .spawn(move || {
                while handle.engine().is_some_and(|engine| engine.start_waiting()) {
                    review::wait_for_a_run_to_end(LOOK_AGAIN);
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
            .lessons
            .as_ref()
            .is_some_and(review::AgentRun::active);
        if self.claude.stopping() || (server.queue.waiting.is_empty() && !running) {
            server.queue.waiting.clear();
            server.queue.watching = false;
            return false;
        }
        if !server.agent_active() && !server.queue.waiting.is_empty() {
            let (work_id, lessons) = server.queue.waiting.remove(0);
            drop(self.start_lessons(&mut server, &work_id, lessons));
        }
        true
    }

    /// Starts the run that reads what she rejected or corrected, when there is something to read. It runs
    /// on the fast model of the checks, and its proposals wait in her review tray.
    fn start_lessons(
        &self,
        server: &mut WorkServer,
        work_id: &str,
        lessons: Lessons,
    ) -> Result<(), EngineError> {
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
        let agent = self.agent_for(model, &work).noting(note);
        let audit = lock(&self.state).store.review_integrity(work.clone());
        let (send, _receive) = mpsc::channel();
        let proposed = Arc::new(AtomicBool::new(false));
        let after = self.after_lessons(&work, work_id, (read.clone(), proposed.clone()));
        let proposing = Proposing {
            proposed: proposed.clone(),
            read,
        };
        let ran = agent.ran();
        server.lessons = Some(lessons::start(
            vivarium,
            agent,
            lessons::Run {
                groups,
                prompt,
                write: self.tray_writer(&work, origin, ran, proposing),
                audit,
                result: send,
                after,
            },
        )?);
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
    ) -> lessons::After {
        let weak = Arc::downgrade(&self.state);
        let (work, work_id) = (work.clone(), work_id.to_owned());
        let (now, events) = (self.now.clone(), self.events.clone());
        Box::new(move |stage| {
            let Some(state) = weak.upgrade().filter(|_| stage == ReviewStage::Done) else {
                return;
            };
            // A run that proposed has already marked what it read.
            if !proposed.load(Ordering::Acquire) {
                let mut state = lock(&state);
                let Ok(_files) = store::review::lock_at(&work) else {
                    return;
                };
                agent::corrections_considered(&mut state.store, &work, &read, &now())
                    .noted("agent", "correction-not-noted");
            }
            let _ = events.send(super::EngineEvent::TrayChanged(work_id));
        })
    }

    /// Puts what the run proposes in the review tray of her space, as a rule for her preferences: nothing
    /// is written to them until she accepts it there. With its first proposal the run counts as having
    /// proposed, and the corrections it was given are read: a run that stops after it is not run again
    /// over them.
    pub(super) fn tray_writer(
        &self,
        work: &Directory,
        origin: String,
        ran: Ran,
        proposing: Proposing,
    ) -> lessons::Writer {
        let weak = Arc::downgrade(&self.state);
        let work = work.clone();
        let now = self.now.clone();
        Box::new(move |asked| {
            let state = weak.upgrade().ok_or_else(missing)?;
            let mut state = lock(&state);
            let _files = store::review::lock_at(&work)?;
            let layers = Layers::open(&work)?;
            if agent::tray_waiting(&layers, AgentLayer::Space).len() >= TRAY_LIMIT {
                return Err(EngineError::Invalid(
                    "the author's tray already holds as many proposals as she can review at once"
                        .to_owned(),
                ));
            }
            if super::known_rules(&work).holds(&asked.rule) {
                return Err(EngineError::Invalid(
                    "she already has that rule, has it waiting or declined it: propose no other wording of it"
                        .to_owned(),
                ));
            }
            let item = rule_item(asked, &origin, ran.author(), now())?;
            agent::keep_tray(&mut state.store, &layers, vec![(AgentLayer::Space, item)])?;
            if !proposing.proposed.swap(true, Ordering::AcqRel) {
                agent::corrections_considered(&mut state.store, &work, &proposing.read, &now())
                    .noted("agent", "correction-not-noted");
            }
            Ok(())
        })
    }
}

/// A rule the run proposes, as the tray keeps it until she decides: its words, and its before and after.
fn rule_item(
    asked: lessons::Preference,
    origin: &str,
    by: &str,
    created: String,
) -> Result<Stored, EngineError> {
    let rule = asked.rule.split_whitespace().collect::<Vec<_>>().join(" ");
    Ok(Stored {
        id: crate::random::uuid()?,
        kind: TrayKind::Preference,
        target: "preference".to_owned(),
        operation: TrayOperation::Add,
        title: rule.clone(),
        label: asked.label,
        text: rule,
        source: origin.to_owned(),
        by: by.to_owned(),
        from_archive: false,
        created,
        valid_from: None,
        valid_from_hash: None,
        root: None,
        base: None,
        offered: false,
        example: Some(TrayExample {
            before: asked.before,
            after: asked.after,
            scene: asked.scene.unwrap_or_default(),
        }),
    })
}

fn missing() -> EngineError {
    EngineError::Invalid("the work is no longer open".to_owned())
}

/// What the run is asked: the groups, the corrections it reads, the prompt and where its rules come from.
fn asked_of(lessons: &Lessons, work: &Directory) -> (Vec<Group>, Vec<String>, String, String) {
    match lessons {
        Lessons::Close { branch, groups } => (
            groups.clone(),
            Vec::new(),
            lessons::prompt(groups),
            format!("Cierre de {branch}"),
        ),
        Lessons::Corrections => {
            let (groups, read) = agent::waiting_corrections(work);
            let prompt = lessons::corrections_prompt(&groups);
            let origin = format!("Correcciones en {}", crate::space::folder_name(work.path()));
            (groups, read, prompt, origin)
        }
    }
}
