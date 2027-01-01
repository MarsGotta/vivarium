//! The place a branch takes when it moves. What an earlier one left under a name, a record of the app's or a folder of pictures, is
//! neither written over nor taken up by another: the branch takes another name.

use std::ffi::OsStr;
use std::path::{Path, PathBuf};

use vivarium_core::assets_folder;

use super::reorder::invalid_move;
use super::{Locations, kept_of};
use crate::base::error::EngineError;
use crate::store::Directory;
use crate::store::branch_records::BranchRecord;

/// A branch about to take another place.
pub(super) struct Going {
    /// What it would go on being called.
    name: String,
    /// Whether it is a folder where it arrives.
    folder: bool,
    /// The folder it leaves, whose files keep their places within the one they arrive in; none when one file goes to the new
    /// path itself.
    leaves: Option<String>,
    /// The identifiers that go.
    ids: Vec<String>,
}

impl Going {
    /// The one file of `id`, which arrives as a folder of its name or as a file.
    pub(super) fn file(id: &str, folder: bool) -> Result<Self, EngineError> {
        Ok(Self {
            name: named(Path::new(id).file_stem())?,
            folder,
            leaves: None,
            ids: vec![id.to_owned()],
        })
    }

    /// The folder `leaves` with what it holds, each by its identifier.
    pub(super) fn folder(leaves: String, ids: Vec<String>) -> Result<Self, EngineError> {
        Ok(Self {
            name: named(Path::new(&leaves).file_name())?,
            folder: true,
            leaves: Some(leaves),
            ids,
        })
    }

    /// What it would take in `folder` under its name, numbered past the first, and the file it would have there.
    fn under(&self, folder: &Path, suffix: u32) -> (PathBuf, PathBuf) {
        let mut name = self.name.clone();
        if suffix > 0 {
            name = format!("{name}-{suffix}");
        }
        if self.folder {
            let entry = folder.join(name);
            let file = entry.join("branch.md");
            return (entry, file);
        }
        let file = folder.join(format!("{name}.md"));
        (file.clone(), file)
    }

    /// The moves when the branch's file takes the place `to`.
    fn moves(&self, to: &str) -> Result<Vec<(String, String)>, EngineError> {
        let arrives = to.strip_suffix("/branch.md");
        let moved = |id: &String| {
            let there = match &self.leaves {
                None => to.to_owned(),
                Some(leaves) => {
                    let inside = id.strip_prefix(leaves).ok_or_else(invalid_move)?;
                    format!("{}{inside}", arrives.ok_or_else(invalid_move)?)
                }
            };
            Ok((id.clone(), there))
        };
        self.ids.iter().map(moved).collect()
    }
}

fn named(name: Option<&OsStr>) -> Result<String, EngineError> {
    let name = name.and_then(OsStr::to_str).ok_or_else(invalid_move)?;
    Ok(name.to_owned())
}

/// The moves that take a branch into `folder`: under the name it has, or else under the first that nothing there has and where
/// nothing is in the way of what goes.
pub(super) fn free_place(
    work: &Directory,
    folder: &Path,
    going: &Going,
    locations: &Locations,
) -> Result<Vec<(String, String)>, EngineError> {
    for suffix in 0..1000 {
        let (entry, file) = going.under(folder, suffix);
        if work.has_name(&entry)? {
            continue;
        }
        let moves = going.moves(file.to_str().ok_or_else(invalid_move)?)?;
        if is_clear(work, locations, &moves)? {
            return Ok(moves);
        }
    }
    Err(invalid_move())
}

fn is_clear(
    work: &Directory,
    locations: &Locations,
    moves: &[(String, String)],
) -> Result<bool, EngineError> {
    for (from, to) in moves {
        if !locations.available(to, Some(from))
            || in_the_way(work, locations, (from, to))?
            || pictures_in_the_way(work, (from, to))?
        {
            return Ok(false);
        }
    }
    Ok(true)
}

/// Whether `from` has a folder of pictures and another already stands where it would go.
fn pictures_in_the_way(work: &Directory, (from, to): (&str, &str)) -> Result<bool, EngineError> {
    match (assets_folder(from), assets_folder(to)) {
        (Some(own), Some(there)) if own != there => {
            Ok(work.has_name(Path::new(&own))? && work.has_name(Path::new(&there))?)
        }
        _ => Ok(false),
    }
}

/// Whether a record kept at `to` is another branch's, which `from` may not take up, or one of its own would be written over it.
/// The records of a place `from` had before are its own history.
fn in_the_way(
    work: &Directory,
    locations: &Locations,
    (from, to): (&str, &str),
) -> Result<bool, EngineError> {
    if !kept_of(work, to)? {
        return Ok(false);
    }
    if !locations.past(from).any(|past| past == to) {
        return Ok(true);
    }
    for &record in BranchRecord::ALL {
        if work.has_name(&record.of(from))? && work.has_name(&record.of(to))? {
            return Ok(true);
        }
    }
    Ok(false)
}
