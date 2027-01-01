//! A sync in as many rounds as what the phone holds needs. One round carries what the Mac takes in at once, and each is a sync of
//! its own: the Mac merges it and the phone keeps its base before the next begins, so a sync that is cut goes on from there. Her
//! text goes first, then the versions of it, and the big files (recordings, pictures) last: they never keep her words waiting.

use std::collections::BTreeSet;
use std::path::Path;

use crate::phone::rounds::{
    Begin, FileState, MAX_MATERIALIZED, MAX_REFERENCED, MAX_SNAPSHOT_FILES, Snapshot,
};
use crate::store;
use crate::store::layout::MAX_FILE;

/// The largest file that goes with her text, before the versions; all her prose is far below it.
pub(crate) const SMALL: u64 = 1024 * 1024;

/// How many bytes a file takes in the list a round begins with, besides its path: its hash, its size and their names.
pub(crate) const LISTED: usize = 160;

/// The most bytes that list takes, so that it goes in one frame with the phone's base.
pub(crate) const MAX_LISTED: usize = 4 * 1024 * 1024;

/// What still fits in a round.
#[derive(Default)]
pub(crate) struct Room {
    hashes: BTreeSet<String>,
    bytes: u64,
    named: u64,
    pub(crate) listed: usize,
}

impl Room {
    /// Makes room for all of `files` or for none. A content named twice travels once and is counted each time it is named.
    pub(crate) fn take(&mut self, files: &[FileState]) -> bool {
        let mut new = BTreeSet::new();
        let (mut bytes, mut named, mut listed) = (self.bytes, self.named, self.listed);
        for state in files {
            listed += state.path.len() + LISTED;
            let Some(hash) = state.hash.as_deref() else {
                continue;
            };
            named += state.size;
            if !self.hashes.contains(hash) && new.insert(hash) {
                bytes += state.size;
            }
        }
        if bytes > MAX_MATERIALIZED || named > MAX_REFERENCED || listed > MAX_LISTED {
            return false;
        }
        self.hashes.extend(new.into_iter().map(str::to_owned));
        (self.bytes, self.named, self.listed) = (bytes, named, listed);
        true
    }
}

/// The new files that come in another round, as far as the list has room for them, when this one carries removals.
pub(crate) fn told_later(begin: &Begin, apart: &[FileState], mut listed: usize) -> Vec<FileState> {
    if begin.changed.iter().all(|state| state.hash.is_some()) {
        return Vec::new();
    }
    let new = |state: &&FileState| state.hash.is_some() && !begin.base.contains_key(&state.path);
    let fits = |state: &&FileState| {
        listed += state.path.len() + LISTED;
        listed <= MAX_LISTED
    };
    apart.iter().filter(new).take_while(fits).cloned().collect()
}

/// A version with the files of it that one round can carry, the smallest first: one that held more would never reach the Mac. A big
/// file it does without still travels as it is now.
pub(crate) fn trimmed(root: &Path, mut snapshot: Snapshot) -> Snapshot {
    for state in &mut snapshot.files {
        if state.hash.is_some() {
            state.size =
                store::size_of(root, &snapshot.id, &root.join(&state.path)).unwrap_or(u64::MAX);
        }
    }
    snapshot.files.sort_by_key(|state| state.size);
    let mut room = Room::default();
    let mut kept = 0;
    snapshot.files.retain(|state| {
        let fits = kept < MAX_SNAPSHOT_FILES
            && state.size <= MAX_FILE
            && room.take(std::slice::from_ref(state));
        kept += usize::from(fits);
        fits
    });
    snapshot
}
