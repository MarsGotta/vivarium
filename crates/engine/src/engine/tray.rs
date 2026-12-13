//! The review tray «Por revisar» and what the engine does at the natural closes: a chat session that
//! ends, and a part that is closed. The tray offers what waits once and calmly; a closed part gets its
//! journal entry, the audit of the memories it left behind and, when the author rejected the same kind of
//! suggestion over and over, a small run that proposes a preference. Nothing here writes what guides a
//! later turn: the author's accept does.

use std::sync::{Arc, mpsc};

use vivarium_core::Learning;

use super::{Engine, EngineEvent, lock};
use crate::agent::{self, AgentLayer, Group, TrayDecision, TrayItem, TrayOffer};
use crate::ai::lessons;
use crate::error::EngineError;
use crate::settings::Task;
use crate::store::{self, Directory, Moment};

impl Engine {
    /// What waits in the author's review tray, the work's first. With no work, the space's alone.
    ///
    /// # Errors
    /// If this work is no longer open or its folders cannot be read.
    pub fn tray(&self, work_id: Option<&str>) -> Result<Vec<TrayItem>, EngineError> {
        Ok(agent::tray_list(&self.layers(work_id)?))
    }

    /// Accepts, edits and accepts, or rejects a proposal of the tray. A proposal whose entry changed since
    /// it was made can only be rejected.
    ///
    /// # Errors
    /// If there is no such proposal, its entry changed, or what it writes cannot be written.
    pub fn decide_tray(
        &self,
        work_id: Option<&str>,
        id: &str,
        decision: TrayDecision,
    ) -> Result<Vec<TrayItem>, EngineError> {
        let layers = self.layers(work_id)?;
        let caps = agent::caps_of(&layers);
        let now = (self.now)();
        {
            let mut state = lock(&self.state);
            let _files = store::review::lock_at(layers.lock_directory())?;
            agent::decide_tray(&mut state.store, &layers, &caps, (id, decision), &now)?;
        }
        self.version(Moment::Now);
        let changed = work_id.map_or_else(String::new, str::to_owned);
        let _ = self.events.send(EngineEvent::TrayChanged(changed));
        Ok(agent::tray_list(&layers))
    }

    /// A conversation ended: its journal says so, and what waits in the tray is offered, once.
    pub(super) fn session_ended(&self, work_id: &str, conversation: &str) {
        let Ok(layers) = self.layers(Some(work_id)) else {
            return;
        };
        let Some(work) = layers.directory(AgentLayer::Work) else {
            return;
        };
        // A conversation nobody wrote in has nothing to close.
        if !crate::ai::chat::file(work, conversation).is_ok_and(|file| file.exists()) {
            return;
        }
        let now = (self.now)();
        let count = {
            let mut state = lock(&self.state);
            let Ok(_files) = store::review::lock_at(layers.lock_directory()) else {
                return;
            };
            self.journal_close(
                &mut state.store,
                work,
                &now,
                ("session end", conversation, ""),
            );
            agent::offer_tray(&mut state.store, &layers)
        };
        self.offered(work_id, count);
    }

    fn offered(&self, work_id: &str, count: usize) {
        if count > 0 {
            let _ = self.events.send(EngineEvent::TrayOffered(TrayOffer {
                work_id: work_id.to_owned(),
                count: u32::try_from(count).unwrap_or(u32::MAX),
            }));
        }
    }

    fn journal_close(
        &self,
        store: &mut store::Store,
        work: &Directory,
        now: &str,
        (what, conversation, branch): (&str, &str, &str),
    ) {
        let entry = agent::Entry {
            at: now,
            what,
            conversation,
            work: &crate::space::folder_name(work.path()),
            branch,
            tools: &[],
            proposals: &[],
            unknown: &[],
            archive: false,
            ended: "",
        };
        drop(agent::journal(store, work, &entry));
    }

