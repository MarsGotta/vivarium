use crate::trouble_log::Heeded;
use std::{
    collections::BTreeSet,
    io,
    path::{Path, PathBuf},
    sync::mpsc,
};

use vivarium_core::{field, split};

use super::{Engine, EngineEvent, WorkServer, lock};
use crate::agent;
use crate::ai;
use crate::error::EngineError;
use crate::payload::{CloseDecision, CycleClose, ReviewStage};
use crate::roots::proposals::Record;
use crate::settings::Task;
use crate::{store, tree};

impl Engine {
    /// Reads the close and reconciles a decision interrupted by an earlier shutdown.
    ///
    /// # Errors
    /// If this branch cannot be closed or its saved proposals cannot be read.
    pub fn cycle_close(&self, work_id: &str, branch: &str) -> Result<CycleClose, EngineError> {
        let mut state = lock(&self.state);
        let work = store::Directory::open(&state.work(work_id)?)?;
        let _files = store::review::lock_at(&work)?;
        let (published, parent, version) = self.close_branch(&work, branch)?;
        let keeps_versions = store::keeps(state.root()?);
        let mut record = Record::read(&work, branch)?;
        record.recover(&mut state.store, &work, branch)?;
        let saved = saved_close(state.root()?, &record);
        Ok(CycleClose {
            published,
            parent,
            version,
            keeps_versions,
            prepared: record.prepared() || saved,
            plan_label: crate::kit::preparation(self.kit_for(work.path()))
                .map(|config| config.plan_label)
                .filter(|label| !label.is_empty()),
            proposals: record.visible_proposals(saved),
        })
    }

    /// Starts Claude with an audited close scope and waits for that run's outcome.
    ///
    /// # Errors
    /// If the branch is no longer open or a worker cannot start.
    pub fn run_cycle_close(&self, work_id: &str, branch: &str) -> Result<ReviewStage, EngineError> {
        let result = {
            let mut server = lock(&self.server);
            self.start_close(&mut server, work_id, branch)?
        };
        let Some(result) = result else {
            return Ok(ReviewStage::Done);
        };
        result
            .recv()
            .map_err(|error| io::Error::other(error).into())
    }

    pub(super) fn start_close(
        &self,
        server: &mut WorkServer,
        work_id: &str,
        branch: &str,
    ) -> Result<Option<mpsc::Receiver<ReviewStage>>, EngineError> {
        // What she starts comes first: a preference run in progress steps aside and waits for it.
        server.yield_lessons();
        let vivarium = self.close_server(server, work_id)?;
        let work = vivarium.directory().clone();
        let mut state = lock(&self.state);
        self.close_branch(&work, branch)?;
        open_branch(&state, work_id, branch)?;
        let _files = store::review::lock_at(&work)?;
        let record = Record::read(&work, branch)?;
        if record.prepared() || saved_close(state.root()?, &record) {
            return Ok(None);
        }
        let audit = state.store.review_integrity(work.clone());
        drop(state);
        self.spawn_close(server, vivarium, work, branch, audit)
            .map(Some)
    }

    fn spawn_close(
        &self,
        server: &mut WorkServer,
        vivarium: ai::Vivarium,
        work: store::Directory,
        branch: &str,
        audit: std::sync::Arc<store::ReviewIntegrity>,
    ) -> Result<mpsc::Receiver<ReviewStage>, EngineError> {
        let model = self.model_for_work(Task::Close, &work)?;
        let note = self.task_note(&work, "close", branch);
        let agent = self.agent_for(model, &work).noting(note);
        let write = self.close_writer(&work, branch.to_owned());
        let voice = self.close_voice_writer(&work, branch.to_owned(), agent.ran());
        let read_voice = self.close_voice_reader(work.path());
        let plan = self.close_plan(&work, branch);
        let practice = self.close_practice(&work, branch);
        let decision = self.close_decision_writer(&work, branch.to_owned(), agent.ran());
        let function = self.close_function(work.path(), branch);
        let discovery = self.close_discovery(work.path(), branch);
        let withdraw = self.withdrawer(branch, None);
        let before = Record::read(&work, branch)?.ids();
        let complete = self.close_completion(work, branch.to_owned(), before, agent.ran());
        let (send, receive) = mpsc::channel();
        server.close = Some(ai::close::start(
            vivarium,
            agent,
            ai::close::Run {
                branch: branch.to_owned(),
                write,
                voice,
                read_voice,
                plan,
                practice,
                decision,
                function,
                discovery,
                withdraw,
                complete,
                audit,
                result: send,
            },
        )?);
        Ok(receive)
    }

