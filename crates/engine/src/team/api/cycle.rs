use std::collections::BTreeSet;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::mpsc;

use vivarium_core::{field, split};

use crate::base::error::EngineError;
use crate::base::locks::lock;
use crate::base::trouble_log::Heeded;
use crate::engine::{Engine, State, lock_state};
use crate::kit;
use crate::kit::templates::root_types_of;
use crate::notebook::decisions;
use crate::store;
use crate::store::version_names::CYCLE_CLOSED;
use crate::team::api::room::Lane;
use crate::team::api::service::WorkServer;
use crate::team::assistants::{self, Task};
use crate::team::closing::{self, NewRoot, Record};
use crate::team::payload::{CloseDecision, CloseProposal, CycleClose, ReviewStage};
use crate::team::runs::{self, Ending, Errand, Launch};
use crate::team::{memory, tools};
use crate::tree;
use crate::voice::{self, preferences};
use crate::writing::event::WritingEvent;

/// A close whose version is about to be recorded: what it is made of, with the files as they were when it was made ready.
struct Finishing {
    root: PathBuf,
    work: store::Directory,
    subject: String,
    id: String,
    /// Its files, relative to the work.
    paths: Vec<PathBuf>,
    /// What those files held: a save made since still waits for a version.
    held: Vec<(PathBuf, Vec<u8>)>,
}

impl Engine {
    /// Reads the close and reconciles a decision interrupted by an earlier shutdown.
    ///
    /// # Errors
    /// If this branch cannot be closed or its saved proposals cannot be read.
    pub fn cycle_close(&self, work_id: &str, branch: &str) -> Result<CycleClose, EngineError> {
        let recorded = self.close_in_versions(work_id, branch)?;
        let mut hold = self.hold(work_id)?;
        let (state, work) = hold.parts();
        let (published, parent, version) = self.close_branch(work, branch)?;
        let keeps_versions = store::keeps(state.root()?);
        let mut record = Record::read(work, branch)?;
        record.recover(&mut state.store, work, branch)?;
        let saved = saved_close(state, recorded.as_deref(), &record);
        Ok(CycleClose {
            published,
            parent,
            version,
            keeps_versions,
            prepared: record.prepared() || saved,
            plan_label: kit::preparation(self.kit_for(work.path()))
                .map(|config| config.plan_label)
                .filter(|label| !label.is_empty()),
            proposals: record.visible_proposals(saved),
        })
    }

    /// Stops the close of a part, or the proposing of a decision's changes, and waits for its end. A stopped run prepares
    /// nothing: what it had proposed by then waits to be decided.
    pub fn stop_close(&self) {
        self.stop_run(|server| server.runs.of(&Lane::Close));
    }

    /// Starts Claude with an audited close scope and waits for that run's outcome.
    ///
    /// # Errors
    /// If the branch is no longer open or a worker cannot start.
    pub fn run_cycle_close(&self, work_id: &str, branch: &str) -> Result<ReviewStage, EngineError> {
        let Some(result) = self.start_close(work_id, branch)? else {
            return Ok(ReviewStage::Done);
        };
        result
            .recv()
            .map_err(|error| io::Error::other(error).into())
    }

    pub(crate) fn start_close(
        &self,
        work_id: &str,
        branch: &str,
    ) -> Result<Option<mpsc::Receiver<ReviewStage>>, EngineError> {
        let recorded = self.close_in_versions(work_id, branch)?;
        let mut server = self.room_for_a_run()?;
        let vivarium = server.tools(work_id)?.clone();
        let work = vivarium.directory().clone();
        let mut state = self.state();
        self.close_branch(&work, branch)?;
        open_branch(&state, work_id, branch)?;
        let _files = store::review::lock_at(&work)?;
        let record = Record::read(&work, branch)?;
        if record.prepared() || saved_close(&state, recorded.as_deref(), &record) {
            return Ok(None);
        }
        let audit = state.store.review_integrity(work.clone());
        drop(_files);
        drop(state);
        self.spawn_close(&mut server, vivarium, work, branch, audit)
            .map(Some)
    }

