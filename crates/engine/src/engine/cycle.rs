use std::{
    io,
    path::{Path, PathBuf},
    sync::mpsc,
};

use vivarium_core::{field, split};

use super::{Engine, EngineEvent, WorkServer, lock};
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
            plan_label: crate::kit::preparation(&self.kit).map(|config| config.plan_label),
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

    fn start_close(
        &self,
        server: &mut WorkServer,
        work_id: &str,
        branch: &str,
    ) -> Result<Option<mpsc::Receiver<ReviewStage>>, EngineError> {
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
        let model = self.model_for(Task::Close)?;
        let write = self.close_writer(&work, branch.to_owned());
        let voice = self.close_voice_writer(&work, branch.to_owned());
        let read_voice = self.close_voice_reader();
        let plan = self.close_plan(&work, branch);
        let practice = self.close_practice(&work, branch);
        let complete = self.close_completion(work, branch.to_owned());
        let (send, receive) = mpsc::channel();
        server.close = Some(ai::close::start(
            vivarium,
            ai::claude::Agent::new(self.claude.clone(), model),
            ai::close::Run {
                branch: branch.to_owned(),
                write,
                voice,
                read_voice,
                plan,
                practice,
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
        let config = crate::kit::preparation(&self.kit)?;
        let nodes = tree::scan_open(work, &self.kit);
        let at = nodes.iter().position(|node| node.id == branch)?;
        let plan = std::iter::successors(Some(at), |&index| nodes[index].parent)
            .find(|&index| nodes[index].level.id == config.plan_level)
            .map(|index| nodes[index].id.clone())?;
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

    /// The practice guide's reader and the writer of practice log entries, when the author space
    /// has a guide to read.
    fn close_practice(
        &self,
        work: &store::Directory,
        branch: &str,
    ) -> Option<(ai::close::VoiceReader, ai::close::PracticeWriter)> {
        let config = crate::kit::preparation(&self.kit)?;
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

    fn close_completion(&self, work: store::Directory, branch: String) -> ai::close::Completion {
        let weak = std::sync::Arc::downgrade(&self.state);
        Box::new(move || {
            let state = weak.upgrade().ok_or_else(missing)?;
            let mut state = lock(&state);
            let _files = store::review::lock_at(&work)?;
            Record::read(&work, &branch)?.prepare(&mut state.store)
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
        self.ensure_close_stopped()?;
        let mut state = lock(&self.state);
        let work = store::Directory::open(&state.work(work_id)?)?;
        let _files = store::review::lock_at(&work)?;
        self.close_branch(&work, branch)?;
        let mut record = Record::read(&work, branch)?;
        if saved_close(state.root()?, &record) {
            return Err(missing());
        }
        record.decide(&mut state.store, &work, branch, id, choice, (self.now)())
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
        let root = state.root()?;
        record.check_finish(saved_close(root, &record))?;
        let id = record.id().ok_or_else(missing)?;
        let mut paths = record.version_paths(work);
        paths.push(Path::new(branch).to_path_buf());
        let paths: Vec<&Path> = paths.iter().map(PathBuf::as_path).collect();
        let saved = store::record_close(root, work, &subject, branch, id, &(self.now)(), &paths)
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
        let nodes = tree::scan_open(work, &self.kit);
        let node = nodes
            .iter()
            .find(|node| {
                node.id == branch && Some(&node.level.id) == self.kit.publishable_level.as_ref()
            })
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

fn version_label(node: &tree::Node) -> String {
    let number = node
        .label
        .strip_prefix(&node.level.label)
        .unwrap_or(&node.label)
        .trim()
        .trim_matches(['(', ')']);
    format!("{} {number}", node.level.noun)
}

fn missing() -> EngineError {
    EngineError::Invalid("the branch or its close is no longer available".to_owned())
}