    fn close_server(
        &self,
        server: &WorkServer,
        work_id: &str,
    ) -> Result<ai::Vivarium, EngineError> {
        if self.claude.stopping() || !server.can_start_run(work_id) {
            return Err(EngineError::Invalid(
                "an editorial run is already active or the work has closed".to_owned(),
            ));
        }
        server.vivarium.clone().ok_or_else(missing)
    }

    fn close_writer(&self, work: &store::Directory, branch: String) -> ai::close::Writer {
        let weak = std::sync::Arc::downgrade(&self.state);
        let types = self.root_types_for(work.path()).to_vec();
        Box::new(move |work, change| {
            let state = weak.upgrade().ok_or_else(missing)?;
            let mut state = lock(&state);
            let _files = store::review::lock_at(work)?;
            if !work.is_current() {
                return Err(missing());
            }
            Record::read(work, &branch)?.propose(&mut state.store, work, change, &types)
        })
    }

    /// The plan of the part's episode, by the level the kit says holds the plan, with the writer of
    /// its proposals.
    fn close_plan(
        &self,
        work: &store::Directory,
        branch: &str,
    ) -> Option<(String, ai::close::PlanWriter)> {
        let kit = self.work_kit(work.path());
        let nodes = tree::scan_open(work, &kit);
        let at = nodes.iter().position(|node| node.id == branch)?;
        let plan = tree::plan_of(&nodes, at).map(|index| nodes[index].id.clone())?;
        let weak = std::sync::Arc::downgrade(&self.state);
        let (branch, path) = (branch.to_owned(), plan.clone());
        let write: ai::close::PlanWriter = Box::new(move |work, change| {
            let state = weak.upgrade().ok_or_else(missing)?;
            let mut state = lock(&state);
            let _files = store::review::lock_at(work)?;
            if !work.is_current() {
                return Err(missing());
            }
            Record::read(work, &branch)?.propose_plan(&mut state.store, work, &path, change)
        });
        Some((plan, write))
    }

    /// What takes back a proposal of the run about `about`, a part that closes or, with the folder its record is
    /// in, a decision that is carried through.
    pub(super) fn withdrawer(
        &self,
        about: &str,
        folder: Option<&'static str>,
    ) -> ai::close::Withdrawer {
        let weak = std::sync::Arc::downgrade(&self.state);
        let about = about.to_owned();
        Box::new(move |work, asked| {
            let state = weak.upgrade().ok_or_else(missing)?;
            let mut state = lock(&state);
            let _files = store::review::lock_at(work)?;
            if !work.is_current() {
                return Err(missing());
            }
            let mut record = match folder {
                Some(folder) => Record::read_in(work, &about, folder)?,
                None => Record::read(work, &about)?,
            };
            record.withdraw(&mut state.store, &asked.id)
        })
    }

    /// The writer of the proposals of who finds something out in the part.
    fn close_discovery(&self, work: &std::path::Path, branch: &str) -> ai::close::DiscoveryWriter {
        let weak = std::sync::Arc::downgrade(&self.state);
        let branch = branch.to_owned();
        let kit = self.work_kit(work).into_owned();
        Box::new(move |work, change| {
            let state = weak.upgrade().ok_or_else(missing)?;
            let mut state = lock(&state);
            let _files = store::review::lock_at(work)?;
            if !work.is_current() {
                return Err(missing());
            }
            Record::read(work, &branch)?.propose_discovery(&mut state.store, work, &kit, &change)
        })
    }

