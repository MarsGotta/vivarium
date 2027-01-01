//! What can be taken back: the files a change wrote, with their bytes before and after it, held in
//! memory while the app runs. Taking a change back puts exactly the bytes there were, and only when
//! every file still holds what the change wrote.

use std::collections::VecDeque;
use std::path::PathBuf;
use std::sync::LazyLock;
use std::sync::atomic::{AtomicU64, Ordering};

use serde::Serialize;
use ts_rs::TS;

use crate::base::error::EngineError;
use crate::base::random;
use crate::store::{Change, Directory, Store};

/// How many changes are kept: the toast of an older one is long gone.
const KEPT: usize = 40;

/// Counts the changes kept since the app started: a journal is new each time a space is opened, and a
/// token of an earlier one, kept by a card of a conversation, must name no change of this one.
static LAST: AtomicU64 = AtomicU64::new(0);

/// Tells the tokens of this run of the app from those of another: a card keeps its own on disk, and the phone keeps its
/// «Deshacer» on screen while the Mac starts again.
static RUN: LazyLock<String> = LazyLock::new(|| random::short().unwrap_or_default());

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
    held: VecDeque<Entry>,
}

impl Journal {
    /// Keeps a change of `work` and says what takes it back. Files left as they were are not kept.
    pub(crate) fn keep(&mut self, work: &Directory, mut files: Vec<Written>) -> Undoable {
        files.retain(|file| file.before != file.after);
        if files.is_empty() {
            return Undoable::default();
        }
        let change = LAST.fetch_add(1, Ordering::Relaxed) + 1;
        let token = format!("undo-{}-{change}", *RUN);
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
        let back: Vec<Written> = self
            .written(work, token)?
            .iter()
            .map(|file| Written {
                path: file.path.clone(),
                before: file.after.clone(),
                after: file.before.clone(),
            })
            .collect();
        write(store, work, &back)?;
        self.forget(token);
        Ok(back)
    }

    /// What the change `token` names wrote, while it is held.
    ///
    /// # Errors
    /// When it is not.
    pub(crate) fn written(&self, work: &Directory, token: &str) -> Result<&[Written], EngineError> {
        self.held
            .iter()
            .find(|entry| entry.token == token && entry.work == work.path())
            .map(|entry| entry.files.as_slice())
            .ok_or_else(|| EngineError::NotFound(token.to_owned()))
    }

    /// The change was taken back: it is not taken back twice.
    pub(crate) fn forget(&mut self, token: &str) {
        self.held.retain(|entry| entry.token != token);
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
    store.reorder(work, &changes).map_err(EngineError::from)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A card of the assistants keeps its token in its conversation, which the next run of the app reads.
    #[test]
    fn a_token_names_a_change_of_its_own_run_of_the_app() -> Result<(), Box<dyn std::error::Error>>
    {
        let folder = tempfile::tempdir()?;
        let work = Directory::open(folder.path())?;
        let mut journal = Journal::default();
        let written = Written {
            path: PathBuf::from("notebook/notes/salt.md"),
            before: None,
            after: Some(b"Salt".to_vec()),
        };
        let kept = journal.keep(&work, vec![written]).undo;
        let token = kept.ok_or("nothing was kept")?;
        assert_eq!(RUN.len(), 8);
        let change = token.strip_prefix(&format!("undo-{}-", *RUN));
        let change = change.ok_or("the token does not say its run")?;
        assert!(journal.written(&work, &token).is_ok());
        let of_another_run = format!("undo-00000000-{change}");
        assert!(journal.written(&work, &of_another_run).is_err());
        assert!(journal.written(&work, &format!("undo-{change}")).is_err());
        Ok(())
    }
}
