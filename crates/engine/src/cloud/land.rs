//! Taking in what the copy brought: the files are written first, through the store and only over the bytes the join read, and then one
//! commit joins both histories. A join that is cut is made again: what was written is the same on both sides by then.

use std::collections::BTreeMap;
use std::path::Path;

use crate::cloud::{self, Disk, Join, Side, Unwritten};
use crate::store::{self, Directory};

/// What a join would write, not written yet: each path with its bytes.
pub(crate) type Unkept = Vec<(String, Vec<u8>)>;

#[cfg(test)]
pub(crate) type During = (&'static str, Box<dyn FnOnce()>);

/// Whether the file a rename of only the spelling takes away has been moved already, on a volume that tells the two apart,
/// and whether what is there is what the join read or what it writes: written already, when a landing is finished after a cut.
pub(crate) fn already_there(space: &Directory, gone: &Side, new: &Side) -> (bool, bool) {
    let read = |path: &str| space.read(Path::new(path)).ok();
    let current = read(&gone.path);
    let moved = current.is_none() && [&gone.was, &new.now].contains(&&read(&new.path));
    (moved, moved || current == gone.was || current == new.now)
}

/// Who made a version of the copy, and when.
pub(crate) fn made_by(git: &store::Git, commit: &str) -> (Option<String>, u32) {
    let format = "--format=%ct%x00%(trailers:key=Vivarium-Device,valueonly)";
    let told = git
        .read(&["log", "-1", format, commit], &[])
        .unwrap_or_default();
    let told = String::from_utf8_lossy(&told);
    let (at, device) = told.split_once('\0').unwrap_or_default();
    (
        device.lines().next().map(cloud::shown),
        at.parse().unwrap_or(0),
    )
}

pub(crate) fn identity(space: &Directory, side: &Side) -> Option<(u64, u64)> {
    cloud::identity_at(space.path(), &side.path)
}

/// The files the join takes away and the ones it writes that are one file to the volume: the same name, spelled another way.
pub(crate) fn respelt<'a>(space: &Directory, writes: &'a [Side]) -> Vec<(&'a Side, &'a Side)> {
    let gone = writes.iter().filter(|side| side.now.is_none());
    gone.filter_map(|gone| {
        let here = identity(space, gone)?;
        let new = writes.iter().find(|side| {
            side.was.is_none() && side.now.is_some() && identity(space, side) == Some(here)
        })?;
        Some((gone, new))
    })
    .collect()
}

/// What the join would write, by path.
pub(crate) fn contents(join: &Join) -> Unkept {
    let writes = join.writes.iter();
    writes
        .filter_map(|side| Some((side.path.clone(), side.now.clone()?)))
        .collect()
}

/// Why a file of a join was not written.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Missed {
    /// It holds something else than the join read: hers, saved or being typed meanwhile.
    Changed,
    /// The folder does not take it.
    Stuck,
    /// Git could not say what is there.
    Untold,
}

impl From<store::WriteError> for Missed {
    fn from(error: store::WriteError) -> Self {
        match error {
            store::WriteError::Changed => Missed::Changed,
            _ => Missed::Stuck,
        }
    }
}

/// What each renamed file held when it was renamed, by its new name.
pub(crate) type Renamed<'a> = BTreeMap<&'a str, Option<&'a Vec<u8>>>;

/// Whether the disk still has what was noted of a file it did not take. With no id for what it holds, the note says nothing:
/// the turn fails and it stays as it is.
pub(crate) fn noted(
    space: &Directory,
    waits: Option<&Unwritten>,
    disk: &Disk,
) -> Result<bool, Missed> {
    let git = store::cloud_git(space.path());
    waits.map_or(Ok(false), |waits| {
        waits.still(&git, disk).ok_or(Missed::Untold)
    })
}
