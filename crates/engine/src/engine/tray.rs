//! The review tray «Por revisar» and what the engine does at the natural closes: a chat session that
//! ends, and a part that is closed. The tray offers what waits once and calmly; a closed part gets its
//! journal entry, the audit of the memories it left behind and, when the author rejected the same kind of
//! suggestion over and over, a small run that proposes a preference. Nothing here writes what guides a
//! later turn: the author's accept does.

use crate::trouble_log::Heeded;
use std::sync::{Arc, Mutex, Weak};

use super::queue::Lessons;
use super::{Engine, EngineEvent, lock};
use crate::agent::{self, AgentLayer, TrayDecision, TrayItem, TrayOffer};
use crate::ai::claude::Agent;
use crate::ai::{Note, Ran};
use crate::error::EngineError;
use crate::settings::Model;
use crate::store::{self, Directory, Moment};
use std::path::Path;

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

    /// A conversation ended: its journal says so, what waits in the tray is offered, once, and what she
    /// corrected in it is read for a preference.
    pub(super) fn session_ended(&self, work_id: &str, conversation: &str) {
        if self.end_session(work_id, conversation, true) {
            self.ask_lessons(work_id, Lessons::Corrections);
        }
    }

    /// The app quits: the conversations whose process is there end too, and their journal says so. What
    /// waits is offered when she opens the work again, and no run starts as the app goes.
    pub(super) fn sessions_end_at_quit(&self) {
        for (work_id, conversation) in self.claude.live_chats() {
            self.end_session(&work_id, &conversation, false);
        }
    }

    /// The work is open again: what a session left in the tray without a natural close (the app quit, or
    /// she moved to another work) is offered now, once.
    pub(super) fn offer_left_over(&self, work_id: &str) {
        let Ok(layers) = self.layers(Some(work_id)) else {
            return;
        };
        let count = {
            let mut state = lock(&self.state);
            let Ok(_files) = store::review::lock_at(layers.lock_directory()) else {
                return;
            };
            agent::offer_tray(&mut state.store, &layers)
        };
        self.offered(work_id, count);
    }

    /// Writes the journal's entry of a conversation's end and, when `offer`, offers what waits. Whether
    /// the conversation was there to end.
    pub(super) fn end_session(&self, work_id: &str, conversation: &str, offer: bool) -> bool {
        let Ok(layers) = self.layers(Some(work_id)) else {
            return false;
        };
        let Some(work) = layers.directory(AgentLayer::Work) else {
            return false;
        };
        // A conversation nobody wrote in has nothing to close.
        if !crate::ai::chat::file(work, conversation).is_ok_and(|file| file.exists()) {
            return false;
        }
        let now = (self.now)();
        let count = {
            let mut state = lock(&self.state);
            let Ok(_files) = store::review::lock_at(layers.lock_directory()) else {
                return false;
            };
            self.journal_close(
                &mut state.store,
                work,
                &now,
                ("session end", conversation, ""),
            );
            if !offer {
                return true;
            }
            agent::offer_tray(&mut state.store, &layers)
        };
        self.offered(work_id, count);
        true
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
            ran: None,
        };
        agent::journal(store, work, &entry).noted("agent", "journal-not-written");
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
                agent::keep_tray(&mut state.store, &layers, found).noted("agent", "tray-not-kept");
            }
            let groups = agent::rejections(work, branch, events.after);
            (agent::offer_tray(&mut state.store, &layers), groups)
        };
        let _ = self
            .events
            .send(EngineEvent::TrayChanged(work_id.to_owned()));
        self.offered(work_id, count);
        if !groups.is_empty() {
            self.ask_lessons(
                work_id,
                Lessons::Close {
                    branch: branch.to_owned(),
                    groups,
                },
            );
        }
        self.ask_lessons(work_id, Lessons::Corrections);
    }

    /// What writes a review's or a check's journal entry when it ends: what it was, the part, the comments
    /// it left and how it ended when it did not end well.
    pub(super) fn review_journal(
        &self,
        target: &crate::ai::review::ReviewTarget,
        work: &Directory,
    ) -> crate::ai::review::RunJournal {
        let what = if target.discussion.is_some() {
            "reply"
        } else if target.second_reading.is_some() {
            "second reading"
        } else if target.copyedit {
            "copy-editing"
        } else if target.consistency {
            "check"
        } else {
            "review"
        };
        let (state, work, now) = (Arc::downgrade(&self.state), work.clone(), self.now.clone());
        let branch = target.branch_id.clone();
        Arc::new(move |stage, comments, ran| {
            // A run that never reached an agent (none installed, signed out, no tools) was no task.
            if never_ran(stage) {
                return;
            }
            let left = (comments > 0).then(|| format!("{comments} comments"));
            let ended = ended_of(stage);
            journal_task(
                &state,
                &work,
                &now(),
                (what, &branch, left.as_slice(), &ended),
                ran,
            );
        })
    }

    /// An agent for a task in `work` that the journal knows as `what`.
    pub(super) fn noted_agent(&self, model: Model, work: &Directory, what: &'static str) -> Agent {
        let note = self.task_note(work, what, "");
        self.agent_for(model, work).noting(note)
    }

    /// The same for a task that has no work, only the space.
    pub(super) fn noted_in_space(
        &self,
        model: Model,
        space: &Path,
        what: &'static str,
    ) -> Result<Agent, EngineError> {
        let note = self.task_note(&Directory::open(space)?, what, "");
        Ok(self.agent_in_space(model, space).noting(note))
    }

    /// What writes down that a task other than a reading ended: what it was, the part it was about and
    /// who did it.
    pub(super) fn task_note(&self, work: &Directory, what: &'static str, branch: &str) -> Note {
        let (state, work, now) = (Arc::downgrade(&self.state), work.clone(), self.now.clone());
        let branch = branch.to_owned();
        Arc::new(move |stage, ran| {
            if never_ran(stage) {
                return;
            }
            let ended = ended_of(stage);
            journal_task(&state, &work, &now(), (what, &branch, &[], &ended), ran);
        })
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
}

/// Whether a run ended before any agent was asked anything.
fn never_ran(stage: crate::payload::ReviewStage) -> bool {
    use crate::payload::ReviewStage;
    matches!(
        stage,
        ReviewStage::Missing
            | ReviewStage::Outdated
            | ReviewStage::SignedOut
            | ReviewStage::McpUnavailable
    )
}

/// How a run ended, for its journal entry; empty when it ended well.
fn ended_of(stage: crate::payload::ReviewStage) -> String {
    if stage == crate::payload::ReviewStage::Done {
        String::new()
    } else {
        format!("{stage:?}")
    }
}

/// Writes the journal entry of a task that is not a chat turn: a review, a check, a draft. The entry is a
/// courtesy: when it cannot be written, nothing else changes.
pub(super) fn journal_task(
    state: &Weak<Mutex<super::State>>,
    work: &Directory,
    at: &str,
    (what, branch, proposals, ended): (&str, &str, &[String], &str),
    ran: &Ran,
) {
    let Some(state) = state.upgrade() else {
        return;
    };
    let mut state = lock(&state);
    let Ok(_files) = store::review::lock_at(work) else {
        return;
    };
    let entry = agent::Entry {
        at,
        what,
        conversation: "",
        work: &crate::space::folder_name(work.path()),
        branch,
        tools: &[],
        proposals,
        unknown: &[],
        archive: false,
        ended,
        ran: Some(ran),
    };
    agent::journal(&mut state.store, work, &entry).noted("agent", "journal-not-written");
}
