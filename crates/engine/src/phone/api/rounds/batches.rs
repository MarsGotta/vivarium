//! A sync in as many rounds as what the phone holds needs. One round carries what the Mac takes in at once, and each is a sync of
//! its own: the Mac merges it and the phone keeps its base before the next begins, so a sync that is cut goes on from there. Her
//! text goes first, then the versions of it, and the big files (recordings, pictures) last: they never keep her words waiting.

use std::collections::BTreeSet;
use std::path::Path;

use crate::base::trouble_log::Heeded;
use crate::engine::Engine;
use crate::phone::link::{Identity, MacTarget};
use crate::phone::rounds::batches::{Room, SMALL, told_later, trimmed};
use crate::phone::rounds::told::{SyncError, SyncProgress, SyncReport, failed};
use crate::phone::rounds::transfer::Outgoing;
use crate::phone::rounds::{Begin, FileState, MAX_FILES, MAX_SNAPSHOTS};
use crate::store;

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
        let _one_at_a_time = self.outbox.syncing.lock().await;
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
        let held = store::held(&root).noted("sync", "held-unreadable");
        report.conflicts = u32::try_from(held.map_or(0, |held| held.len())).unwrap_or(u32::MAX);
        if report.first_copy {
            // The first copy of the space is not something that changed outside.
            self.forget_arrivals();
        }
        Ok(report)
    }
}