    /// The writer of the proposals of what a character moves in the part that is closing. The character
    /// and the arc are resolved against the roots the work has, by name, alias or root id.
    pub(super) fn close_function(
        &self,
        work: &std::path::Path,
        branch: &str,
    ) -> ai::close::FunctionWriter {
        let weak = std::sync::Arc::downgrade(&self.state);
        let branch = branch.to_owned();
        let config = crate::kit::functions(self.kit_for(work));
        Box::new(move |work, change| {
            let state = weak.upgrade().ok_or_else(missing)?;
            let mut state = lock(&state);
            let _files = store::review::lock_at(work)?;
            if !work.is_current() {
                return Err(missing());
            }
            Record::read(work, &branch)?.propose_function(&mut state.store, work, &config, change)
        })
    }

    /// The practice guide's reader and the writer of practice log entries, when the author space
    /// has a guide to read.
    fn close_practice(
        &self,
        work: &store::Directory,
        branch: &str,
    ) -> Option<(ai::close::VoiceReader, ai::close::PracticeWriter)> {
        let config = crate::kit::preparation(self.kit_for(work.path()))?;
        let guide = std::path::PathBuf::from(&config.practice_guide);
        crate::voice::space_of(work).ok()?.read(&guide).ok()?;
        let read: ai::close::VoiceReader = Box::new(move |work| {
            let bytes = crate::voice::space_of(work)?.read(&guide)?;
            String::from_utf8(bytes).map_err(|error| io::Error::other(error).into())
        });
        let weak = std::sync::Arc::downgrade(&self.state);
        let branch = branch.to_owned();
        let write: ai::close::PracticeWriter = Box::new(move |work, change| {
            let state = weak.upgrade().ok_or_else(missing)?;
            let mut state = lock(&state);
            let _files = store::review::lock_at(work)?;
            if !work.is_current() {
                return Err(missing());
            }
            Record::read(work, &branch)?.propose_practice(
                &mut state.store,
                &config.practice_log,
                &config.practice_log_title,
                &change.entry,
            )
        });
        Some((read, write))
    }

    /// Keeps a decision the close proposes as a root the author may accept, made in the kit's own words.
    pub(super) fn close_decision_writer(
        &self,
        work: &store::Directory,
        branch: String,
        ran: ai::Ran,
    ) -> ai::close::DecisionWriter {
        let weak = std::sync::Arc::downgrade(&self.state);
        let types = self.root_types_for(work.path()).to_vec();
        let config = crate::kit::decisions(self.kit_for(work.path()));
        let now = self.now.clone();
        Box::new(move |work, proposal| {
            let state = weak.upgrade().ok_or_else(missing)?;
            let mut state = lock(&state);
            let _files = store::review::lock_at(work)?;
            if !work.is_current() {
                return Err(missing());
            }
            let config = config.as_ref().ok_or_else(missing)?;
            let kind = types
                .iter()
                .find(|kind| kind.id == config.decision_type)
                .ok_or_else(missing)?;
            let day = now();
            let made =
                crate::decisions::proposed(work, config, kind, &proposal, (&day, ran.author()))?;
            Record::read(work, &branch)?.propose_new_root(
                &mut state.store,
                work,
                crate::roots::proposals::NewRoot {
                    path: &made.path,
                    title: &made.title,
                    type_label: &kind.label,
                    summary: &made.summary,
                    text: &made.text,
                },
            )
        })
    }

    fn close_completion(
        &self,
        work: store::Directory,
        branch: String,
        before: BTreeSet<String>,
        ran: ai::Ran,
    ) -> ai::close::Completion {
        let weak = std::sync::Arc::downgrade(&self.state);
        Box::new(move || {
            let state = weak.upgrade().ok_or_else(missing)?;
            let mut state = lock(&state);
            let _files = store::review::lock_at(&work)?;
            let mut record = Record::read(&work, &branch)?;
            record.sign(&before, ran.signature());
            record.prepare(&mut state.store)
        })
    }

    /// Applies or rejects an individual proposal through the store.
    ///
    /// # Errors
    /// If the proposal is no longer pending, its quote changed, or the decision could not be saved.
    pub fn decide_cycle_close(
        &self,
        work_id: &str,
        branch: &str,
        id: &str,
        choice: CloseDecision,
    ) -> Result<(), EngineError> {
        self.decide_close((work_id, branch), id, choice, false)
    }

