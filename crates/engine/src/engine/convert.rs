//! A root in the old format is turned to properties when it is saved. Before the first one of a
//! work is turned, a version keeps every root as it was.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use vivarium_core::{has_old_fields, split};

use super::{Engine, EngineEvent};
use crate::error::EngineError;
use crate::payload::RootView;
use crate::roots::{self, OpenRoot, Telling};
use crate::store::{self, Directory};
use crate::tree::{self, Locations};
use crate::trouble_log::{Level, Line, note};

/// The name of the version kept before the first conversion.
const BEFORE: &str = "Antes de convertir al formato nuevo";

impl Engine {
    /// A root's card as it reads at a branch: what a preview over a mention there shows (P6).
    ///
    /// # Errors
    /// When the root or the branch is not there.
    pub fn root_at(
        &self,
        work_id: &str,
        root_id: &str,
        branch_id: &str,
    ) -> Result<RootView, EngineError> {
        let work = self.work(work_id)?;
        let directory = Directory::open(&work)?;
        let nodes = tree::scan_open(&directory, &self.work_kit(&work));
        let at = nodes
            .iter()
            .position(|node| node.id == branch_id)
            .ok_or_else(|| EngineError::NotFound(branch_id.to_owned()))?;
        let locations = Locations::read(&directory)?;
        let telling = Telling::new(&nodes, &locations, at);
        let root = OpenRoot::read(&work, root_id)?;
        Ok(root.view_at(&self.root_types_for(&work), &telling))
    }

    /// Whether this save may turn the root: it says something the old way, and the version it needs
    /// first was kept. A space without versions turns it anyway.
    pub(super) fn may_convert(&self, space: &Path, work: &Path, root: &OpenRoot) -> bool {
        let fields = roots::old_fields_of_file(root.source());
        if !has_old_fields(split(root.source()).front, fields) {
            return false;
        }
        self.keep_first(space, work, &[root.id()])
    }

    /// Keeps what converting the roots `ids` of a work needs kept first. `false` when it could not
    /// be, so nothing may be converted. A space without versions has nothing to keep.
    pub(super) fn keep_first(&self, space: &Path, work: &Path, ids: &[&str]) -> bool {
        let Ok(directory) = Directory::open(work) else {
            return false;
        };
        let kept = keep_unconverted(space, &directory, work, (ids, &(self.now)()));
        note_conversion(kept);
        match kept {
            Some(true) => {
                let _ = self.events.send(EngineEvent::VersionsChanged);
                true
            }
            found => found.is_some(),
        }
    }

    /// Whether writing these files would convert a root of a work not converted before.
    pub(super) fn would_first_convert(&self, space: &Path, incoming: &[(String, Vec<u8>)]) -> bool {
        incoming.iter().any(|(path, after)| {
            conversion(space, path, after).is_some_and(|(work, _)| !converted_before(space, &work))
        })
    }

    /// Keeps what is needed before files that came from elsewhere are written over roots in the old
    /// format they would convert. Says whether it recorded any version.
    pub(super) fn keep_before_arrival<'a>(
        &self,
        space: &Path,
        incoming: impl Iterator<Item = (&'a str, &'a [u8])>,
    ) -> bool {
        let mut works: BTreeMap<PathBuf, Vec<String>> = BTreeMap::new();
        for (work, id) in incoming.filter_map(|(path, after)| conversion(space, path, after)) {
            works.entry(work).or_default().push(id);
        }
        let mut recorded = false;
        for (work, ids) in works {
            let ids: Vec<&str> = ids.iter().map(String::as_str).collect();
            let Ok(directory) = Directory::open(&work) else {
                continue;
            };
            let kept = keep_unconverted(space, &directory, &work, (&ids, &(self.now)()));
            recorded |= kept == Some(true);
        }
        if recorded {
            let _ = self.events.send(EngineEvent::VersionsChanged);
        }
        recorded
    }
}

/// A root about to be turned to the new format: whether what it was could be kept first.
fn note_conversion(kept: Option<bool>) {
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
fn conversion(space: &Path, path: &str, after: &[u8]) -> Option<(PathBuf, String)> {
    let (work, id) = path.split_once('/')?;
    if !roots::is_root_file(Path::new(id)) || !store::keeps(space) {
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
fn once_key(space: &Path, work: &Path) -> String {
    let scope = work.strip_prefix(space).unwrap_or(work);
    format!("converted:{}", scope.display())
}

fn converted_before(space: &Path, work: &Path) -> bool {
    store::holds_once(space, &once_key(space, work))
}

/// The first conversion of a work records one named version with every root as it is. A later one
/// only records, unnamed, what the roots it converts hold that no version does. `Some(true)` when
/// something was recorded, `None` when it had to be and could not.
pub(super) fn keep_unconverted(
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
    let subject = format!("{}{BEFORE}", store::NAMED_PREFIX);
    let key = once_key(space, work);
    store::record_files(space, directory, &files, (&subject, date), Some(&key)).map(|_| true)
}

/// Puts into an ordinary version what these roots hold that the history does not.
fn keep_as_saved(space: &Path, directory: &Directory, work: &Path, ids: &[&str]) -> Option<bool> {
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
