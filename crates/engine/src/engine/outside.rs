//! What is kept when another program changes the open branch: the other program's bytes go into a
//! version before anything reloads them, and so does the author's text that was typed and not saved
//! when the author is asked which to keep. Whichever the author picks, the other is in a version.

use std::path::Path;
use std::sync::mpsc::Sender;
use std::sync::{Mutex, Weak};

use super::{Engine, EngineEvent, State, lock};
use crate::ai::Now;
use crate::error::EngineError;
use crate::payload::{BlockEdit, OutsideChange};
use crate::store;

/// The name of the version that holds what another program wrote.
pub(super) const OUTSIDE: &str = "Cambio hecho fuera de Vivarium";
/// The name of the version that holds the text the author had typed and not saved.
pub(super) const UNSAVED: &str = "Tu texto sin guardar";

/// Puts the file as another program left it into a version. A space that keeps no versions has
/// nowhere to put it, and then nothing is recorded and nothing is lost that was not already.
pub(super) fn keep_outside(
    state: &Weak<Mutex<State>>,
    recording: &Mutex<()>,
    events: &Sender<EngineEvent>,
    now: &Now,
    change: &OutsideChange,
) {
    let _one_at_a_time = lock(recording);
    let Some(state) = state.upgrade() else { return };
    let found = {
        let state = lock(&state);
        state
            .root()
            .and_then(|root| Ok((root.to_path_buf(), state.work(&change.work_id)?)))
    };
    let Ok((root, path)) = found else { return };
    let Ok(work) = store::Directory::open(&path) else {
        return;
    };
    let Ok(_files) = store::review::lock_at(&work) else {
        return;
    };
    let recorded = store::record_with(
        &root,
        &work,
        Path::new(&change.branch_id),
        OUTSIDE,
        &now(),
        None,
    );
    if recorded.is_some() {
        let _ = events.send(EngineEvent::VersionsChanged);
    }
}

/// Keeps what another program left in the open branch, before anything reloads it, and tells the desktop. Whether anybody hears.
pub(super) fn tell(
    state: &Weak<Mutex<State>>,
    recording: &Mutex<()>,
    events: &Sender<EngineEvent>,
    now: &Now,
    change: OutsideChange,
) -> bool {
    keep_outside(state, recording, events, now, &change);
    events
        .send(EngineEvent::BranchChangedOutside(change))
        .is_ok()
}

impl Engine {
    /// Puts the author's unsaved text into a version, without writing the file. The author is being
    /// asked which version to keep, and the one not picked must not be lost.
    ///
    /// Returns whether a version was recorded: not when the space keeps none, or when the text is
    /// what the file holds.
    ///
    /// # Errors
    /// When the branch is not the open one or the edits do not fit it.
    pub fn keep_unsaved_text(
        &self,
        work_id: &str,
        branch_id: &str,
        edits: Vec<BlockEdit>,
    ) -> Result<bool, EngineError> {
        let _recording = lock(&self.recording);
        let state = lock(&self.state);
        let path = state.work(work_id)?;
        let root = state.root()?.to_path_buf();
        let open = state
            .open
            .as_ref()
            .filter(|open| open.work_id == work_id && open.branch_id == branch_id)
            .ok_or_else(|| EngineError::Invalid("the branch is not the open one".to_owned()))?;
        let text = open.compose(edits, open.comment_checkpoint.as_deref())?;
        let bytes = text.source().as_bytes().to_vec();
        drop(state);
        let work = store::Directory::open(&path)?;
        let _files = store::review::lock_at(&work)?;
        let recorded = store::record_with(
            &root,
            &work,
            Path::new(branch_id),
            UNSAVED,
            &(self.now)(),
            Some(bytes),
        );
        if recorded.is_some() {
            let _ = self.events.send(EngineEvent::VersionsChanged);
        }
        Ok(recorded.is_some())
    }
}
