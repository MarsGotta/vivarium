//! What reviewing a part needs through the bridge: its comments, the checks that need no model (the Spanish norm, the names that
//! look like roots, the story's warnings), the mentions the text draws, publishing, and the close of a cycle. Every read returns the
//! desktop's own payload as JSON (the type in `ui/src/engine/bindings.ts`), computed by the same engine function the desktop's
//! Tauri command calls, and every change goes through the engine's store over the revision the screen read. Nothing here asks a
//! model: the comments the AI answers and the proposals it prepares wait for the Mac.

use vivarium_engine::{
    BlockEdit, CommentAction, CommentEditState, CommentPlacement, EngineError, IgnoreEdit,
    MentionParagraph, NormSlip, RootEdits,
};

use super::{MobileError, Space};

/// What a read or a change of the review came to.
#[derive(Debug, Clone, uniffi::Enum)]
pub enum Reviewed {
    /// It was done or read; `json` is the payload the desktop's command returns (`null` when it returns nothing).
    Done { json: String },
    /// The text changed since the screen read it: nothing was written, and the screen reads again.
    Stale,
    /// The folder did not take the change, or what it names is no longer there: nothing was written.
    Failed { detail: String },
}

pub(crate) fn decoded<T: serde::de::DeserializeOwned>(text: &str) -> Result<T, MobileError> {
    serde_json::from_str(text).map_err(|error| MobileError::Failed {
        detail: error.to_string(),
    })
}

fn optional<T: serde::de::DeserializeOwned>(text: Option<&str>) -> Result<Option<T>, MobileError> {
    text.map(decoded).transpose()
}

pub(crate) fn reviewed<T: serde::Serialize>(result: Result<T, EngineError>) -> Reviewed {
    match result {
        Ok(payload) => match serde_json::to_string(&payload) {
            Ok(json) => Reviewed::Done { json },
            Err(error) => Reviewed::Failed {
                detail: error.to_string(),
            },
        },
        Err(EngineError::StaleComment | EngineError::ExternalEditConflict) => Reviewed::Stale,
        Err(other) => Reviewed::Failed {
            detail: other.to_string(),
        },
    }
}

impl Space {
    /// Writes a name more, or one less, in the root's file: the save its page makes.
    fn change_names(
        &self,
        work: &str,
        root: &str,
        aliases: Vec<String>,
        dropped: Option<Vec<String>>,
    ) -> Reviewed {
        let written = self.engine.open_root(work, root).and_then(|view| {
            let edits = RootEdits {
                dropped,
                blocks: None,
                fields: Vec::new(),
                records: Vec::new(),
                aliases,
                confirm: None,
            };
            self.engine.save_root(work, root, &view.revision, edits)
        });
        reviewed(written.map(|_| ()))
    }
}

#[uniffi::export]
impl Space {
    /// The review cards of the open part, read against its saved revision (`CommentCard[]`).
    pub fn part_comments(&self, work_id: String, part_id: String, revision: String) -> Reviewed {
        reviewed(self.engine.branch_comments(&work_id, &part_id, &revision))
    }

    /// A note of the author's, the resolution of a comment, the acceptance of a proposal, its rejection or the deletion of a
    /// comment (`CommentAction` as JSON), over the revision the cards were read from (`CommentReceipt`). Accepting changes the
    /// author's prose only because she pressed «Aceptar» on that very proposal. `date` is `YYYY-MM-DD` and `at` an RFC 3339 time.
    pub fn comment_action(
        &self,
        work_id: String,
        part_id: String,
        revision: String,
        action_json: String,
        date: String,
        at: String,
    ) -> Result<Reviewed, MobileError> {
        let action: CommentAction = decoded(&action_json)?;
        Ok(reviewed(self.engine.comment_action(
            &work_id, &part_id, &revision, action, &date, &at,
        )))
    }

    /// The norm check of the open part, as saved (`NormReport`): the slips, the craft of the same bytes and whether the check was
    /// noted in the work's decision log. No model and no network; the part is not written.
    pub fn check_norm(&self, work_id: String, part_id: String, date: String) -> Reviewed {
        reviewed(self.engine.check_norm(&work_id, &part_id, &date))
    }

    /// The readings she last marked for the AI to make (`string[]`, or null until her first choice), or `next_json` to mark them.
    pub fn reading_choice(&self, next_json: Option<String>) -> Result<Reviewed, MobileError> {
        let next: Option<Vec<String>> = optional(next_json.as_deref())?;
        Ok(reviewed(self.engine.reading_choice(next)))
    }

