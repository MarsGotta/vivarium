//! Which author space a phone and its Mac are talking about. The Mac gives the space it has open an id the first time a phone needs
//! one, and the phone keeps it with what it remembers of the Mac and says it with every request. A Mac that has another space open
//! refuses (`otherSpace`) before it reads or writes anything, and the phone keeps what waits.
//!
//! A phone that holds something and knows no id (it paired before there was one), or meets a Mac whose space lost it, has to be shown to
//! hold this very space: the Mac's history has the commit the phone is based on, or most of what the phone knows of it is here as it is.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::{PoisonError, RwLock, RwLockReadGuard};

use crate::phone::rounds::{Begin, Found, list};
use crate::store::{self, Directory};

/// What a phone is told when the Mac has another space open.
pub(crate) const OTHER_SPACE: &str = "otherSpace";

/// What it is told when the Mac has a copy of the space that never had what the phone was last sent.
pub(crate) const OTHER_COPY: &str = "otherCopy";

/// Held to answer a phone, and taken whole to open another space: a request is about one space from its start to its end.
#[derive(Default)]
pub(crate) struct SpaceGate(RwLock<()>);

impl SpaceGate {
    pub(crate) fn hold(&self) -> RwLockReadGuard<'_, ()> {
        self.0.read().unwrap_or_else(PoisonError::into_inner)
    }

    /// Waits for the requests that are being answered, and keeps the next ones out.
    pub(crate) fn close(&self) -> std::sync::RwLockWriteGuard<'_, ()> {
        self.0.write().unwrap_or_else(PoisonError::into_inner)
    }
}

/// The work a file is in; none for a file of the space itself, which says nothing of which space it is.
pub(crate) fn work_of(path: &str) -> Option<&str> {
    path.split_once('/').map(|(work, _)| work)
}

/// What the phone knows of the space's works, by path: what the Mac last sent it, or, when it holds none of a Mac's, its own files in
/// the works the Mac has too.
pub(crate) fn known_of<'a>(
    begin: &'a Begin,
    mac: &BTreeMap<String, Found>,
) -> Vec<(&'a str, &'a str)> {
    let based: Vec<(&str, &str)> = begin
        .base
        .iter()
        .filter(|(path, _)| work_of(path).is_some())
        .map(|(path, hash)| (path.as_str(), hash.as_str()))
        .collect();
    if !based.is_empty() {
        return based;
    }
    let works: BTreeSet<&str> = mac.keys().filter_map(|path| work_of(path)).collect();
    begin
        .changed
        .iter()
        .filter(|state| work_of(&state.path).is_some_and(|work| works.contains(work)))
        .filter_map(|state| Some((state.path.as_str(), state.hash.as_deref()?)))
        .collect()
}

/// Whether what the phone says it holds is this space. One that has met no Mac and shares no work with this one passes: what it has is
/// new here, and nothing it holds can be taken for a work of the Mac's.
pub(crate) fn holds_this(root: &Path, begin: &Begin, met_one: bool) -> Result<bool, &'static str> {
    if store::knows_commit(root, &begin.base_commit) {
        return Ok(true);
    }
    let space = Directory::open(root).map_err(|_| "noSpace")?;
    let mac = list(&space, begin.base.keys())
        .map_err(|_| "noSpace")?
        .files;
    let known = known_of(begin, &mac);
    if known.is_empty() {
        return Ok(!met_one);
    }
    let same = known
        .iter()
        .filter(|(path, hash)| mac.get(*path).is_some_and(|found| found.hash == *hash))
        .count();
    Ok(same * 2 > known.len())
}

/// Whether this copy of the space had what the phone was last sent. A copy of the folder, or an older one brought back from a backup,
/// keeps the id: taking its files for the Mac's latest would put them over what she wrote since. One that keeps no versions, or whose
/// files are all as the phone was sent them, has nothing to go back to.
pub(crate) fn had_what_it_sent(root: &Path, begin: &Begin) -> Result<bool, &'static str> {
    if begin.base_commit.is_empty()
        || !store::keeps(root)
        || store::knows_commit(root, &begin.base_commit)
    {
        return Ok(true);
    }
    let space = Directory::open(root).map_err(|_| "noSpace")?;
    let mac = list(&space, begin.base.keys())
        .map_err(|_| "noSpace")?
        .files;
    Ok(begin
        .base
        .iter()
        .all(|(path, hash)| mac.get(path).is_some_and(|found| found.hash == *hash)))
}
