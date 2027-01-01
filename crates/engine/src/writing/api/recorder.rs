//! Records what waits for a version, one recording at a time: after the author's pause without typing, or when a command asks.
//! The engine's state is never held while git runs.

use std::path::{Path, PathBuf};
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex, Weak};
use std::thread;
use std::time::Duration;

use crate::base::error::EngineError;
use crate::base::locks::lock;
use crate::base::trouble_log::{Level, Line, note};
use crate::engine::{Engine, EngineEvent, State, lock_state};
use crate::store::{self, Directory, Moment, Outcome, SavedFile};
use crate::writing::event::WritingEvent;

/// A file a deletion takes, with the bytes it holds.
type Taken = (PathBuf, Vec<u8>);

/// How often the engine looks at whether the author's pause has made a version due.
const VERSION_POLL: Duration = Duration::from_secs(1);

/// Starts the thread that records a version after each pause.
pub(crate) fn start(
    state: &Arc<Mutex<State>>,
    recording: &Arc<Mutex<()>>,
    events: &Sender<EngineEvent>,
) -> std::io::Result<()> {
    let (state, recording) = (Arc::downgrade(state), Arc::clone(recording));
    let events = events.clone();
    thread::Builder::new()
        .name("vivarium-versions".to_owned())
        .spawn(move || version_after_pauses(&state, &recording, &events))?;
    Ok(())
}

impl State {
    /// The files waiting for a version when `moment` has come, with the folder of the space.
    pub(crate) fn due(&mut self, moment: Moment) -> Option<(PathBuf, Vec<SavedFile>, bool)> {
        let root = self.launch.space().ok()?.to_path_buf();
        let (files, expected) = self.store.take(moment)?;
        Some((root, files, expected))
    }
}

/// Records a version each time the author's saved changes have had their pause without typing.
fn version_after_pauses(
    state: &Weak<Mutex<State>>,
    recording: &Mutex<()>,
    events: &Sender<EngineEvent>,
) {
    loop {
        thread::sleep(VERSION_POLL);
        let Some(state) = state.upgrade() else { return };
        let _one_at_a_time = lock(recording);
        record_after_pause(&state, events);
    }
}

/// Records what the author's pause has made due and, with her away, packs what the versions have left loose. Whoever calls
/// this holds the lock that keeps recordings one at a time.
fn record_after_pause(state: &Mutex<State>, events: &Sender<EngineEvent>) -> Outcome {
    let outcome = record_due(state, events, Moment::AfterPause);
    if outcome.is_recorded() {
        let root = lock_state(state).launch.space().map(Path::to_path_buf);
        if let Ok(root) = root {
            store::pack(&root);
        }
    }
    outcome
}

/// Records what waits for a version, when `moment` has come. Git refusing is no loss, and the
/// engine goes on: what waited waits for another pause.
///
/// The engine's state is not held while git runs, so the author can save meanwhile, and it is not
/// held either when a refusal is noted: a refused version never keeps the engine to itself.
pub(crate) fn record_when_due(
    state: &Mutex<State>,
    recording: &Mutex<()>,
    events: &Sender<EngineEvent>,
    moment: Moment,
) -> Outcome {
    let _one_at_a_time = lock(recording);
    record_due(state, events, moment)
}

/// Whoever calls this holds the lock that keeps recordings one at a time.
pub(crate) fn record_due(
    state: &Mutex<State>,
    events: &Sender<EngineEvent>,
    moment: Moment,
) -> Outcome {
    let due = lock_state(state).due(moment);
    let Some((root, files, expected)) = due else {
        return Outcome::Nothing;
    };
    keep(state, events, &root, &files, expected)
}

/// Records the saved bytes into a version. Git refusing is no loss: the files go on
/// waiting for another pause. Whoever calls this holds the lock that keeps recordings one at a time.
fn keep(
    state: &Mutex<State>,
    events: &Sender<EngineEvent>,
    root: &Path,
    files: &[SavedFile],
    expected: bool,
) -> Outcome {
    let (outcome, left_out) = store::record_batch(root, files, expected);
    // A refusal that has lasted is news for the health too, and no file of the author's changes with it.
    let news = {
        let mut state = lock_state(state);
        if outcome == Outcome::Failed {
            let line = Line::new("versions", "not-recorded").code("git-refused");
            note(
                Level::Error,
                line.num("files", u32::try_from(files.len()).unwrap_or(u32::MAX)),
            );
            state.store.retry(files);
        } else {
            state.store.answered(outcome.is_recorded(), left_out);
        }
        outcome.is_recorded() || state.store.refused()
    };
    if news {
        let _ = events.send(WritingEvent::VersionsChanged.into());
    }
    outcome
}

impl Engine {
    /// Records now a version of what the store saved and no version holds yet: the app is quitting.
    pub fn record_version(&self) {
        self.version(Moment::Now);
    }

    /// Records now what was saved and is in no version yet, before a version is put back. Whoever calls
    /// this holds the lock that keeps recordings one at a time.
    pub(crate) fn record_waiting(&self) -> Result<(), EngineError> {
        let due = self.state().due(Moment::Now);
        if let Some((root, files, expected)) = due
            && keep(&self.state, &self.events, &root, &files, expected) == Outcome::Failed
        {
            return Err(EngineError::SaveFailed(
                "the text that is in no version yet could not be put in one".to_owned(),
            ));
        }
        Ok(())
    }

    /// Puts what a deletion takes, as `read` finds it under the locks of the work, in a version before anything is deleted,
    /// and gives it back.
    ///
    /// # Errors
    /// What `read` refuses, and when the space keeps no versions or git does not take the copy. Nothing may be deleted then.
    pub(crate) fn keep_before_deleting(
        &self,
        work_id: &str,
        read: impl FnOnce(&State, &Directory) -> Result<Vec<Taken>, EngineError>,
    ) -> Result<Vec<Taken>, EngineError> {
        let taken = {
            let mut hold = self.hold(work_id)?;
            let (state, work) = hold.parts();
            let taken = read(state, work)?;
            if !store::keeps(state.root()?) {
                return Err(EngineError::Invalid(
                    "this space keeps no versions, so nothing is deleted".to_owned(),
                ));
            }
            state.store.keep_copies(work, &taken);
            taken
        };
        match self.version(Moment::Now) {
            Outcome::Failed => Err(EngineError::SaveFailed(
                "a copy could not be put in the history".to_owned(),
            )),
            _ => Ok(taken),
        }
    }

    /// Records what waits for a version when `moment` has come.
    pub(crate) fn version(&self, moment: Moment) -> Outcome {
        record_when_due(&self.state, &self.recording, &self.events, moment)
    }

    /// Ends the pause without typing and records what waited for it. The engine's own round looks for a pause that is over at any
    /// time: the lock of the recordings is held from before the pause ends, so that round never takes what the test records.
    #[cfg(test)]
    pub(crate) fn version_once_paused(&self) -> Outcome {
        let _one_at_a_time = lock(&self.recording);
        self.state().store.finish_pause();
        record_after_pause(&self.state, &self.events)
    }
}
