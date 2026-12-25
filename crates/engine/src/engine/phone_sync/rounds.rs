//! A sync in as many rounds as what the phone holds needs. One round carries what the Mac takes in at once, and each is a sync of
//! its own: the Mac merges it and the phone keeps its base before the next begins, so a sync that is cut goes on from there. Her
//! text goes first, then the versions of it, and the big files (recordings, pictures) last: they never keep her words waiting.

use std::collections::BTreeSet;
use std::path::Path;

use super::{Outgoing, SyncError, SyncProgress, SyncReport, failed};
use crate::engine::Engine;
use crate::hub::{Identity, MacTarget};
use crate::store;
use crate::sync::{
    Begin, FileState, MAX_FILE, MAX_FILES, MAX_MATERIALIZED, MAX_REFERENCED, MAX_SNAPSHOT_FILES,
    MAX_SNAPSHOTS, Snapshot,
};

/// The largest file that goes with her text, before the versions; all her prose is far below it.
const SMALL: u64 = 1024 * 1024;
/// How many bytes a file takes in the list a round begins with, besides its path: its hash, its size and their names.
const LISTED: usize = 160;
/// The most bytes that list takes, so that it goes in one frame with the phone's base.
const MAX_LISTED: usize = 4 * 1024 * 1024;

/// What still fits in a round.
#[derive(Default)]
struct Room {
    hashes: BTreeSet<String>,
    bytes: u64,
    named: u64,
    listed: usize,
}

impl Room {
    /// Makes room for all of `files` or for none. A content named twice travels once and is counted each time it is named.
    fn take(&mut self, files: &[FileState]) -> bool {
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

/// The rounds of one sync.
#[derive(Default)]
pub(super) struct Rounds {
    /// The files that went in a round of this sync, whatever became of them: none goes twice. A removal is not among them: it is said
    /// again until it is settled, for the file it may be by now comes in another round.
    went: BTreeSet<String>,
    /// Whether another round is needed.
    more: bool,
}

impl Rounds {
    /// Leaves in `all` what goes in the next round.
    pub(super) fn next(&mut self, root: &Path, all: Outgoing) -> Outgoing {
        self.more = false;
        let Outgoing {
            mut begin,
            listing,
            unsent,
            first_copy,
            ..
        } = all;
        let had = self.went.len();
        let (removed, mut changed): (Vec<_>, Vec<_>) = std::mem::take(&mut begin.changed)
            .into_iter()
            .partition(|state| state.hash.is_none());
        let mut room = Room::default();
        let mut apart = Vec::new();
        for state in removed {
            if room.take(std::slice::from_ref(&state)) {
                begin.changed.push(state);
            } else {
                apart.push(state);
            }
        }
        let new_text = |state: &FileState| {
            state.path.ends_with(".md") && !begin.base.contains_key(&state.path)
        };
        // With the removals go the new texts: one of them may be the text that is not at its place any more.
        changed.sort_by_key(|state| (state.size > SMALL, !new_text(state), state.size));
        let big = changed.split_off(changed.partition_point(|state| state.size <= SMALL));
        self.take_files(&mut room, &mut begin, changed, &mut apart);
        let unsent = self.take_versions(root, &mut room, &mut begin, unsent);
        self.take_files(&mut room, &mut begin, big, &mut apart);
        self.more &= self.went.len() > had || !begin.snapshots.is_empty();
        begin.later = told_later(&begin, &apart, room.listed);
        Outgoing {
            begin,
            listing,
            apart: apart.into_iter().map(|state| state.path).collect(),
            unsent,
            first_copy,
        }
    }

    fn take_files(
        &mut self,
        room: &mut Room,
        begin: &mut Begin,
        files: Vec<FileState>,
        apart: &mut Vec<FileState>,
    ) {
        for state in files {
            if self.went.contains(&state.path) {
                apart.push(state);
            } else if begin.changed.len() < MAX_FILES && room.take(std::slice::from_ref(&state)) {
                self.went.insert(state.path.clone());
                begin.changed.push(state);
            } else {
                self.more = true;
                apart.push(state);
            }
        }
    }

    /// The versions that fit, oldest first and none passed over, so that the Mac records them in their order.
    fn take_versions(
        &mut self,
        root: &Path,
        room: &mut Room,
        begin: &mut Begin,
        mut unsent: Vec<store::Unsent>,
    ) -> Vec<store::Unsent> {
        let waiting = std::mem::take(&mut begin.snapshots);
        for snapshot in waiting {
            let snapshot = trimmed(root, snapshot);
            if begin.snapshots.len() >= MAX_SNAPSHOTS || !room.take(&snapshot.files) {
                self.more = true;
                break;
            }
            begin.snapshots.push(snapshot);
        }
        unsent.truncate(begin.snapshots.len());
        unsent
    }
}

/// The new files that come in another round, as far as the list has room for them, when this one carries removals.
fn told_later(begin: &Begin, apart: &[FileState], mut listed: usize) -> Vec<FileState> {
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
fn trimmed(root: &Path, mut snapshot: Snapshot) -> Snapshot {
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

impl SyncReport {
    /// What this round and the next one did, together.
    fn and(self, next: Self) -> Self {
        Self {
            taken: self.taken + next.taken,
            received: self.received + next.received,
            removed: self.removed + next.removed,
            first_copy: self.first_copy,
            recorded: self.recorded + next.recorded,
            notes: self.notes + next.notes,
            ..next
        }
    }
}

impl Engine {
    /// Keeps the phone and its Mac the same: sends what the phone has that the Mac does not, and writes what the Mac sends back.
    ///
    /// A text both changed in the same place is left as it is on both sides and waits for the author (`sync_state`). Asking again
    /// after a failure is safe: the Mac knows by hash what it already holds.
    ///
    /// # Errors
    /// When the Mac cannot be reached, refuses, or a file cannot be read or written on the phone.
    pub async fn sync_with_mac(
        &self,
        identity: &Identity,
        target: &MacTarget,
        device: &str,
        progress: &(dyn Fn(SyncProgress) + Sync),
    ) -> Result<SyncReport, SyncError> {
        // One sync at a time: the ones the app starts and the ones a request for the Mac's team starts wait for each other.
        let _one_at_a_time = self.phone_ai.syncing.lock().await;
        let root = self.phone_root().map_err(failed)?;
        let mut rounds = Rounds::default();
        let mut report = self
            .sync_round(identity, target, device, progress, &mut rounds)
            .await?;
        while rounds.more {
            let next = self
                .sync_round(identity, target, device, progress, &mut rounds)
                .await?;
            report = report.and(next);
        }
        report.conflicts = u32::try_from(store::held(&root).len()).unwrap_or(u32::MAX);
        if report.first_copy {
            // The first copy of the space is not something that changed outside.
            self.forget_arrivals();
        }
        Ok(report)
    }
}