    fn spawn_close(
        &self,
        server: &mut WorkServer,
        vivarium: tools::Vivarium,
        work: store::Directory,
        branch: &str,
        audit: std::sync::Arc<store::ReviewIntegrity>,
    ) -> Result<mpsc::Receiver<ReviewStage>, EngineError> {
        let model = self.model_for_work(Task::Close, &work)?;
        let note = self.task_note(&work, "close", branch);
        let assistant = self.assistant_for(model, &work).noting(note);
        let write = self.close_writer(&work, branch.to_owned());
        let voice = self.close_voice_writer(&work, branch.to_owned(), assistant.ran());
        let read_voice = self.close_voice_reader(work.path());
        let plan = self.close_plan(&work, branch);
        let practice = self.close_practice(&work, branch);
        let decision = self.close_decision_writer(&work, branch.to_owned(), assistant.ran());
        let function = self.close_function(work.path(), branch);
        let discovery = self.close_discovery(work.path(), branch);
        let withdraw = self.withdrawer(branch, None);
        let before = Record::read(&work, branch)?.ids();
        let complete = self.close_completion(work, branch.to_owned(), before, assistant.ran());
        let errand = Errand::Close(closing::CloseScope {
            branch: branch.to_owned(),
            write,
            voice,
            read_voice,
            plan,
            practice,
            decision,
            readable: Vec::new(),
            function,
            discovery,
            withdraw,
        });
        let launch = Launch {
            errand,
            audit,
            ending: Ending::Completes(complete),
        };
        server.runs.start(vivarium, assistant, launch)
    }

