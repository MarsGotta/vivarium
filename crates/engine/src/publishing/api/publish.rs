use std::fs;
use std::path::Path;

use vivarium_core::{Document, Status};

use crate::base::error::EngineError;
use crate::engine::Engine;
use crate::kit;
use crate::publishing::payload::{PlannedReceipt, PublishInfo, PublishOutcome, PublishReceipt};
use crate::publishing::{planned, publish};
use crate::store::{self, Action};
use crate::text::blocks::{left_out, reading_minutes};
use crate::text::payload::BlockEdit;
use crate::tree;
use crate::writing::comments::{self, CommentEditState};
use crate::writing::payload::CopyReceipt;

impl Engine {
    /// Copies the saved, open branch to the clipboard and records the successful copy.
    ///
    /// # Errors
    /// If this branch is no longer open, the on-disk bytes have changed, or the clipboard write fails.
    pub fn copy_for_publishing(
        &self,
        work_id: &str,
        branch_id: &str,
        revision: &str,
        write_clipboard: impl FnOnce(&str, &str) -> Result<(), EngineError>,
    ) -> Result<CopyReceipt, EngineError> {
        let (work, source) = {
            let mut hold = self.hold(work_id)?;
            let (state, work) = hold.parts();
            let open = state.opened(work_id, branch_id)?;
            if !open.publishable() {
                return Err(EngineError::Invalid(
                    "the branch is not publishable".to_owned(),
                ));
            }
            (
                work.path().to_path_buf(),
                text_of(open.stands_at(revision)?)?,
            )
        };
        self.copy_out((work_id, &work), branch_id, source, write_clipboard)
    }

    /// Puts a part's saved text on the clipboard, ready to publish, whether it is open or not, and records it.
    ///
    /// # Errors
    /// When the part is not there or is not text, or the clipboard does not take it.
    pub fn copy_part(
        &self,
        work_id: &str,
        branch_id: &str,
        write_clipboard: impl FnOnce(&str, &str) -> Result<(), EngineError>,
    ) -> Result<CopyReceipt, EngineError> {
        let (work, source) = {
            let mut hold = self.hold(work_id)?;
            let (_, work) = hold.parts();
            let path = tree::resolve(work.path(), branch_id)
                .ok_or_else(|| EngineError::NotFound(branch_id.to_owned()))?;
            (work.path().to_path_buf(), text_of(fs::read(path)?)?)
        };
        self.copy_out((work_id, &work), branch_id, source, write_clipboard)
    }

    /// Writes a text read from a part to the clipboard, as it is published, with nothing held: macOS may take
    /// its time, and no save waits for it.
    fn copy_out(
        &self,
        (work_id, work): (&str, &Path),
        branch_id: &str,
        source: String,
        write_clipboard: impl FnOnce(&str, &str) -> Result<(), EngineError>,
    ) -> Result<CopyReceipt, EngineError> {
        let release = kit::release_of(&self.work_kit(work), work);
        let document = Document::parse_as(source, tree::is_verse(work, branch_id));
        let copy = document.publishing_copy_of(release.goes_out);
        write_clipboard(&copy.plain, &copy.html)?;
        let recorded = self.record_beside((work_id, work), branch_id, Action::Copy);
        Ok(CopyReceipt {
            minutes: u32::try_from(copy.minutes).unwrap_or(u32::MAX),
            recorded,
            left: left_out(copy.left),
            in_files: copy.in_files,
        })
    }

    /// Sets the planned delivery date of the open branch, or clears it when `planned` is `None`:
    /// the branch's front matter holds the day as `YYYY-MM-DD`, and no other byte changes.
    ///
    /// # Errors
    /// When the branch is not the open one, when its file changed outside since it was read (nothing
    /// is written), when the date is not a day, or when the folder does not let the file be written
    /// (nothing is written).
    pub fn set_branch_planned(
        &self,
        work_id: &str,
        branch_id: &str,
        planned: Option<&str>,
        base: &str,
    ) -> Result<PlannedReceipt, EngineError> {
        let mut hold = self.hold(work_id)?;
        let (state, _) = hold.parts();
        let (open, store) = state.publishing(work_id, branch_id)?;
        planned::set(store, open, planned, base)
    }

    /// What the publish dialog tells the author about the branch before they confirm.
    ///
    /// # Errors
    /// When the work or the branch is not there, or the file cannot be read.
    pub fn publish_info(&self, work_id: &str, branch_id: &str) -> Result<PublishInfo, EngineError> {
        let work = self.work(work_id)?;
        let file = tree::resolve(&work, branch_id)
            .ok_or_else(|| EngineError::NotFound(branch_id.to_owned()))?;
        let source = fs::read_to_string(&file)?;
        Ok(PublishInfo {
            open_comments: comments::open_comments(&work, &file),
            cover: vivarium_core::part_cover(&source).map(Into::into),
            reading_minutes: reading_minutes(&Document::parse(source)),
            facts: publish::established_facts(
                &store::Directory::open(&work)?,
                branch_id,
                &self.work_kit(&work),
            ),
        })
    }

    /// Marks the open branch as published, with the words the editor holds, in one write.
    ///
    /// # Errors
    /// When the branch is not the open one, when the file changed outside since it was read and the
    /// editor holds unsaved words, or since the read made to mark it (nothing is written), or when
    /// the folder does not let the file be written (nothing is written).
    pub fn publish_branch(
        &self,
        work_id: &str,
        branch_id: &str,
        edits: Option<Vec<BlockEdit>>,
        base: &str,
        review: Option<CommentEditState>,
    ) -> Result<PublishReceipt, EngineError> {
        let mut hold = self.hold(work_id)?;
        let (state, work) = hold.parts();
        let (open, store) = state.publishing(work_id, branch_id)?;
        let kit = self.work_kit(work.path());
        let today = self.today();
        let receipt =
            publish::publish(store, work.path(), &kit, open, edits, base, &today, review)?;
        if receipt.blocks.is_some() {
            open.forget_comment_undo();
        }
        if receipt.outcome == PublishOutcome::Marked {
            self.firm_when_settled(store, work.path(), branch_id, Status::Stable);
        }
        Ok(receipt)
    }
}

/// The bytes of a part as the text they are.
fn text_of(bytes: Vec<u8>) -> Result<String, EngineError> {
    String::from_utf8(bytes)
        .map_err(|_| EngineError::Invalid("the branch is not UTF-8 text".to_owned()))
}
