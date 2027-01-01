//! The Mac's side of a sync once it holds every file the phone named: it decides everything first (`deciding.rs`), notes what it is
//! about to do, does it one file at a time, records it in the history and tells the phone what it holds now.

use std::collections::BTreeMap;

use crate::phone::rounds::{FileState, Found, SyncContext, covers};
use crate::store::places::{Agreed, moved_path};
use crate::store::{Directory, Ledger, Past, Planned, hash};

/// The biggest file of the Mac's own that a sync puts in the history.
pub(crate) const KEPT_WHOLE: u64 = 1024 * 1024;

/// The file where the Mac notes what it takes of a phone's sync, in its folder.
pub(crate) fn note_at<'a>(context: &'a SyncContext<'_>) -> Option<(Directory, &'a str)> {
    let name = context.noted.file_name()?.to_str()?;
    let folder = context.noted.parent()?;
    std::fs::create_dir_all(folder).ok()?;
    Some((Directory::open(folder).ok()?, name))
}

/// What the Mac noted of this phone's last sync.
pub(crate) fn last_sync(context: &SyncContext<'_>) -> Option<Past> {
    let (folder, name) = note_at(context)?;
    Past::read(&folder, name)
}

/// Starts the note of the sync `id`, in place of the last one. What the last one wrote and the history may not hold goes on in it, and
/// comes back.
pub(crate) fn start_note(
    context: &SyncContext<'_>,
    id: &str,
    space: Option<String>,
) -> Option<(Ledger, Vec<String>)> {
    let (folder, name) = note_at(context)?;
    let unrecorded: Vec<Planned> = Past::read(&folder, name)
        .filter(|past| !past.recorded)
        .map(|past| past.paths().map(only_the_path).collect())
        .unwrap_or_default();
    let mut ledger = Ledger::start(&folder, name, id, space).ok()?;
    ledger.plan(&unrecorded).ok()?;
    Some((ledger, unrecorded.into_iter().map(|one| one.at).collect()))
}

/// Whether there is something at a path or, for a folder, below it.
pub(crate) fn holds<T>(files: &BTreeMap<String, T>, at: &str) -> bool {
    files.keys().any(|path| covers([at], path))
}

pub(crate) fn only_the_path(path: &str) -> Planned {
    Planned {
        at: path.to_owned(),
        before: None,
        after: None,
        agreed: Vec::new(),
    }
}

/// Goes on with the note of the sync `id`, when it is the last one.
pub(crate) fn go_on(context: &SyncContext<'_>, id: &str) -> Option<Ledger> {
    let (folder, name) = note_at(context)?;
    Ledger::go_on(&folder, name, id).ok().flatten()
}

/// What the phone says of one of its files.
#[derive(Clone, Copy)]
pub(crate) struct Told<'a> {
    pub(crate) state: &'a FileState,
    /// Its text comes in another round.
    pub(crate) later: bool,
}

pub(crate) fn found(bytes: &[u8]) -> Found {
    Found {
        hash: hash(bytes),
        size: bytes.len() as u64,
    }
}

pub(crate) fn moved(from: &str, to: &str) -> Agreed {
    Agreed::Moved {
        from: from.to_owned(),
        to: to.to_owned(),
    }
}

/// Says what both hold by the names the phone has until it renames a work's folder as the Mac did.
pub(crate) fn on_the_phone(agreed: &mut Agreed, renamed: &[(String, String)]) {
    let back = |path: &mut String| {
        if let Some(old) = renamed
            .iter()
            .find_map(|(was, now)| moved_path(path, now, was))
        {
            *path = old;
        }
    };
    match agreed {
        Agreed::Moved { from, to } => {
            back(from);
            back(to);
        }
        Agreed::Text { path, .. } | Agreed::Notes { path, .. } => back(path),
    }
}
