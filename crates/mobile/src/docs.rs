//! What the work's documents and the practice guide show as views (P19), read through the bridge, and the few changes a view makes.
//! Every read is the desktop's own payload as JSON (`DocumentViewData` in `ui/src/engine/bindings.ts`), computed by the same engine
//! function the desktop's command calls. A change a view makes is an edit of the author's own paragraph through the engine's store,
//! over the bytes the view was read from. The guide lives in the author space, outside any work: the writing screen opens it with an
//! empty work id and the id [`GUIDE_ID`].

use vivarium_engine::{DocumentViewAction, EngineError, GuideViewAction, SpaceDocument};

use super::{MobileError, PartStamp, PartView, SaveOutcome, Space, json};

/// The id the writing screen gives the practice guide, with no work.
pub(crate) const GUIDE_ID: &str = "practice-guide";

/// What a change of a view came to.
#[derive(Debug, Clone, uniffi::Enum)]
pub enum ViewChange {
    /// The paragraph was changed; the view is read again over this revision.
    Done { revision: String },
    /// The file changed on disk since the view was read: nothing was written.
    Conflict,
    /// The folder did not take the file, or the paragraph is no longer there: nothing was written.
    Failed { detail: String },
}

fn change_of(result: Result<vivarium_engine::DocumentViewReceipt, EngineError>) -> ViewChange {
    match result {
        Ok(receipt) => ViewChange::Done {
            revision: receipt.revision,
        },
        Err(EngineError::ExternalEditConflict) => ViewChange::Conflict,
        Err(other) => ViewChange::Failed {
            detail: other.to_string(),
        },
    }
}

/// An argument the app sends as JSON.
pub(crate) fn parsed<T: serde::de::DeserializeOwned>(text: &str) -> Result<T, MobileError> {
    serde_json::from_str(text).map_err(|error| MobileError::Failed {
        detail: error.to_string(),
    })
}

#[uniffi::export]
impl Space {
    /// What the Vista of one of the work's documents shows (`DocumentViewData`), as JSON. It is read from the file: the part the
    /// writing screen holds stays the open one, so that it can still be saved. Nothing is written.
    pub fn document_view(
        &self,
        work_id: String,
        document_id: String,
        today: String,
    ) -> Result<String, MobileError> {
        json(&self.engine.document_view(&work_id, &document_id, &today)?)
    }

    /// What the Vista of the practice guide shows (`DocumentViewData`), as JSON. Nothing is written.
    pub fn guide_view(&self) -> Result<String, MobileError> {
        json(&self.engine.guide_view()?)
    }

    /// «Decidir», «Descartar» or a dial on one paragraph of a document (`DocumentViewAction` as JSON), over the revision the view was
    /// read from, with `today` as `YYYY-MM-DD`.
    pub fn document_view_action(
        &self,
        work_id: String,
        document_id: String,
        base: String,
        action_json: String,
        today: String,
    ) -> Result<ViewChange, MobileError> {
        let action: DocumentViewAction = parsed(&action_json)?;
        Ok(change_of(self.engine.document_view_action(
            &work_id,
            &document_id,
            &base,
            &action,
            &today,
        )))
    }

    /// Whether moving a branch on the Escaleta (`BranchMove` as JSON) would break the story's days (`OutlineMoveCheck`), as
    /// JSON. Nothing is written.
    pub fn outline_move_check(
        &self,
        work_id: String,
        branch_id: String,
        action_json: String,
    ) -> Result<String, MobileError> {
        let action = parsed(&action_json)?;
        json(
            &self
                .engine
                .outline_move_check(&work_id, &branch_id, &action)?,
        )
    }

    /// One change of the Escaleta's views (`OutlineChange` as JSON), by the desktop's own `outline_change`; answers with its
    /// `OutlineReceipt` as JSON.
    pub fn outline_change(
        &self,
        work_id: String,
        change_json: String,
    ) -> Result<String, MobileError> {
        let change = parsed(&change_json)?;
        json(&self.engine.outline_change(&work_id, &change)?)
    }

    /// «Deshacer» on the last move of the Escaleta.
    pub fn outline_undo(&self, work_id: String, token: String) -> Result<(), MobileError> {
        Ok(self.engine.outline_undo(&work_id, &token)?)
    }

    /// «Dar por asentado» or a tick on the practice guide (`GuideViewAction` as JSON), over the revision its view was read from.
    pub fn guide_view_action(
        &self,
        base: String,
        action_json: String,
        today: String,
    ) -> Result<ViewChange, MobileError> {
        let action: GuideViewAction = parsed(&action_json)?;
        Ok(change_of(
            self.engine.guide_view_action(&base, &action, &today),
        ))
    }
}

/// The practice guide as the writing screen is given a part.
pub(crate) fn open_guide(space: &Space) -> Result<PartView, MobileError> {
    let view = space
        .engine
        .open_space_document(SpaceDocument::PracticeGuide)?;
    if !view.exists {
        return Err(MobileError::NotFound {
            id: GUIDE_ID.to_owned(),
        });
    }
    let words = u32::try_from(view.text.split_whitespace().count()).unwrap_or(u32::MAX);
    Ok(PartView {
        id: GUIDE_ID.to_owned(),
        label: "Guía de práctica".to_owned(),
        reference: "la guía de práctica".to_owned(),
        gender: "feminine".to_owned(),
        parent: None,
        status: "none".to_owned(),
        locked: false,
        reopened: false,
        narrator: None,
        published_on: None,
        blocks_json: json(&view.blocks)?,
        words,
        reading_minutes: words.div_ceil(200).max(1),
        revision: view.revision,
        modified_at: 0,
        preparation_json: None,
        catalogue_json: None,
    })
}

/// What the guide's file holds now, without making it the open one.
pub(crate) fn guide_stamp(space: &Space) -> Result<PartStamp, MobileError> {
    let view = space
        .engine
        .peek_space_document(SpaceDocument::PracticeGuide)?;
    Ok(PartStamp {
        revision: view.revision,
        modified_at: 0,
    })
}

/// Saves the practice guide as the desktop saves it: the edits over the revision that was read, through the store.
pub(crate) fn save_guide(
    space: &Space,
    edits_json: &str,
    revision: &str,
    keep_mine: bool,
) -> Result<SaveOutcome, MobileError> {
    let edits: Vec<vivarium_engine::BlockEdit> =
        serde_json::from_str(edits_json).map_err(|error| MobileError::Failed {
            detail: error.to_string(),
        })?;
    match space.engine.save_space_document_edits(
        SpaceDocument::PracticeGuide,
        edits,
        revision,
        keep_mine,
    ) {
        Ok(receipt) => {
            let text = space
                .engine
                .peek_space_document(SpaceDocument::PracticeGuide)?
                .text;
            Ok(SaveOutcome::Saved {
                revision: receipt.revision,
                reading_minutes: receipt.reading_minutes,
                words: u32::try_from(text.split_whitespace().count()).unwrap_or(u32::MAX),
                modified_at: 0,
            })
        }
        Err(EngineError::ExternalEditConflict) => Ok(SaveOutcome::Conflict),
        Err(EngineError::SaveFailed(detail)) => Ok(SaveOutcome::Failed { detail }),
        Err(other) => Err(other.into()),
    }
}

/// Whether a work id and a part id name the practice guide.
pub(crate) fn is_guide(work_id: &str, part_id: &str) -> bool {
    work_id.is_empty() && part_id == GUIDE_ID
}