    /// The same, asked on the desktop or on a phone. A decision may write in the part itself: the desktop's screen reads the part
    /// again after its own, and is told of a phone's as of any change made behind its editor.
    pub(super) fn decide_close(
        &self,
        (work_id, branch): (&str, &str),
        id: &str,
        choice: CloseDecision,
        from_phone: bool,
    ) -> Result<(), EngineError> {
        self.ensure_close_stopped()?;
        let mut state = lock(&self.state);
        let work = store::Directory::open(&state.work(work_id)?)?;
        let _files = store::review::lock_at(&work)?;
        self.close_branch(&work, branch)?;
        let mut record = Record::read(&work, branch)?;
        if saved_close(state.root()?, &record) {
            return Err(missing());
        }
        let learning = self.learning_of(&record, id, &choice, branch);
        record.decide(&mut state.store, &work, branch, id, choice, (self.now)())?;
        take_in(&mut state, (work_id, branch), from_phone);
        self.keep_learning(&mut state, learning);
        Ok(())
    }

    /// What deciding the proposal `id` this way teaches, when it teaches anything.
    fn learning_of(
        &self,
        record: &Record,
        id: &str,
        choice: &CloseDecision,
        branch: &str,
    ) -> Option<vivarium_core::Learning> {
        let proposal = record
            .proposals()?
            .iter()
            .find(|item| item.id == id && item.voice.is_none())?;
        self.correction(proposal, choice, branch)
    }

    /// Writes down the proposal a correction makes. It is one the author may never see, so a failure
    /// here never undoes the decision.
    fn keep_learning(&self, state: &mut super::State, learning: Option<vivarium_core::Learning>) {
        let Some(learning) = learning else { return };
        if let Ok(root) = state.root().map(Path::to_path_buf) {
            super::preferences::learn(&mut state.store, &root, &learning)
                .noted("cycle", "preferences-not-learnt");
        }
    }

    /// What the author's own hand on a proposal teaches: their edit before accepting, or the reason
    /// they gave for rejecting it.
    pub(super) fn correction(
        &self,
        proposal: &crate::payload::CloseProposal,
        choice: &CloseDecision,
        branch: &str,
    ) -> Option<vivarium_core::Learning> {
        let (after, reason) = match choice {
            CloseDecision::Accept {
                edited: Some(edited),
            } if proposal.found.is_none()
                && !edited.trim().is_empty()
                && *edited != proposal.replacement =>
            {
                (edited.clone(), String::new())
            }
            CloseDecision::Reject {
                reason: Some(reason),
            } if !reason.trim().is_empty() => (proposal.quote.clone(), reason.clone()),
            _ => return None,
        };
        Some(vivarium_core::Learning {
            scene: String::new(),
            before: proposal.replacement.clone(),
            after,
            reason,
            date: self.today(),
            origin: format!("Cierre de {branch}"),
        })
    }

    /// Publishes the work's named close version, or finds the earlier publication of that same close.
    ///
    /// # Errors
    /// If the branch cannot close or the space cannot record a git version.
    pub fn finish_cycle_close(&self, work_id: &str, branch: &str) -> Result<(), EngineError> {
        self.ensure_close_stopped()?;
        let _recording = lock(&self.recording);
        let mut state = lock(&self.state);
        let work = store::Directory::open(&state.work(work_id)?)?;
        let _files = store::review::lock_at(&work)?;
        self.finish_in_work(&mut state, &work, branch)?;
        let _ = self.events.send(EngineEvent::VersionsChanged);
        drop(_files);
        drop(state);
        drop(_recording);
        self.after_part_closed(work_id, branch);
        Ok(())
    }

