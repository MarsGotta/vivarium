//! «Buscar en toda la obra» (P24): where the saved work says what the author wrote, with no AI and no
//! network. It reads the author's own files through the work's directory and writes nothing into it.
//!
//! One result is one sentence, with every match in it marked: counts count sentences. A root's name or
//! alias, and a notebook entry's title, give a result only when nothing else in their file says it.
//!
//! Reading and preparing a text is the costly part, so what a file holds is kept in memory until the file
//! changes. The last answer is kept too, so that asking for more of it does not move its list.

mod gather;
mod lines;
mod recent;
mod results;
mod types;

pub(crate) use gather::{Reading, gather};
pub(crate) use recent::Recent;
pub(crate) use results::Found;
pub use types::{
    SearchArea, SearchAreaResults, SearchContext, SearchCounts, SearchGroup, SearchPage,
    SearchPlace, SearchRange, SearchRecheck, SearchReport, SearchResult, SearchSpeaker, SearchSpot,
    SearchUnread, SearchWordCount,
};

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use crate::base::locks::lock;
use crate::store::Directory;
use crate::store::stamps::{FileStamp, file_stamp};

/// How many results come at a time, and how many a place holds before it folds into groups.
pub(crate) const PAGE: usize = 50;

/// What the searches of one engine keep between them. All of it can be thrown away.
#[derive(Default)]
pub(crate) struct Memory {
    /// The number of the newest search: an older one gives up.
    newest: AtomicU64,
    files: Mutex<HashMap<PathBuf, (FileStamp, gather::Parsed)>>,
    last: Mutex<Option<(String, String, Arc<Found>)>>,
    pub(crate) recent: Mutex<Recent>,
}

/// One search's turn: it is over as soon as a newer one starts.
pub(crate) struct Turn<'a> {
    memory: &'a Memory,
    number: u64,
}

impl Turn<'_> {
    pub(crate) fn is_over(&self) -> bool {
        self.memory.newest.load(Ordering::Relaxed) != self.number
    }
}

impl Memory {
    pub(crate) fn begin(&self) -> Turn<'_> {
        let number = self.newest.fetch_add(1, Ordering::Relaxed) + 1;
        Turn {
            memory: self,
            number,
        }
    }

    pub(crate) fn keep(&self, work: &str, text: &str, found: &Arc<Found>) {
        *lock(&self.last) = Some((work.to_owned(), text.to_owned(), Arc::clone(found)));
    }

    pub(crate) fn kept(&self, work: &str, text: &str) -> Option<Arc<Found>> {
        lock(&self.last)
            .as_ref()
            .filter(|(of, asked, _)| of == work && asked == text)
            .map(|(_, _, found)| Arc::clone(found))
    }

    /// What a file of the work holds, read again only when the file changed. None when it cannot be read.
    pub(crate) fn parsed(
        &self,
        work: &Directory,
        file: &Path,
        read: impl FnOnce(&str) -> Option<gather::Parsed>,
    ) -> Result<gather::Parsed, Unread> {
        let path = work.path().join(file);
        let stamp = match fs::symlink_metadata(&path) {
            Ok(meta) if meta.is_file() => file_stamp(&meta),
            Ok(_) => return Err(Unread::Absent),
            Err(error) => return Err(Unread::of(&error)),
        };
        if let Some((seen, parsed)) = lock(&self.files).get(&path)
            && *seen == stamp
        {
            return Ok(parsed.clone());
        }
        let bytes = work.read(file).map_err(|error| Unread::of(&error))?;
        let text = String::from_utf8(bytes).map_err(|_| Unread::Unreadable)?;
        let parsed = read(&text).ok_or(Unread::Unreadable)?;
        lock(&self.files).insert(path, (stamp, parsed.clone()));
        Ok(parsed)
    }
}

/// Why a file gave nothing to search.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Unread {
    /// It is not there.
    Absent,
    /// It is there and cannot be read.
    Unreadable,
}

impl Unread {
    fn of(error: &std::io::Error) -> Self {
        if error.kind() == std::io::ErrorKind::NotFound {
            Self::Absent
        } else {
            Self::Unreadable
        }
    }
}

#[cfg(test)]
mod tests;