    /// A part closed outside a named version, as the tests close one: its journal entry, then what follows.
    #[cfg(test)]
    pub(super) fn part_closed(&self, work_id: &str, branch: &str) {
        let Ok(layers) = self.layers(Some(work_id)) else {
            return;
        };
        let Some(work) = layers.directory(AgentLayer::Work) else {
            return;
        };
        {
            let mut state = lock(&self.state);
            let Ok(_files) = store::review::lock_at(layers.lock_directory()) else {
                return;
            };
            self.journal_close(
                &mut state.store,
                work,
                &(self.now)(),
                ("part closed", "", branch),
            );
        }
        self.after_part_closed(work_id, branch);
    }

    /// What follows a part's close, whose own records are already in its version: the audit of the
    /// memories whose anchor moved on, the offer of what waits and, when she rejected the same kind of
    /// suggestion enough times in it, the run that proposes a preference. Nothing is applied.
    pub(super) fn after_part_closed(&self, work_id: &str, branch: &str) {
        let Ok(layers) = self.layers(Some(work_id)) else {
            return;
        };
        let Some(work) = layers.directory(AgentLayer::Work) else {
            return;
        };
        let events = agent::resolve_events(&layers);
        let now = (self.now)();
        let (count, groups) = {
            let mut state = lock(&self.state);
            let Ok(_files) = store::review::lock_at(layers.lock_directory()) else {
                return;
            };
            if events.close_audit {
                let found = agent::audit_memories(&layers, work, (branch, &now));
                drop(agent::keep_tray(&mut state.store, &layers, found));
            }
            let groups = agent::rejections(work, branch, events.after);
            (agent::offer_tray(&mut state.store, &layers), groups)
        };
        let _ = self
            .events
            .send(EngineEvent::TrayChanged(work_id.to_owned()));
        self.offered(work_id, count);
        if !groups.is_empty() {
            drop(self.start_lessons(work_id, branch, groups));
        }
    }

    /// The journal entry of a close, once: the close has the same id when it is finished again after an
    /// interruption, and then its entry is already there.
    pub(super) fn journal_part_closed(
        &self,
        store: &mut store::Store,
        work: &Directory,
        (close, branch): (&str, &str),
    ) {
        let now = (self.now)();
        if !agent::journal_tells(work, &now, close) {
            self.journal_close(store, work, &now, ("part closed", close, branch));
        }
    }

    /// Starts the small run that reads the rejections of the part, when nothing else is running. It runs
    /// on the fast model of the checks, and its proposals go to the author's preferences.
    fn start_lessons(
        &self,
        work_id: &str,
        branch: &str,
        groups: Vec<Group>,
    ) -> Result<(), EngineError> {
        let mut server = lock(&self.server);
        if self.claude.stopping() || !server.can_start_run(work_id) {
            return Ok(());
        }
        let vivarium = server
            .vivarium
            .clone()
            .ok_or_else(|| EngineError::NotFound(work_id.to_owned()))?;
        let work = vivarium.directory().clone();
        let model = self.model_for(Task::Presence)?;
        let audit = lock(&self.state).store.review_integrity(work.clone());
        let (send, _receive) = mpsc::channel();
        let prompt = lessons::prompt(&groups);
        let write = self.lessons_writer(&work, branch);
        server.lessons = Some(lessons::start(
            vivarium,
            self.agent_for(model, &work),
            lessons::Run {
                groups,
                prompt,
                write,
                audit,
                result: send,
            },
        )?);
        Ok(())
    }

    /// Queues what the run proposes as a preference of the author, to accept or discard in her
    /// preferences: the existing route of a correction.
    fn lessons_writer(&self, work: &Directory, branch: &str) -> lessons::Writer {
        let weak = Arc::downgrade(&self.state);
        let work = work.clone();
        let origin = format!("Cierre de {branch}");
        let today = self.today();
        Box::new(move |asked| {
            let state = weak.upgrade().ok_or_else(missing)?;
            let mut state = lock(&state);
            let _files = store::review::lock_at(&work)?;
            let root = state.root()?.to_path_buf();
            let learning = Learning {
                scene: asked.scene.unwrap_or_default(),
                before: asked.before,
                after: asked.after,
                reason: asked.rule,
                date: today.clone(),
                origin: origin.clone(),
            };
            super::preferences::learn(&mut state.store, &root, &learning)
        })
    }
}

fn missing() -> EngineError {
    EngineError::Invalid("the work is no longer open".to_owned())
}
