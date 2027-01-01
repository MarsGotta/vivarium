//! The engine's calls for the publication state of a part, its calendar and its outputs.

use std::path::Path;

use vivarium_core::Status;

use crate::base::error::EngineError;
use crate::engine::{Engine, State};
use crate::kit;
use crate::publishing::outputs::{self, OutputsReceipt};
use crate::publishing::publication::{
    self, Calendar, PublicationChange, StateReceipt, UnlockReceipt,
};
use crate::store::{Action, Decision, Store};
use crate::tree;
use crate::writing::open_part::Open;

impl State {
    /// The text in the editor to be changed, when it is this one and of a kind that is published.
    pub(super) fn publishing(
        &mut self,
        work_id: &str,
        branch_id: &str,
    ) -> Result<(&mut Open, &mut Store), EngineError> {
        let (open, store) = self.editing(work_id, branch_id)?;
        if !open.publishable() {
            return Err(EngineError::Invalid(
                "the open branch is not a publishable branch".to_owned(),
            ));
        }
        Ok((open, store))
    }
}

impl Engine {
    /// Changes the open part's publication state to draft, approved or scheduled for a day: only
    /// its front-matter lines change, and no other byte.
    ///
    /// # Errors
    /// When the branch is not the open one or not a publishable one, when it is published, when its
    /// file changed outside since it was read (nothing is written), or when the day is not a day.
    pub fn set_branch_state(
        &self,
        work_id: &str,
        branch_id: &str,
        change: &PublicationChange,
        base: &str,
    ) -> Result<StateReceipt, EngineError> {
        let mut hold = self.hold(work_id)?;
        let (state, work) = hold.parts();
        let (open, store) = state.publishing(work_id, branch_id)?;
        let approves = !matches!(change, PublicationChange::Draft);
        let approved_on = (approves
            && !kit::installments(&self.work_kit(work.path()), work.path()))
        .then(|| self.today());
        let receipt = publication::change_state(store, open, change, base, approved_on.as_deref())?;
        if approves {
            // A day given is an approval too.
            self.firm_when_settled(store, work.path(), branch_id, Status::Approved);
        }
        Ok(receipt)
    }

    /// Unlocks the open part's approved, scheduled or published text until the author leaves it,
    /// and writes the unlock to the decision log first: it is never granted unrecorded.
    ///
    /// # Errors
    /// When the branch is not the open one, or the decision log cannot be written.
    pub fn unlock_branch(
        &self,
        work_id: &str,
        branch_id: &str,
    ) -> Result<UnlockReceipt, EngineError> {
        let mut hold = self.hold(work_id)?;
        let (state, work) = hold.parts();
        let (open, store) = state.editing(work_id, branch_id)?;
        let status = open.status().filter(|status| status.is_locked());
        let Some(status) = status.filter(|_| !open.unlocked()) else {
            return Ok(UnlockReceipt { recorded: false });
        };
        let word = match status {
            Status::Approved => "approved",
            Status::Scheduled => "scheduled",
            _ => "published",
        };
        store
            .append_decision(
                work.path(),
                &Decision {
                    date: &self.today(),
                    branch: branch_id,
                    action: Action::Unlock { state: word },
                },
            )
            .map_err(|error| EngineError::SaveFailed(error.to_string()))?;
        open.unlock(status);
        Ok(UnlockReceipt { recorded: true })
    }

    /// The approved, scheduled and published parts of a work with their days, from their front matter.
    ///
    /// # Errors
    /// When the work is not there.
    pub fn work_calendar(&self, work_id: &str) -> Result<Calendar, EngineError> {
        let work = self.work(work_id)?;
        let kit = self.work_kit(&work);
        let nodes = tree::scan(&work, &kit);
        Ok(publication::calendar(&nodes, &kit))
    }

