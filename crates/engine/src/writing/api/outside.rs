//! What is kept when another program changes the open branch: the other program's bytes go into a
//! version before anything reloads them, and so does the author's text that was typed and not saved
//! when the author is asked which to keep. Whichever the author picks, the other is in a version.

use std::path::Path;
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex, Weak};
use std::thread;
use std::time::Duration;

use crate::base::error::EngineError;
use crate::base::locks::lock;
use crate::base::trouble_log::{Level, Line, note};
use crate::engine::{Engine, EngineEvent, State, lock_state};
use crate::store::version_names::{OUTSIDE, UNSAVED};
use crate::store::{self, Moment};
use crate::team::tools::Now;
use crate::text::payload::BlockEdit;
use crate::writing::api::recorder::record_due;
use crate::writing::event::WritingEvent;
use crate::writing::open_part::Open;
use crate::writing::payload::OutsideChange;

/// How often the open branch's file is looked at for changes made by other programs.
const POLL: Duration = Duration::from_millis(300);

/// Starts the thread that watches the open part.
pub(crate) fn start(
    state: &Arc<Mutex<State>>,
    recording: &Arc<Mutex<()>>,
    events: &Sender<EngineEvent>,
    now: &Now,
) -> std::io::Result<()> {
    let (state, recording) = (Arc::downgrade(state), Arc::clone(recording));
    let (events, now) = (events.clone(), Arc::clone(now));
    thread::Builder::new()
        .name("vivarium-watch".to_owned())
        .spawn(move || watch(&state, &recording, &events, &now))?;
    Ok(())
}

fn watch(
    state: &Weak<Mutex<State>>,
    recording: &Mutex<()>,
    events: &Sender<EngineEvent>,
    now: &Now,
) {
    loop {
        thread::sleep(POLL);
        let Some(strong) = state.upgrade() else {
            return;
        };
        let change = lock_state(&strong)
            .open
            .as_mut()
            .and_then(Open::outside_change);
        drop(strong);
        if let Some(change) = &change {
            let line = Line::new("file", "changed-outside").id("work", &change.work_id);
            note(Level::Info, line.id("branch", &change.branch_id));
        }
        if let Some(change) = change
            && !tell(state, recording, events, now, change)
        {
            return;
        }
    }
}

/// Puts the file as another program left it into a version. A space that keeps no versions has
/// nowhere to put it, and then nothing is recorded and nothing is lost that was not already.
pub(crate) fn keep_outside(
    state: &Weak<Mutex<State>>,
    recording: &Mutex<()>,
    events: &Sender<EngineEvent>,
    now: &Now,
    change: &OutsideChange,
) {
    let _one_at_a_time = lock(recording);
    let Some(state) = state.upgrade() else { return };
    // What she saved goes first: recorded later, it would end the history with older words.
    record_due(&state, events, Moment::Now);
    let found = {
        let state = lock_state(&state);
        state
            .root()
            .and_then(|root| Ok((root.to_path_buf(), state.work(&change.work_id)?)))
    };
    let Ok((root, path)) = found else { return };
    let Ok(work) = store::Directory::open(&path) else {
        return;
    };
    let file = Path::new(&change.branch_id);
    // The lock of the files is for the read alone: her saves go on while git records what was there.
    let Ok(files) = store::review::lock_at(&work) else {
        return;
    };
    let Ok(bytes) = work.read(file) else { return };
    drop(files);
    let recorded = store::record_with(&root, &work, file, OUTSIDE, &now(), Some(bytes));
    if recorded.is_some() {
        let _ = events.send(WritingEvent::VersionsChanged.into());
    }
}

/// Keeps what another program left in the open branch, before anything reloads it, and tells the desktop. Whether anybody hears.
pub(crate) fn tell(
    state: &Weak<Mutex<State>>,
    recording: &Mutex<()>,
    events: &Sender<EngineEvent>,
    now: &Now,
    change: OutsideChange,
) -> bool {
    keep_outside(state, recording, events, now, &change);
    events
        .send(WritingEvent::PartChangedOutside(change).into())
        .is_ok()
}

impl Engine {
    /// Puts the author's unsaved text into a version, without writing the file. The author is being
    /// asked which version to keep, and the one not picked must not be lost.
    ///
    /// Returns whether a version was recorded: not when the space keeps none or none could be made.
    ///
    /// # Errors
    /// When the branch is not the open one, or its text cannot be written so that it reads back as typed.
    pub fn keep_unsaved_text(
        &self,
        work_id: &str,
        branch_id: &str,
        edits: Vec<BlockEdit>,
    ) -> Result<bool, EngineError> {
        let _recording = lock(&self.recording);
        record_due(&self.state, &self.events, Moment::Now);
        let mut hold = self.hold(work_id)?;
        let (state, work) = hold.parts();
        let root = state.root()?.to_path_buf();
        let open = state.opened(work_id, branch_id)?;
        let text = open.compose(open.whole(edits), open.comment_checkpoint())?;
        let bytes = text.source().as_bytes().to_vec();
        let work = work.clone();
        drop(hold);
        let recorded = store::record_with(
            &root,
            &work,
            Path::new(branch_id),
            UNSAVED,
            &(self.now)(),
            Some(bytes),
        );
        if recorded.is_some() {
            self.tell(WritingEvent::VersionsChanged);
        }
        Ok(recorded.is_some())
    }
}
