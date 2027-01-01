//! The engine's calls for Entregas, and the taking back of what was changed from the notebook's pages.

use vivarium_core::Status;

use crate::base::error::EngineError;
use crate::engine::{Engine, State};
use crate::kit;
use crate::publishing::deliveries::{self, Deliveries, DeliveryChange, DeliveryMove};
use crate::store::Directory;
use crate::store::undo::{self, Undoable, Written};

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
        let mut hold = self.hold(work_id)?;
        let (state, work) = hold.parts();
        let kit = self.work_kit(work.path());
        let approved_on = (!kit::installments(&kit, work.path())).then(|| self.today());
        let files = deliveries::changed(work, &kit, moves, approved_on.as_deref())?;
        state.held_as_read(work, &files)?;
        undo::write(&mut state.store, work, &files)?;
        for file in &files {
            state.take_in(work, &file.path);
        }
        let mut files = files;
        for one in moves {
            let status = match one.change {
                DeliveryChange::Approve => Status::Approved,
                DeliveryChange::Publish { .. } => Status::Stable,
                DeliveryChange::Day { .. } => continue,
            };
            let firmed =
                self.firm_when_settled(&mut state.store, work.path(), &one.branch_id, status);
            join(&mut files, firmed);
        }
        self.tell_the_page(state);
        Ok(state.journal.keep(work, files))
    }

    /// Takes a change back: the files hold exactly the bytes they held before it.
    ///
    /// # Errors
    /// When the change is no longer held or a file changed since (nothing is written).
    pub fn take_back(&self, work_id: &str, token: &str) -> Result<(), EngineError> {
        let mut hold = self.hold(work_id)?;
        let (state, work) = hold.parts();
        let State { journal, store, .. } = &mut *state;
        let back = journal.take_back(store, work, token)?;
        for file in &back {
            state.take_in(work, &file.path);
        }
        Ok(())
    }
}

/// Adds what was written afterwards to a change, one entry for each file: what it held first and what it holds now.
fn join(files: &mut Vec<Written>, later: Vec<Written>) {
    for next in later {
        match files.iter_mut().find(|file| file.path == next.path) {
            Some(file) => file.after = next.after,
            None => files.push(next),
        }
    }
}