    fn close_writer(&self, work: &store::Directory, branch: String) -> closing::CloseWriter {
        let weak = std::sync::Arc::downgrade(&self.state);
        let types = root_types_of(work.path()).to_vec();
        Box::new(move |work, change| {
            let state = weak.upgrade().ok_or_else(missing)?;
            let mut state = lock_state(&state);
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
    ) -> Option<(String, closing::PlanWriter)> {
        let kit = self.work_kit(work.path());
        let nodes = tree::scan_open(work, &kit);
        let at = nodes.iter().position(|node| node.id == branch)?;
        let plan = tree::plan_of(&nodes, at).map(|index| nodes[index].id.clone())?;
        let weak = std::sync::Arc::downgrade(&self.state);
        let (branch, path) = (branch.to_owned(), plan.clone());
        let write: closing::PlanWriter = Box::new(move |work, change| {
            let state = weak.upgrade().ok_or_else(missing)?;
            let mut state = lock_state(&state);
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
    pub(crate) fn withdrawer(
        &self,
        about: &str,
        folder: Option<&'static str>,
    ) -> closing::Withdrawer {
        let weak = std::sync::Arc::downgrade(&self.state);
        let about = about.to_owned();
        Box::new(move |work, asked| {
            let state = weak.upgrade().ok_or_else(missing)?;
            let mut state = lock_state(&state);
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
    fn close_discovery(&self, work: &std::path::Path, branch: &str) -> closing::DiscoveryWriter {
        let weak = std::sync::Arc::downgrade(&self.state);
        let branch = branch.to_owned();
        let kit = self.work_kit(work).into_owned();
        Box::new(move |work, change| {
            let state = weak.upgrade().ok_or_else(missing)?;
            let mut state = lock_state(&state);
            let _files = store::review::lock_at(work)?;
            if !work.is_current() {
                return Err(missing());
            }
            Record::read(work, &branch)?.propose_discovery(&mut state.store, work, &kit, &change)
        })
    }

    /// The writer of the proposals of what a character moves in the part that is closing. The character
    /// and the arc are resolved against the roots the work has, by name, alias or root id.
    pub(crate) fn close_function(
        &self,
        work: &std::path::Path,
        branch: &str,
    ) -> closing::FunctionWriter {
        let weak = std::sync::Arc::downgrade(&self.state);
        let branch = branch.to_owned();
        let config = kit::functions(self.kit_for(work));
        Box::new(move |work, change| {
            let state = weak.upgrade().ok_or_else(missing)?;
            let mut state = lock_state(&state);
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
    ) -> Option<(closing::VoiceReader, closing::PracticeWriter)> {
        let config = kit::preparation(self.kit_for(work.path()))?;
        let guide = std::path::PathBuf::from(&config.practice_guide);
        voice::space_of(work).ok()?.read(&guide).ok()?;
        let read: closing::VoiceReader = Box::new(move |work| {
            let bytes = voice::space_of(work)?.read(&guide)?;
            String::from_utf8(bytes).map_err(|error| io::Error::other(error).into())
        });
        let weak = std::sync::Arc::downgrade(&self.state);
        let branch = branch.to_owned();
        let write: closing::PracticeWriter = Box::new(move |work, change| {
            let state = weak.upgrade().ok_or_else(missing)?;
            let mut state = lock_state(&state);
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
    pub(crate) fn close_decision_writer(
        &self,
        work: &store::Directory,
        branch: String,
        ran: assistants::Ran,
    ) -> closing::DecisionWriter {
        let weak = std::sync::Arc::downgrade(&self.state);
        let types = root_types_of(work.path()).to_vec();
        let config = kit::decisions(self.kit_for(work.path()));
        let now = self.now.clone();
        Box::new(move |work, proposal| {
            let state = weak.upgrade().ok_or_else(missing)?;
            let mut state = lock_state(&state);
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
            let made = decisions::proposed(work, config, kind, &proposal, (&day, ran.author()))?;
            Record::read(work, &branch)?.propose_new_root(
                &mut state.store,
                work,
                NewRoot {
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
        ran: assistants::Ran,
    ) -> closing::Completion {
        let weak = std::sync::Arc::downgrade(&self.state);
        Box::new(move || {
            let state = weak.upgrade().ok_or_else(missing)?;
            let mut state = lock_state(&state);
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
    pub(crate) fn decide_close(
        &self,
        (work_id, branch): (&str, &str),
        id: &str,
        choice: CloseDecision,
        from_phone: bool,
    ) -> Result<(), EngineError> {
        self.ensure_close_stopped()?;
        let recorded = self.close_in_versions(work_id, branch)?;
        let mut hold = self.hold(work_id)?;
        let (state, work) = hold.parts();
        self.close_branch(work, branch)?;
        let mut record = Record::read(work, branch)?;
        if saved_close(state, recorded.as_deref(), &record) {
            return Err(missing());
        }
        let learning = self.learning_of(&record, id, &choice, branch);
        record.decide(&mut state.store, work, branch, id, choice, (self.now)())?;
        take_in(state, work, branch, from_phone);
        keep_learning(state, learning);
        let work = work.clone();
        drop(hold);
        self.refresh_mentions(work.path(), work_id);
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

    /// What the author's own hand on a proposal teaches: their edit before accepting, or the reason
    /// they gave for rejecting it.
    pub(crate) fn correction(
        &self,
        proposal: &CloseProposal,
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
        let recorded = self.close_in_versions(work_id, branch)?;
        let close = self.ready_to_finish(work_id, branch, recorded.as_deref())?;
        self.record_the_close(&close, branch)?;
        self.tell(WritingEvent::VersionsChanged);
        drop(_recording);
        self.after_part_closed(work_id, branch);
        Ok(())
    }

    /// The id of the close in the record of `branch`, when a version holds it already. Git is asked with nothing held: what asks
    /// this then checks under its locks that the record is still that close.
    fn close_in_versions(
        &self,
        work_id: &str,
        branch: &str,
    ) -> Result<Option<String>, EngineError> {
        let (root, work) = {
            let state = self.state();
            (state.root()?.to_path_buf(), state.work(work_id)?)
        };
        // A record that cannot be read is for whoever asked to say so.
        let record = store::Directory::open(&work).and_then(|work| Record::read(&work, branch));
        let id = record
            .ok()
            .and_then(|record| record.id().map(str::to_owned));
        Ok(id.filter(|id| store::close_saved(&root, id)))
    }

    /// Writes what the close writes before its version, and gives what the version is made of. Its proposals take no decision from
    /// here on, so that it can be recorded with nothing held.
    fn ready_to_finish(
        &self,
        work_id: &str,
        branch: &str,
        recorded: Option<&str>,
    ) -> Result<Finishing, EngineError> {
        let mut hold = self.hold(work_id)?;
        let (state, work) = hold.parts();
        let (_, _, subject) = self.close_branch(work, branch)?;
        let mut record = Record::read(work, branch)?;
        record.recover(&mut state.store, work, branch)?;
        let root = state.root()?.to_path_buf();
        let saved_before = saved_close(state, recorded, &record);
        record.check_finish(saved_before)?;
        let id = record.id().ok_or_else(missing)?.to_owned();
        // The records the close writes belong to its own version, so they are written first.
        if !saved_before {
            self.journal_part_closed(&mut state.store, work, (&id, branch));
        }
        let mut paths = record.version_paths(work);
        paths.push(Path::new(branch).to_path_buf());
        paths.extend(memory::close_records(work, &(self.now)()));
        let held = paths
            .iter()
            .filter_map(|path| Some((work.path().join(path), work.read(path).ok()?)))
            .collect();
        state.closing.insert(id.clone());
        Ok(Finishing {
            root,
            work: work.clone(),
            subject,
            id,
            paths,
            held,
        })
    }

    /// Records the version of the close, and lets what it holds wait for no other one.
    fn record_the_close(&self, close: &Finishing, branch: &str) -> Result<(), EngineError> {
        let paths: Vec<&Path> = close.paths.iter().map(PathBuf::as_path).collect();
        let saved = store::record_close(
            &close.root,
            &close.work,
            &close.subject,
            branch,
            &close.id,
            &(self.now)(),
            &paths,
        );
        let mut state = self.state();
        let Some(saved) = saved else {
            state.closing.remove(&close.id);
            let why = "the named version could not be saved".to_owned();
            return Err(EngineError::SaveFailed(why));
        };
        if saved {
            for (path, bytes) in &close.held {
                state.store.versioned_as(path, bytes);
            }
        }
        Ok(())
    }

    pub(crate) fn ensure_close_stopped(&self) -> Result<(), EngineError> {
        if lock(&self.server)
            .runs
            .of(&Lane::Close)
            .is_some_and(runs::MonitoredRun::active)
        {
            return Err(EngineError::Busy);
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
            format!("{CYCLE_CLOSED}{name}"),
        ))
    }
}

/// The open part follows what a decision wrote in it, except the one the desktop shows when a phone decided: its editor is told.
fn take_in(state: &mut State, work: &store::Directory, branch: &str, from_phone: bool) {
    let on_the_desktop = state.open.as_ref().is_some_and(|open| !open.for_phone);
    if !(from_phone && on_the_desktop) {
        state.take_in(work, Path::new(branch));
    }
}

fn open_branch(state: &State, work_id: &str, branch: &str) -> Result<(), EngineError> {
    state
        .opened(work_id, branch)
        .map(drop)
        .map_err(|_| missing())
}

/// Whether the close of `record` is saved: git said so of this very one, or its version is being recorded here.
fn saved_close(state: &State, recorded: Option<&str>, record: &Record) -> bool {
    record
        .id()
        .is_some_and(|id| recorded == Some(id) || state.closing.contains(id))
}

/// How a version names the branch it closes: its type's noun, its number and its title, never parsed
/// back out of its label.
fn version_label(node: &tree::Node) -> String {
    node.reference()
}

fn missing() -> EngineError {
    EngineError::Invalid("the branch or its close is no longer available".to_owned())
}

/// Writes down the proposal a correction makes. It is one the author may never see, so a failure
/// here never undoes the decision.
fn keep_learning(state: &mut State, learning: Option<vivarium_core::Learning>) {
    let Some(learning) = learning else { return };
    if let Ok(root) = state.root().map(Path::to_path_buf) {
        preferences::learn(&mut state.store, &root, &learning)
            .noted("cycle", "preferences-not-learnt");
    }
}
