//! What the pages of Métricas, Entregas, Decisiones and Revisiones change, through the bridge. Each call is the engine function the
//! desktop's command calls, written through the engine's store; the payloads are the desktop's own, as JSON.

use std::sync::PoisonError;

use serde::Serialize;
use vivarium_engine::{
    AsideChange, CopyReceipt, DecisionMark, DeliveryMove, EngineError, NotebookEdit,
    PublicationChange, SecondReadingSkip, SecondReadingTrigger,
};

use super::review::{Reviewed, decoded, reviewed};
use super::{MobileError, Space, json};

/// A part copied to publish: the text for the clipboard and what the desktop says of the copy.
#[derive(Serialize)]
struct Copied {
    plain: String,
    receipt: CopyReceipt,
}

#[uniffi::export]
impl Space {
    /// The publishable parts of a work as Entregas shows them (`Deliveries`), as JSON.
    pub fn deliveries(&self, work_id: String) -> Result<String, MobileError> {
        json(&self.engine.deliveries(&work_id)?)
    }

    /// Sets aside something Métricas says, or takes it up again (`AsideChange` as JSON): kept in the work's own file, which
    /// travels to the Mac.
    pub fn set_metrics_aside(
        &self,
        work_id: String,
        change_json: String,
    ) -> Result<Reviewed, MobileError> {
        let change: AsideChange = decoded(&change_json)?;
        Ok(reviewed(self.engine.set_metrics_aside(&work_id, change)))
    }

    /// Gives, moves or takes away days, approves or marks as published (`DeliveryMove[]` as JSON): all of the moves or none
    /// (`Undoable`).
    pub fn change_deliveries(
        &self,
        work_id: String,
        moves_json: String,
    ) -> Result<Reviewed, MobileError> {
        let moves: Vec<DeliveryMove> = decoded(&moves_json)?;
        Ok(reviewed(self.engine.change_deliveries(&work_id, &moves)))
    }

    /// Takes a change back: the files hold exactly the bytes they held before it.
    pub fn take_back(&self, work_id: String, token: String) -> Reviewed {
        reviewed(self.engine.take_back(&work_id, &token))
    }

    /// Keeps for the Mac's history that she approved a part without its second reading (`SecondReadingSkip` and
    /// `SecondReadingTrigger` as JSON).
    pub fn phone_unread(
        &self,
        work_id: String,
        part_id: String,
        reason_json: String,
        trigger_json: String,
    ) -> Result<(), MobileError> {
        let reason: SecondReadingSkip = decoded(&reason_json)?;
        let trigger: SecondReadingTrigger = decoded(&trigger_json)?;
        self.engine
            .phone_unread(&work_id, &part_id, reason, trigger);
        Ok(())
    }

    /// «Seguir en borrador» of a part she changed after approving it: only its front matter says so, over the revision she saved.
    pub fn keep_draft(&self, work_id: String, part_id: String, revision: String) -> Reviewed {
        let draft = PublicationChange::Draft;
        reviewed(
            self.engine
                .set_branch_state(&work_id, &part_id, &draft, &revision),
        )
    }

    /// What changed in the open part since she approved it (`OutsidePassage[]`, or null).
    pub fn approved_changes(&self, work_id: String, part_id: String) -> Reviewed {
        reviewed(self.engine.approved_changes(&work_id, &part_id))
    }

    /// A part's saved text ready to publish, as the desktop copies it, noted in the work as copied on `date`. The phone's
    /// clipboard takes the plain text.
    pub fn copy_part(&self, work_id: String, part_id: String, date: String) -> Reviewed {
        let taken = std::sync::Mutex::new(String::new());
        let receipt = self
            .engine
            .copy_part(&work_id, &part_id, &date, |plain, _html| {
                plain.clone_into(&mut taken.lock().unwrap_or_else(PoisonError::into_inner));
                Ok::<(), EngineError>(())
            });
        let plain = taken.into_inner().unwrap_or_else(PoisonError::into_inner);
        reviewed(receipt.map(|receipt| Copied { plain, receipt }))
    }

    /// Writes down a new decision as the author wrote it (`MarkedEntry`).
    pub fn write_down_decision(&self, work_id: String, text: String) -> Reviewed {
        reviewed(self.engine.write_down_decision(&work_id, &text))
    }

    /// One of a decision's actions (`DecisionMark` as JSON) over the revision the page read (`MarkedEntry`).
    pub fn mark_decision(
        &self,
        work_id: String,
        entry_id: String,
        base: String,
        mark_json: String,
    ) -> Result<Reviewed, MobileError> {
        let mark: DecisionMark = decoded(&mark_json)?;
        Ok(reviewed(
            self.engine.mark_decision(&work_id, &entry_id, &base, mark),
        ))
    }

    /// Saves what the author changed in an entry of the notebook (`NotebookEdit` as JSON) over the revision the page read
    /// (`MarkedEntry`).
    pub fn edit_notebook_entry(
        &self,
        work_id: String,
        entry_id: String,
        base: String,
        edit_json: String,
    ) -> Result<Reviewed, MobileError> {
        let edit: NotebookEdit = decoded(&edit_json)?;
        Ok(reviewed(
            self.engine
                .edit_notebook_entry(&work_id, &entry_id, &base, &edit),
        ))
    }

    /// Starts an entry of a kind of the notebook about a part, or about none (`NotebookEntry`).
    pub fn create_note(
        &self,
        work_id: String,
        kind: String,
        title: String,
        about: Option<String>,
    ) -> Reviewed {
        reviewed(
            self.engine
                .create_notebook_entry(&work_id, &kind, &title, about.as_deref()),
        )
    }
}
