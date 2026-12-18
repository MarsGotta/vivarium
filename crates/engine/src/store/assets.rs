//! A file's own folder of pictures goes where the file goes.
//!
//! A part, a note or a root keeps its pictures beside it in `<stem>.assets/`. When the file moves (to another chapter or episode, into a
//! folder it is made, to a group) that folder goes with it, file by file through the store's checked change, each over the bytes it held
//! and with the permissions it had; nothing is left behind, and what was there is never replaced. Deleting a file takes none of it: the
//! pictures stay where they are, so that a file brought back from «Borrados» finds them again.
//!
//! The one helper for every kind of move: the tree's moves call it with the changes they build, and so can the roots' moves.

use std::path::{Path, PathBuf};

use vivarium_core::assets_folder;

use super::{Change, Directory, remove_empty_dir};
use crate::error::EngineError;

/// How deep a folder of pictures may go, and how many files it may hold, for a move to carry it.
const DEPTH_LIMIT: usize = 4;
const FILE_LIMIT: usize = 2_000;

/// A folder of pictures that went with its file: where it was and where it is now, relative to the work.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct AssetsMove {
    pub(crate) from: PathBuf,
    pub(crate) to: PathBuf,
}

impl AssetsMove {
    /// The name of the folder before and after (`part-2.assets`), what the paths that name it are written with.
    pub(crate) fn names(&self) -> Option<(&str, &str)> {
        Some((
            self.from.file_name()?.to_str()?,
            self.to.file_name()?.to_str()?,
        ))
    }
}

fn gather(
    work: &Directory,
    folder: &Path,
    depth: usize,
    found: &mut Vec<PathBuf>,
) -> Result<(), EngineError> {
    if depth > DEPTH_LIMIT || found.len() > FILE_LIMIT {
        return Err(EngineError::Invalid("too many pictures to move".to_owned()));
    }
    let mut entries = work.entries(folder)?;
    entries.sort();
    for (name, is_folder) in entries {
        let path = folder.join(name);
        if is_folder {
            gather(work, &path, depth + 1, found)?;
        } else {
            found.push(path);
        }
    }
    Ok(())
}

/// The changes that create a picture at its new place and take it from the old one, keeping its permissions.
fn move_file(
    work: &Directory,
    (old, new): (&Path, &Path),
    file: PathBuf,
    changes: &mut Vec<Change>,
) -> Result<(), EngineError> {
    let bytes = work.read(&file)?;
    let permissions = work.open_regular(&file)?.metadata()?.permissions();
    let inside = file
        .strip_prefix(old)
        .map_err(|_| EngineError::Invalid("a picture is not inside its folder".to_owned()))?;
    let target = new.join(inside);
    changes.push(Change {
        path: file,
        before: Some(bytes.clone()),
        after: None,
        permissions: None,
    });
    changes.push(Change {
        path: target,
        before: None,
        after: Some(bytes),
        permissions: Some(permissions),
    });
    Ok(())
}

/// Adds to `changes` what carries the folder of pictures of the file `from` to the one the file `to` has: each picture is created at its
/// new place and taken from the old, and nothing is added when the file has no folder or does not change its folder. The move is refused
/// when the new place already holds something.
///
/// # Errors
/// When the folder is too big to carry, cannot be read, or the place it would take is in use.
pub(crate) fn carry(
    work: &Directory,
    (from, to): (&str, &str),
    changes: &mut Vec<Change>,
) -> Result<Option<AssetsMove>, EngineError> {
    let (Some(old), Some(new)) = (assets_folder(from), assets_folder(to)) else {
        return Ok(None);
    };
    if old == new {
        return Ok(None);
    }
    let (old, new) = (PathBuf::from(old), PathBuf::from(new));
    let mut files = Vec::new();
    match gather(work, &old, 0, &mut files) {
        Ok(()) if !files.is_empty() => {}
        Ok(()) | Err(EngineError::NotFound(_)) => return Ok(None),
        Err(error) => return Err(error),
    }
    if std::fs::symlink_metadata(work.path().join(&new)).is_ok() {
        return Err(EngineError::Invalid(
            "the folder of pictures the file would take is in use".to_owned(),
        ));
    }
    for file in files {
        move_file(work, (&old, &new), file, changes)?;
    }
    Ok(Some(AssetsMove { from: old, to: new }))
}

/// Takes away the folders of pictures that a move emptied, the innermost first. A folder that still holds something stays.
pub(crate) fn clear_emptied(work: &Path, moved: &[AssetsMove]) {
    for one in moved {
        let mut folders = vec![one.from.clone()];
        let mut at = 0;
        while at < folders.len() {
            let here = folders[at].clone();
            if let Ok(entries) = std::fs::read_dir(work.join(&here)) {
                folders.extend(
                    entries
                        .flatten()
                        .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_dir()))
                        .map(|entry| here.join(entry.file_name())),
                );
            }
            at += 1;
        }
        for folder in folders.iter().rev() {
            let _ = remove_empty_dir(&work.join(folder));
        }
    }
}