    fn finish_in_work(
        &self,
        state: &mut super::State,
        work: &store::Directory,
        branch: &str,
    ) -> Result<(), EngineError> {
        let (_, _, subject) = self.close_branch(work, branch)?;
        let mut record = Record::read(work, branch)?;
        record.recover(&mut state.store, work, branch)?;
        let root = state.root()?.to_path_buf();
        let saved_before = saved_close(&root, &record);
        record.check_finish(saved_before)?;
        let id = record.id().ok_or_else(missing)?.to_owned();
        // The records the close writes belong to its own version, so they are written first.
        if !saved_before {
            self.journal_part_closed(&mut state.store, work, (&id, branch));
        }
        let mut paths = record.version_paths(work);
        paths.push(Path::new(branch).to_path_buf());
        paths.extend(agent::close_records(work, &(self.now)()));
        let paths: Vec<&Path> = paths.iter().map(PathBuf::as_path).collect();
        let saved = store::record_close(&root, work, &subject, branch, &id, &(self.now)(), &paths)
            .ok_or_else(|| {
                EngineError::SaveFailed("the named version could not be saved".to_owned())
            })?;
        if saved {
            state.store.versioned_paths(work.path(), &paths);
        }
        Ok(())
    }

    fn ensure_close_stopped(&self) -> Result<(), EngineError> {
        if lock(&self.server)
            .close
            .as_ref()
            .is_some_and(ai::review::AgentRun::active)
        {
            return Err(EngineError::Invalid(
                "the cycle close is still preparing its proposals".to_owned(),
            ));
        }
        Ok(())
    }

    fn close_branch(
        &self,
        work: &store::Directory,
        branch: &str,
    ) -> Result<(Option<String>, Option<String>, String), EngineError> {
        let kit = self.work_kit(work.path());
        let nodes = tree::scan_open(work, &kit);
        let node = nodes
            .iter()
            .find(|node| node.id == branch && kit.is_publishable(&node.level.id))
            .ok_or_else(missing)?;
        let source = String::from_utf8(work.read(Path::new(branch))?).map_err(io::Error::other)?;
        // A part that is still a draft may be closed too (owner decision 2026-12-11): it has no
        // publication day, and the version still says which part the cycle closed.
        let parent = node.parent.and_then(|index| nodes.get(index));
        let name = parent.map_or_else(
            || version_label(node),
            |p| format!("{}, {}", version_label(p), version_label(node)),
        );
        Ok((
            field(split(&source).front, "x-vivarium-published"),
            parent.map(|p| p.label.clone()),
            format!("Ciclo cerrado: {name}"),
        ))
    }
}

/// Takes in what the part's file holds when the close wrote it (what a character moves goes into the
/// part's own front matter), so that the next save of the editor is not taken for an outside edit.
pub(super) fn resync_open(state: &mut super::State, work_id: &str, branch: &str) {
    let Some(open) = state
        .open
        .as_mut()
        .filter(|open| open.work_id == work_id && open.branch_id == branch)
    else {
        return;
    };
    let Some(source) = std::fs::read(&open.path)
        .ok()
        .and_then(|bytes| String::from_utf8(bytes).ok())
    else {
        return;
    };
    let revision = store::hash(source.as_bytes());
    if revision == open.hash {
        return;
    }
    let Ok(stamp) = store::Stamp::of(&open.path) else {
        return;
    };
    open.document = open.document.resplice(source).into();
    open.hash = revision;
    open.stamp = stamp;
}

/// The open part follows what a decision wrote in it, except the one the desktop shows when a phone decided: its editor is told.
fn take_in(state: &mut super::State, (work_id, branch): (&str, &str), from_phone: bool) {
    let on_the_desktop = state.open.as_ref().is_some_and(|open| !open.for_phone);
    if !(from_phone && on_the_desktop) {
        resync_open(state, work_id, branch);
    }
}

fn open_branch(state: &super::State, work_id: &str, branch: &str) -> Result<(), EngineError> {
    state
        .open
        .as_ref()
        .filter(|open| open.work_id == work_id && open.branch_id == branch)
        .map(|_| ())
        .ok_or_else(missing)
}

fn saved_close(root: &Path, record: &Record) -> bool {
    record.id().is_some_and(|id| store::close_saved(root, id))
}

/// How a version names the branch it closes: its type's noun, its number and its title, never parsed
/// back out of its label.
fn version_label(node: &tree::Node) -> String {
    node.reference()
}

fn missing() -> EngineError {
    EngineError::Invalid("the branch or its close is no longer available".to_owned())
}