    /// Fixes the norm slips of the open part in one change, over the bytes the check read (`SaveReceipt`). `only_json` is the
    /// `NormSlip[]` to fix, as the check gave them, or none for all of them; and `placements_json` the `CommentPlacement[]` the editor computed for the fix.
    pub fn fix_norm(
        &self,
        work_id: String,
        part_id: String,
        base: String,
        placements_json: Option<String>,
        only_json: Option<String>,
    ) -> Result<Reviewed, MobileError> {
        let placements: Option<Vec<CommentPlacement>> = optional(placements_json.as_deref())?;
        let only: Option<Vec<NormSlip>> = optional(only_json.as_deref())?;
        Ok(reviewed(self.engine.fix_norm(
            &work_id,
            &part_id,
            &base,
            placements,
            only.as_deref(),
        )))
    }

    /// The capitalised words of the part that look like a root's name and are not one (`UnknownNameCard[]`).
    pub fn unknown_names(
        &self,
        work_id: String,
        part_id: String,
        flagged: Vec<String>,
    ) -> Reviewed {
        reviewed(self.engine.unknown_names(&work_id, &part_id, &flagged))
    }

    /// Makes a word an alias of a root, as the card of the check does: written to the root's file through the store.
    pub fn add_root_alias(&self, work_id: String, root_id: String, alias: String) -> Reviewed {
        self.change_names(&work_id, &root_id, vec![alias], None)
    }

    /// Takes a name off a root, as the button of its chip does. What the parts say stays as it is written.
    pub fn remove_root_alias(&self, work_id: String, root_id: String, alias: String) -> Reviewed {
        self.change_names(&work_id, &root_id, Vec::new(), Some(vec![alias]))
    }

    /// Leaves a name alone in this work (`IgnoreEdit` as JSON): the engine keeps it in the work's own file.
    pub fn ignore_name(&self, work_id: String, edit_json: String) -> Result<Reviewed, MobileError> {
        let edit: IgnoreEdit = decoded(&edit_json)?;
        Ok(reviewed(
            self.engine.ignore_spelling(&work_id, edit).map(|_| ()),
        ))
    }

    /// The warnings the scenes of a part raise about the story's time and about who knows what (`StoryWarning[]`).
    pub fn story_warnings(&self, work_id: String, part_id: String) -> Reviewed {
        reviewed(self.engine.story_warnings(&work_id, &part_id))
    }

    /// What the publish confirmation tells before the author marks the part (`PublishInfo`).
    pub fn publish_info(&self, work_id: String, part_id: String) -> Reviewed {
        reviewed(self.engine.publish_info(&work_id, &part_id))
    }

    /// Unlocks the open part's approved, scheduled or published text until the author leaves it (`UnlockReceipt`). The engine
    /// writes it in the decision log first: it is never granted unrecorded.
    pub fn unlock_part(&self, work_id: String, part_id: String, date: String) -> Reviewed {
        reviewed(self.engine.unlock_branch(&work_id, &part_id, &date))
    }

    /// Marks the open part as published, with the words the editor holds, in one write (`PublishReceipt`). Vivarium publishes
    /// nothing: the author does it where they publish and marks it here. `edits_json` is the editor's `BlockEdit[]` when she has typed
    /// since the last save, and `review_json` the `CommentEditState` the editor computed.
    pub fn publish_part(
        &self,
        work_id: String,
        part_id: String,
        edits_json: Option<String>,
        base: String,
        date: String,
        review_json: Option<String>,
    ) -> Result<Reviewed, MobileError> {
        let edits: Option<Vec<BlockEdit>> = optional(edits_json.as_deref())?;
        let review: Option<CommentEditState> = optional(review_json.as_deref())?;
        Ok(reviewed(self.engine.publish_branch(
            &work_id, &part_id, edits, &base, &date, review,
        )))
    }

    /// Where the names of the roots are in changed paragraphs of the open part (`MentionMark[]`), from `MentionParagraph[]`. The
    /// engine watches the work's roots for this, so the work is opened first, as the desktop does when the author opens a tree.
    pub fn part_mentions(
        &self,
        work_id: String,
        part_id: String,
        paragraphs_json: String,
    ) -> Result<Reviewed, MobileError> {
        let paragraphs: Vec<MentionParagraph> = decoded(&paragraphs_json)?;
        let mut opened = self.mentioning.lock().map_err(|_| MobileError::Failed {
            detail: "the mentions are busy".to_owned(),
        })?;
        if opened.as_deref() != Some(work_id.as_str()) {
            self.engine.open_work(&work_id)?;
            *opened = Some(work_id.clone());
        }
        drop(opened);
        Ok(reviewed(
            self.engine.branch_mentions(&work_id, &part_id, paragraphs),
        ))
    }

    /// What this device's own files say of the close of a part (`CycleClose`). The proposals wait on the Mac, which the phone asks
    /// for them and for what she decides (`ai_ask` with a `close` step).
    pub fn cycle_close(&self, work_id: String, part_id: String) -> Reviewed {
        reviewed(self.engine.cycle_close(&work_id, &part_id))
    }
}
