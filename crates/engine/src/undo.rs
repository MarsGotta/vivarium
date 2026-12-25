//! What can be taken back: the files a change wrote, with their bytes before and after it, held in
//! memory while the app runs. Taking a change back puts exactly the bytes there were, and only when
//! every file still holds what the change wrote.

use std::collections::VecDeque;
use std::path::PathBuf;

use serde::Serialize;
use ts_rs::TS;

use crate::error::EngineError;
use crate::store::{Change, Directory, Store};

/// How many changes are kept: the toast of an older one is long gone.
const KEPT: usize = 40;

/// What a change that can be taken back returns.
#[derive(Debug, Clone, Default, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Undoable {
    /// What takes it back; none when nothing was written.
    pub undo: Option<String>,
}

/// One file as a change found it and left it.
#[derive(Debug, Clone)]
pub(crate) struct Written {
    pub(crate) path: PathBuf,
    pub(crate) before: Option<Vec<u8>>,
    pub(crate) after: Option<Vec<u8>>,
}

#[derive(Debug)]
struct Entry {
    token: String,
    work: PathBuf,
    files: Vec<Written>,
}

/// The changes that can still be taken back.
#[derive(Debug, Default)]
pub(crate) struct Journal {
    next: u64,
    held: VecDeque<Entry>,
}

impl Journal {
    /// Keeps a change of `work` and says what takes it back. Files left as they were are not kept.
    pub(crate) fn keep(&mut self, work: &Directory, mut files: Vec<Written>) -> Undoable {
        files.retain(|file| file.before != file.after);
        if files.is_empty() {
            return Undoable::default();
        }
        self.next += 1;
        let token = format!("undo-{}", self.next);
        self.held.push_back(Entry {
            token: token.clone(),
            work: work.path().to_owned(),
            files,
        });
        if self.held.len() > KEPT {
            self.held.pop_front();
        }
        Undoable { undo: Some(token) }
    }

    /// Puts back the bytes there were before the change `token` names, all of its files or none.
    ///
    /// # Errors
    /// When the change is no longer held, or a file no longer holds what the change wrote: nothing
    /// is written then.
    pub(crate) fn take_back(
        &mut self,
        store: &mut Store,
        work: &Directory,
        token: &str,
    ) -> Result<Vec<Written>, EngineError> {
        let at = self
            .held
            .iter()
            .position(|entry| entry.token == token && entry.work == work.path())
            .ok_or_else(|| EngineError::NotFound(token.to_owned()))?;
        let back: Vec<Written> = self.held[at]
            .files
            .iter()
            .map(|file| Written {
                path: file.path.clone(),
                before: file.after.clone(),
                after: file.before.clone(),
            })
            .collect();
        write(store, work, &back)?;
        self.held.remove(at);
        Ok(back)
    }
}

/// Writes every file over the bytes it is said to hold, all of them or none.
///
/// # Errors
/// When a file holds other bytes, or the folder does not let it be written: nothing is written.
pub(crate) fn write(
    store: &mut Store,
    work: &Directory,
    files: &[Written],
) -> Result<(), EngineError> {
    for file in files {
        if work.read(&file.path).ok() != file.before {
            return Err(EngineError::ExternalEditConflict);
        }
    }
    let changes: Vec<Change> = files
        .iter()
        .filter(|file| file.before != file.after)
        .map(|file| Change {
            path: file.path.clone(),
            before: file.before.clone(),
            after: file.after.clone(),
            permissions: None,
        })
        .collect();
    store
        .reorder(work, &changes)
        .map_err(crate::engine::refused)
}
