//! A note of the notebook as its page writes it: read as the blocks the editor shows, and saved by putting back only what
//! the author changed. A saved conversation is read message by message, and each one is written in its own place.

use std::path::Path;

use crate::base::error::EngineError;
use crate::base::locks::lock;
use crate::engine::Engine;
use crate::notebook::notes::{
    NoteDraft, NotePage, composed, page, put_back, unreadable, without_text, written,
};
use crate::notebook::{self, EDITED, NOTE, NewEntry, NotebookEntry, with_front};
use crate::store::version_names::{OUTSIDE, UNSAVED};
use crate::store::{self, Directory, Moment};
use crate::text::payload::BlockEdit;
use crate::writing::api::recorder::record_due;
use crate::writing::event::WritingEvent;

impl Engine {
    /// Reads a note of the notebook. Nothing is written.
    ///
    /// # Errors
    /// When the note is not there or its file cannot be read as a note.
    pub fn read_note(&self, work_id: &str, id: &str) -> Result<NotePage, EngineError> {
        let path = self.work(work_id)?;
        let config = self.notebook_config(&path)?;
        let work = Directory::open(&path)?;
        if !notebook::is_note(&config, id) {
            return Err(EngineError::NotFound(id.to_owned()));
        }
        let bytes = work
            .read(Path::new(id))
            .map_err(|_| EngineError::NotFound(id.to_owned()))?;
        let source = String::from_utf8(bytes).map_err(|_| unreadable())?;
        let entry = notebook::entry_of(&config, NOTE, id, &source, false).ok_or_else(unreadable)?;
        Ok(page(entry, source))
    }

    /// Starts a note with what the author wrote first. Nothing is written while there is nothing in it.
    ///
    /// # Errors
    /// When there is neither a title nor text, or the file cannot be written.
    pub fn create_note(
        &self,
        work_id: &str,
        title: &str,
        edits: Vec<BlockEdit>,
    ) -> Result<NotePage, EngineError> {
        let body = composed("", edits)?.unwrap_or_default();
        let entry = {
            let mut hold = self.hold(work_id)?;
            let (state, work) = hold.parts();
            let config = self.notebook_config(work.path())?;
            let today = self.today();
            let new = NewEntry {
                kind: NOTE,
                title,
                date: &today,
                body: &body,
                ..Default::default()
            };
            notebook::create(&mut state.store, work, &config, &new)?
        };
        let mut page = self.read_note(work_id, &entry.id)?;
        page.source = without_text(&page.source);
        Ok(page)
    }

    /// Saves what the author wrote in a note, when its file is still the one the page knows. Only what she changed is
    /// written again, and the note says when it was edited.
    ///
    /// # Errors
    /// When the file changed outside Vivarium, is gone, or cannot be written.
    pub fn save_note(
        &self,
        work_id: &str,
        id: &str,
        draft: NoteDraft,
    ) -> Result<NotebookEntry, EngineError> {
        let mut next = written(&draft.source, &draft.title, draft.parts)?;
        if next != draft.source {
            next = with_front(&next, EDITED, &(self.now)())?;
        }
        let mut hold = self.hold(work_id)?;
        let (state, work) = hold.parts();
        let config = self.notebook_config(work.path())?;
        let file = Path::new(id);
        if !notebook::is_note(&config, id) {
            return Err(EngineError::NotFound(id.to_owned()));
        }
        put_back(&mut state.store, work, file, (&draft.revision, &next))?;
        notebook::entry_of(&config, NOTE, id, &next, false).ok_or_else(unreadable)
    }

    /// Puts both texts of a note into versions when another program changed it under words of hers not written yet: the file
    /// as it is, and the note as she has it. She is being asked which to keep, and the other must not be lost. The note itself
    /// is not touched.
    ///
    /// Returns whether both are in a version: not when the space keeps none.
    ///
    /// # Errors
    /// When there is no such note or what she wrote does not fit the file she opened.
    pub fn keep_both_notes(
        &self,
        work_id: &str,
        id: &str,
        draft: NoteDraft,
    ) -> Result<bool, EngineError> {
        let mine = written(&draft.source, &draft.title, draft.parts)?;
        let _one_at_a_time = lock(&self.recording);
        record_due(&self.state, &self.events, Moment::Now);
        let path = self.work(work_id)?;
        let root = self.state().root()?.to_path_buf();
        if !notebook::is_note(&self.notebook_config(&path)?, id) {
            return Err(EngineError::NotFound(id.to_owned()));
        }
        let work = Directory::open(&path)?;
        let (file, now) = (Path::new(id), (self.now)());
        // The lock of the files is for the read alone: her saves go on while git records.
        let there = store::review::lock_at(&work).map(|_files| work.read(file).ok())?;
        let keep = |subject: &str, bytes: Vec<u8>| {
            store::record_with(&root, &work, file, subject, &now, Some(bytes)).is_some()
        };
        let (any, both) = record_both(keep, there, mine.into_bytes());
        if any {
            self.tell(WritingEvent::VersionsChanged);
        }
        Ok(both)
    }
}

/// Records the file as it is and the note as she has it. Says whether either went into a version, and whether both did.
fn record_both(
    keep: impl Fn(&str, Vec<u8>) -> bool,
    on_disk: Option<Vec<u8>>,
    mine: Vec<u8>,
) -> (bool, bool) {
    // A file that is gone has no text of its own to keep.
    let theirs = on_disk.is_none_or(|bytes| keep(OUTSIDE, bytes));
    let mine = keep(UNSAVED, mine);
    (mine || theirs, mine && theirs)
}
