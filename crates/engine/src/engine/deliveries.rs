//! The engine's calls for Entregas, and the taking back of what was changed from the notebook's pages.

use vivarium_core::Status;

use super::{Engine, State, lock};
use crate::deliveries::{self, Deliveries, DeliveryChange, DeliveryMove};
use crate::error::EngineError;
use crate::store::{self, Directory, Stamp};
use crate::undo::{self, Undoable, Written};

impl Engine {
    /// The publishable parts of a work as Entregas shows them.
    ///
    /// # Errors
    /// When the work is not there.
    pub fn deliveries(&self, work_id: &str) -> Result<Deliveries, EngineError> {
        let path = self.work(work_id)?;
        let kit = self.work_kit(&path);
        Ok(deliveries::list(&Directory::open(&path)?, &kit))
    }

    /// Gives, moves or takes away days, approves or marks as published: all of the moves or none.
    /// Only front matter changes.
    ///
    /// # Errors
    /// When a part is not there or is published, a day is not a day, the open part's file changed
    /// outside since it was read, or a file cannot be written. Nothing is written then.
    pub fn change_deliveries(
        &self,
        work_id: &str,
        moves: &[DeliveryMove],
    ) -> Result<Undoable, EngineError> {
        let mut state = lock(&self.state);
        let path = state.work(work_id)?;
        let kit = self.work_kit(&path);
        let work = Directory::open(&path)?;
        let _files = store::review::lock_at(&work)?;
        let approved_on = (!crate::kit::installments(&kit, &path)).then(|| self.today());
        let files = deliveries::changed(&work, &kit, moves, approved_on.as_deref())?;
        state.held_as_read(&work, &files)?;
        undo::write(&mut state.store, &work, &files)?;
        state.reread(&work, &files)?;
        let undoable = state.journal.keep(&work, files);
        for one in moves {
            if matches!(one.change, DeliveryChange::Approve) {
                self.firm_on_approval(&mut state.store, &path, &one.branch_id);
            }
        }
        Ok(undoable)
    }

    /// Takes a change back: the files hold exactly the bytes they held before it.
    ///
    /// # Errors
    /// When the change is no longer held or a file changed since (nothing is written).
    pub fn take_back(&self, work_id: &str, token: &str) -> Result<(), EngineError> {
        let mut state = lock(&self.state);
        let work = Directory::open(&state.work(work_id)?)?;
        let _files = store::review::lock_at(&work)?;
        let State { journal, store, .. } = &mut *state;
        let back = journal.take_back(store, &work, token)?;
        state.reread(&work, &back)
    }
}

impl State {
    /// Refuses to write over the open part when its file is no longer what the editor read.
    pub(super) fn held_as_read(
        &self,
        work: &Directory,
        files: &[Written],
    ) -> Result<(), EngineError> {
        let changed = files.iter().any(|file| {
            self.open.as_ref().is_some_and(|open| {
                open.path == work.path().join(&file.path)
                    && file
                        .before
                        .as_ref()
                        .is_none_or(|bytes| store::hash(bytes) != open.hash)
            })
        });
        if changed {
            return Err(EngineError::ExternalEditConflict);
        }
        Ok(())
    }

    /// Takes what was just written into the open part, keeping the editor's block ids.
    pub(super) fn reread(
        &mut self,
        work: &Directory,
        files: &[Written],
    ) -> Result<(), EngineError> {
        let Some(open) = self.open.as_mut() else {
            return Ok(());
        };
        for file in files {
            if open.path != work.path().join(&file.path) {
                continue;
            }
            let Some(source) = file
                .after
                .clone()
                .and_then(|bytes| String::from_utf8(bytes).ok())
            else {
                continue;
            };
            if source == open.document.source() {
                continue;
            }
            open.hash = store::hash(source.as_bytes());
            let draft = open.status() == Some(Status::Draft);
            open.document = open.document.resplice(source).into();
            if draft && open.status().is_some_and(Status::is_locked) {
                open.approved_again();
            }
            open.stamp = Stamp::of(&open.path)?;
            self.reported = None;
        }
        Ok(())
    }
}
