//! A root in the old format is turned to properties when it is saved. Before the first one of a
//! work is turned, a version keeps every root as it was.

use std::path::{Path, PathBuf};

use crate::base::trouble_log::{Level, Line, note};
use crate::roots;
use crate::store::version_names::{BEFORE_CONVERSION, NAMED_PREFIX};
use crate::store::{self, Directory, layout};

/// A root about to be turned to the new format: whether what it was could be kept first.
pub(crate) fn note_conversion(kept: Option<bool>) {
    match kept {
        Some(true) => note(Level::Info, Line::new("format", "root-converted")),
        None => note(
            Level::Error,
            Line::new("format", "root-not-converted").code("version-not-recorded"),
        ),
        Some(false) => {}
    }
}

/// The work and root that writing `after` at `path`, inside the space, would convert.
pub(crate) fn conversion(space: &Path, path: &str, after: &[u8]) -> Option<(PathBuf, String)> {
    let (work, id) = path.split_once('/')?;
    if !layout::is_root_file(Path::new(id)) || !store::keeps(space) {
        return None;
    }
    let work = space.join(work);
    let before = Directory::open(&work).ok()?.read(Path::new(id)).ok()?;
    let turns = roots::turns(
        std::str::from_utf8(&before).ok()?,
        std::str::from_utf8(after).ok()?,
    );
    turns.then(|| (work, id.to_owned()))
}

/// What the version kept before the first conversion of a work is found by.
pub(crate) fn once_key(space: &Path, work: &Path) -> String {
    let scope = work.strip_prefix(space).unwrap_or(work);
    format!("converted:{}", scope.display())
}

pub(crate) fn converted_before(space: &Path, work: &Path) -> bool {
    store::holds_once(space, &once_key(space, work))
}

/// The first conversion of a work records one named version with every root as it is. A later one
/// only records, unnamed, what the roots it converts hold that no version does. `Some(true)` when
/// something was recorded, `None` when it had to be and could not.
pub(crate) fn keep_unconverted(
    space: &Path,
    directory: &Directory,
    work: &Path,
    (ids, date): (&[&str], &str),
) -> Option<bool> {
    if !store::keeps(space) {
        return Some(false);
    }
    if converted_before(space, work) {
        return keep_as_saved(space, directory, work, ids);
    }
    // Every root file, one whose header cannot be read today included.
    let files: Vec<(PathBuf, Vec<u8>)> = roots::root_files(directory.path())
        .ok()?
        .iter()
        .filter_map(|file| {
            let path = file.strip_prefix(directory.path()).ok()?.to_path_buf();
            let bytes = directory.read(&path).ok()?;
            Some((path, bytes))
        })
        .collect();
    let subject = format!("{NAMED_PREFIX}{BEFORE_CONVERSION}");
    let key = once_key(space, work);
    store::record_files(space, directory, &files, (&subject, date), Some(&key)).map(|_| true)
}

/// Puts into an ordinary version what these roots hold that the history does not.
pub(crate) fn keep_as_saved(
    space: &Path,
    directory: &Directory,
    work: &Path,
    ids: &[&str],
) -> Option<bool> {
    let files: Vec<store::SavedFile> = ids
        .iter()
        .filter_map(|id| {
            let bytes = directory.read(Path::new(id)).ok()?;
            Some(store::SavedFile::new(&work.join(id), bytes))
        })
        .collect();
    match store::record(space, &files, true) {
        store::Outcome::Recorded(_) => Some(true),
        store::Outcome::Nothing => Some(false),
        store::Outcome::Failed => None,
    }
}

/// Whether writing these files would convert a root of a work not converted before.
pub(crate) fn would_first_convert(space: &Path, incoming: &[(String, Vec<u8>)]) -> bool {
    incoming.iter().any(|(path, after)| {
        conversion(space, path, after).is_some_and(|(work, _)| !converted_before(space, &work))
    })
}
