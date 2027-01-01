//! How what somebody else brings gets into the folder without touching what the author is typing, whoever brought it: why something
//! waits, what hangs from a file that goes to another place, and when a path is the one an editor holds.

use std::io;
use std::path::{Path, PathBuf};
use std::time::Duration;

use vivarium_core::normalize_name;

use crate::base::error::EngineError;
use crate::base::trouble_log::{Heeded, Line, Why, variant};
use crate::store::branch_records::BranchRecord;
use crate::store::spelling::{Spelling, spelling};
use crate::store::{self, Directory, WriteError, review};
use crate::tree;
use crate::writing::comments;

/// How long after the editor last said she was typing what she typed may not be in the file.
pub(crate) const TYPING: Duration = Duration::from_secs(30);

/// The words that say why something was not done, which the phone is told as they are.
pub(crate) mod why {
    /// She is typing in it: it waits for her to stop.
    pub(crate) const TYPING: &str = "typing";
    /// She has it open: it waits until she does not.
    pub(crate) const OPEN: &str = "open";
    /// It changed while it was being written: the next time takes it.
    pub(crate) const AGAIN: &str = "again";
    /// The disk did not take it.
    pub(crate) const FAILED: &str = "failed";
}

/// Why something was not done: a reason she is told, or what the disk said.
#[derive(Debug)]
pub(crate) enum NotDone {
    Waits(&'static str),
    Failed(io::Error),
}

impl Why for NotDone {
    fn why(&self, line: Line) -> Option<Line> {
        Some(line.code(&variant(self)))
    }
}

impl NotDone {
    /// The reason, for a side that goes on with the rest.
    pub(crate) fn reason(&self) -> &'static str {
        match self {
            NotDone::Waits(reason) => reason,
            NotDone::Failed(_) => why::FAILED,
        }
    }
}

impl From<WriteError> for NotDone {
    fn from(error: WriteError) -> Self {
        match error {
            WriteError::Changed => NotDone::Waits(why::AGAIN),
            WriteError::Io(error) => error.into(),
        }
    }
}

impl From<io::Error> for NotDone {
    fn from(error: io::Error) -> Self {
        match error.kind() {
            io::ErrorKind::NotFound | io::ErrorKind::AlreadyExists => NotDone::Waits(why::AGAIN),
            _ => NotDone::Failed(error),
        }
    }
}

/// The work and the file inside it.
pub(crate) fn in_work(path: &str) -> Option<(&str, &str)> {
    path.split_once('/')
}

/// The files kept for a part in its work's hidden folder: its notes and where they are in the text, the two first, then the rest.
pub(crate) fn notes_of(path: &str) -> Vec<String> {
    let Some((work, file)) = in_work(path).filter(|_| path.ends_with(".md")) else {
        return Vec::new();
    };
    BranchRecord::ALL
        .iter()
        .map(|record| format!("{work}/{}", record.of(file).display()))
        .collect()
}

/// Has the files of a work that name a part by its place name it by its new one. Says which they are.
pub(crate) fn carry_references(
    store: &mut store::Store,
    space: &Directory,
    from: &str,
    to: &str,
) -> Result<Vec<(String, String)>, NotDone> {
    let (Some((work, was)), Some((other, is))) = (in_work(from), in_work(to)) else {
        return Ok(Vec::new());
    };
    if work != other {
        return Ok(Vec::new());
    }
    let folder = space.path().join(work);
    let changed = follow_references(store, &folder, was, is)?;
    // The sync records them on the Mac with the rest, and nothing of it travels to make a version of it on the phone.
    let written: Vec<&Path> = changed.iter().map(PathBuf::as_path).collect();
    store.versioned_paths(&folder, &written);
    let paths = changed
        .iter()
        .map(|file| format!("{work}/{}", file.display()));
    Ok(paths.map(|path| (path.clone(), path)).collect())
}

pub(crate) fn name_of(path: &Path) -> String {
    normalize_name(&path.to_string_lossy())
}

/// Whether `open` is `path` or is in it, whichever way each writes its case and its accents.
pub(crate) fn below(open: &Path, path: &Path) -> bool {
    Path::new(&name_of(open)).starts_with(name_of(path))
}

/// The part is at its new place already: notes that cannot follow it stay at the old one, and are noted.
pub(crate) fn bring_notes_of(
    store: &mut store::Store,
    space: &Directory,
    from: &str,
    to: &str,
) -> Vec<(String, String)> {
    let followed = |notes: io::Result<Vec<_>>| notes.noted("sync", "notes-not-carried");
    // With another part at the old place, the notes there may be its own.
    let joined = match spelling(space, from) {
        Spelling::Exact => None,
        _ => followed(join_notes(store, space, from, to)),
    };
    let mut hidden = joined.unwrap_or_default();
    let _files = review::lock_works(space, &[from, to]);
    hidden.extend(followed(carry_notes(store, space, from, to)).unwrap_or_default());
    hidden
}

/// Removes the folders a part left empty inside its work's branches.
pub(crate) fn clear_folders(space: &Directory, path: &str) {
    if let Some((work, file)) = in_work(path)
        && let Some((top, _)) = file.split_once('/')
    {
        store::clear_emptied(space, path, &format!("{work}/{top}"));
    }
}

/// Puts the notes kept for a part with the ones there are already at its new place, and leaves none at the old one.
pub(crate) fn join_notes(
    store: &mut store::Store,
    space: &Directory,
    from: &str,
    to: &str,
) -> io::Result<Vec<(String, String)>> {
    let there = |path: &String| spelling(space, path) == Spelling::Exact;
    let (was, is) = (notes_of(from), notes_of(to));
    // The two first are the notes and where they are in the text.
    let both = was.first().is_some_and(there) && is.iter().take(2).any(there);
    let (Some((work, branch)), Some((other, now))) = (in_work(from), in_work(to)) else {
        return Ok(Vec::new());
    };
    if !both || from == to {
        return Ok(Vec::new());
    }
    let open = |work: &str| Directory::open(&space.path().join(work));
    comments::join_notes(
        store,
        (&open(work)?, Path::new(branch)),
        (&open(other)?, Path::new(now)),
    )
    .map_err(|error| io::Error::other(error.to_string()))?;
    Ok(was.into_iter().zip(is).take(2).collect())
}

/// Takes the notes kept for a file to its new place, unless there are some there already.
pub(crate) fn carry_notes(
    store: &mut store::Store,
    space: &Directory,
    from: &str,
    to: &str,
) -> io::Result<Vec<(String, String)>> {
    let mut carried = Vec::new();
    for (was, is) in notes_of(from).into_iter().zip(notes_of(to)) {
        let there = spelling(space, &was) == Spelling::Exact;
        if there && spelling(space, &is) != Spelling::Exact {
            store.relocate(space, &was, &is)?;
            carried.push((was, is));
        }
    }
    Ok(carried)
}

/// Makes the references to a part by its old place, and the records that name it, say its new one. Says which files it wrote.
pub(crate) fn follow_references(
    store: &mut store::Store,
    work: &Path,
    from: &str,
    to: &str,
) -> Result<Vec<PathBuf>, NotDone> {
    let work = Directory::open(work)?;
    tree::follow_references(store, &work, from, to).map_err(|error| match error {
        EngineError::ExternalEditConflict => NotDone::Waits(why::AGAIN),
        error => NotDone::Failed(io::Error::other(error.to_string())),
    })
}
