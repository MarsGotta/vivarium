//! The folder a branch keeps its branches in. One that is a single file takes a folder of its name in the same step that puts
//! something in it, with its text in `branch.md`.

use std::collections::BTreeSet;
use std::ffi::OsStr;
use std::path::{Path, PathBuf};

use super::place::{Going, free_place};
use super::reorder::invalid_move;
use super::{Locations, Node};
use crate::base::error::EngineError;
use crate::store::{Change, Directory, managed_path, remove_empty_dir};

/// Where the branches of `node` are, or would be if it is a single file.
pub(super) fn of(node: &Node) -> PathBuf {
    let file = Path::new(&node.id);
    match (&node.dir, file.parent()) {
        (Some(_), Some(folder)) => folder.to_owned(),
        _ => file.with_extension(""),
    }
}

/// The identifier of the single file `node` and the one its text has once it is a folder. The old one stays valid, and the text,
/// its comments and its dismissed mentions go with it unchanged.
pub(super) fn taken(
    work: &Directory,
    node: &Node,
    locations: &Locations,
) -> Result<(String, String), EngineError> {
    let beside = of(node);
    let beside = beside.parent().unwrap_or(Path::new("branches"));
    let moves = free_place(work, beside, &Going::file(&node.id, true)?, locations)?;
    moves.into_iter().next().ok_or_else(invalid_move)
}

/// The folder that holds what goes into `parent`: the top of the work, that of `parent`, or the one its single file is about to
/// take, as `taken` says it.
pub(super) fn holding(
    nodes: &[Node],
    parent: Option<usize>,
    taken: Option<&(String, String)>,
) -> PathBuf {
    let taken = taken.and_then(|(_, to)| Path::new(to).parent());
    match (taken, parent) {
        (Some(folder), _) => folder.to_owned(),
        (None, Some(parent)) => of(&nodes[parent]),
        (None, None) => PathBuf::from("branches"),
    }
}

/// How deep a folder of branches may go, and how many files it may hold, for it to go whole.
const DEPTH_LIMIT: usize = 32;
const FILE_LIMIT: usize = 10_000;

/// What goes with a folder of branches: every file of the work's in it, with the bytes it holds now, and the folders that held
/// them, the innermost first.
pub(crate) struct Contents {
    pub(crate) files: Vec<(PathBuf, Vec<u8>)>,
    pub(crate) folders: Vec<PathBuf>,
}

/// Reads what goes when the branch of `folder` is deleted or moved: what it holds, what was set aside in it and its notes.
pub(super) fn contents(work: &Directory, folder: &Path) -> Result<Contents, EngineError> {
    let mut found = Contents {
        files: Vec::new(),
        folders: Vec::new(),
    };
    gather(work, folder, 0, &mut found)?;
    found.folders.push(folder.to_path_buf());
    Ok(found)
}

fn within_limits(depth: usize, found: &Contents) -> Result<(), EngineError> {
    if depth > DEPTH_LIMIT || found.files.len() > FILE_LIMIT {
        return Err(EngineError::Invalid(
            "too much in one folder to take at once".to_owned(),
        ));
    }
    Ok(())
}

/// Every file of the work's below `folder`, and every folder in it, as the work's opened directory lists them. What else is there,
/// a `.DS_Store` or a file she put by hand, stays where it is with the folder that holds it.
fn gather(
    work: &Directory,
    folder: &Path,
    depth: usize,
    found: &mut Contents,
) -> Result<(), EngineError> {
    within_limits(depth, found)?;
    let mut entries = work.entries(folder)?;
    entries.sort();
    entries.retain(|(name, is_folder)| !holds_pictures(name, *is_folder));
    for (name, is_folder) in entries {
        let path = folder.join(name);
        if is_folder {
            gather(work, &path, depth + 1, found)?;
            found.folders.push(path);
        } else if managed_path(&path) {
            let bytes = work.read(&path)?;
            found.files.push((path, bytes));
        }
    }
    Ok(())
}

/// Whether an entry is the folder where a branch keeps its pictures. They go with its file, and stay when it is deleted: what is
/// brought back finds them again.
fn holds_pictures(name: &OsStr, is_folder: bool) -> bool {
    is_folder && name.to_string_lossy().ends_with(".assets")
}

/// Takes away the folders that the files written back leave empty, the innermost first: one with anything in it stays.
pub(crate) fn clear_left(work: &Path, back: &[Change]) {
    let mut folders: BTreeSet<&Path> = back
        .iter()
        .filter(|change| change.after.is_none())
        .flat_map(|change| change.path.ancestors().skip(1))
        .filter(|folder| !folder.as_os_str().is_empty())
        .collect();
    while let Some(folder) = folders.pop_last() {
        let _ = remove_empty_dir(&work.join(folder));
    }
}