    /// The folder the author chose for the outputs of a work, when she chose one.
    ///
    /// # Errors
    /// When the space's settings cannot be read.
    pub fn outputs_folder(&self, work_id: &str) -> Result<Option<String>, EngineError> {
        let state = self.state();
        state.work(work_id)?;
        Ok(outputs::folder_of(state.root()?, work_id)?
            .map(|folder| folder.to_string_lossy().into_owned()))
    }

    /// Keeps the folder the author chose for the outputs of a work.
    ///
    /// # Errors
    /// When the folder is not there, is not a folder, is inside the work's own folder, where the
    /// prose lives, or the space's settings cannot be written.
    pub fn choose_outputs_folder(
        &self,
        work_id: &str,
        folder: &Path,
    ) -> Result<String, EngineError> {
        let mut state = self.state();
        let work = state.work(work_id)?;
        let folder = outputs::check_folder(folder, &work)?;
        let root = state.root()?.to_path_buf();
        outputs::choose(&root, &mut state.store, work_id, &folder)?;
        Ok(folder.to_string_lossy().into_owned())
    }

    /// Writes the HTML and the PDF of the saved, open part to the author's outputs folder, from the
    /// bytes on disk, and records it. Nothing is written inside the work.
    ///
    /// # Errors
    /// When the branch is no longer open or publishable, when the file changed outside since it was
    /// read, when the chosen folder is gone or inside the work, or when a file cannot be written.
    pub fn write_outputs(
        &self,
        work_id: &str,
        branch_id: &str,
        revision: &str,
    ) -> Result<OutputsReceipt, EngineError> {
        // Read under the locks and written without them: the pictures, the PDF and the disk keep no save waiting.
        let (source, folder, work) = {
            let mut hold = self.hold(work_id)?;
            let (state, work) = hold.parts();
            let source = saved_source(state, work_id, branch_id, revision)?;
            let Some(folder) = outputs::folder_of(state.root()?, work_id)? else {
                return Ok(OutputsReceipt {
                    folder: None,
                    files: Vec::new(),
                    failed: Vec::new(),
                    recorded: false,
                    pictures_left: 0,
                });
            };
            let folder = outputs::check_folder(&folder, work.path())?;
            (source, folder, work.path().to_path_buf())
        };
        let release = kit::release_of(&self.work_kit(&work), &work).goes_out;
        let outputs::Written {
            files,
            failed,
            pictures_left,
        } = outputs::write(&work, &folder, branch_id, source, release)?;
        let action = Action::Outputs { files: &files };
        let recorded = !files.is_empty() && self.record_beside((work_id, &work), branch_id, action);
        Ok(OutputsReceipt {
            folder: Some(folder.to_string_lossy().into_owned()),
            files,
            failed,
            recorded,
            pictures_left,
        })
    }

    /// Says in the work's decision log what left of a part, unless another work answers to its name by now.
    pub(super) fn record_beside(
        &self,
        (work_id, read): (&str, &Path),
        branch_id: &str,
        action: Action<'_>,
    ) -> bool {
        let Ok(mut hold) = self.hold(work_id) else {
            return false;
        };
        let (state, work) = hold.parts();
        let decision = Decision {
            date: &self.today(),
            branch: branch_id,
            action,
        };
        work.path() == read && state.store.append_decision(read, &decision).is_ok()
    }
}

/// The saved text of the open, publishable branch, read from the bytes on disk and only when the
/// editor's revision is still the file's. The branch is the open one, which the engine resolved
/// from its own tree, never a path the caller wrote.
fn saved_source(
    state: &State,
    work_id: &str,
    branch_id: &str,
    revision: &str,
) -> Result<String, EngineError> {
    let open = state.opened(work_id, branch_id)?;
    if !open.publishable() {
        return Err(EngineError::Invalid(
            "the branch is not the open, publishable one".to_owned(),
        ));
    }
    String::from_utf8(open.stands_at(revision)?)
        .map_err(|_| EngineError::Invalid("the branch is not UTF-8 text".to_owned()))
}
