//! The phone's half of the notes of a sync (`api/notes.rs`).
//!
//! It keeps what it last agreed with the Mac (`.vivarium/phone/notes-base.json`: each part's note ids with the hash of each record)
//! and the notes that wait for her (`.vivarium/phone/note-conflicts.json`), neither of which travels.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use vivarium_core::composed;

use crate::base::error::EngineError;
use crate::base::trouble_log::Heeded;
use crate::engine::Engine;
use crate::phone::link::Session;
use crate::phone::notes::{
    DueNotes, Held, MergedNotes, Note, NoteConflict, PartNotes, agree_on, all_sound, bases,
    bases_to_write, digest, hashes, held, set_bases, set_held, settled, take_held_note,
};
use crate::phone::rounds::told::SyncChoice;
use crate::phone::rounds::{Call, Reply};
use crate::store;
use crate::store::places::Places;
use crate::writing::comments::Comment;

impl Engine {
    /// Sends every part whose notes may differ from the Mac's, takes the Mac's answer in and holds the notes both changed. Runs after
    /// the texts are merged, on the same connection; what fails waits for the next sync and never fails this one. Says how many
    /// parts were taken in, or nothing when the Mac could not be heard to the end.
    pub(crate) async fn exchange_notes(
        &self,
        root: &Path,
        session: &mut Session,
        sync: &str,
    ) -> Result<u32, u32> {
        let Ok(Reply::NoteDigests { parts }) = session.call(Call::NoteDigests).await else {
            return Err(0);
        };
        let (mut taken, mut heard) = (0, true);
        for due in self.notes_to_tell(root, &parts) {
            let part = PartNotes {
                path: due.on_the_mac.clone(),
                base: due.base.clone(),
                notes: due.mine.clone(),
                sync: sync.to_owned(),
            };
            match session.call(Call::Notes { part }).await {
                Ok(Reply::Notes { mut merged })
                    if merged.path == due.on_the_mac && all_sound(&merged.notes) =>
                {
                    merged.path = due.path;
                    taken +=
                        u32::from(self.take_merged(root, &due.mine, &due.base, merged).is_ok());
                }
                // The Mac did not take these.
                Ok(Reply::Refused { reason }) if ["tooBig", "path"].contains(&reason.as_str()) => {}
                // It may have: the next sync asks.
                Ok(_) => heard = false,
                Err(_) => return Err(taken),
            }
        }
        if heard { Ok(taken) } else { Err(taken) }
    }

    /// The parts whose notes are not on both sides as both last agreed.
    fn notes_to_tell(&self, root: &Path, theirs: &BTreeMap<String, String>) -> Vec<DueNotes> {
        // The exchange is going to write what both agree: a list that cannot be read is put aside here, and begins with nothing.
        let Some(agreed) = bases_to_write(root).noted("device", "note-bases-unreadable") else {
            return Vec::new();
        };
        let base = store::phone_base(root);
        let places = Places(&base.places);
        // Each side writes the accents of a part's name its own way.
        let theirs: BTreeMap<String, &String> = theirs
            .iter()
            .map(|(path, digest)| (composed(path), digest))
            .collect();
        let here = self.noted_parts();
        let here: BTreeSet<String> = here.iter().map(|path| composed(path)).collect();
        let none = digest(&BTreeMap::new());
        let due = |known: &String| {
            let (on_the_mac, path) = (places.on_mac(known), places.of_known(known));
            let there = theirs.get(&composed(&on_the_mac));
            let noted = agreed.contains_key(&path) || here.contains(&composed(&path));
            if there.is_none() && !noted {
                return None;
            }
            let mine = self.part_notes(&path).ok()?;
            let base = agreed.get(&path).cloned().unwrap_or_default();
            let was = digest(&base);
            let same = digest(&hashes(&mine)) == was && *there.map_or(&none, |there| *there) == was;
            (!same).then_some(DueNotes {
                path,
                on_the_mac,
                base,
                mine,
            })
        };
        base.files.keys().filter_map(due).collect()
    }

    /// The parts whose notes are not what the phone last agreed with the Mac, or wait for her choice, each with what its notes are here.
    pub(crate) fn notes_only_here(&self, root: &Path) -> Vec<(String, String)> {
        // What cannot be read counts as nothing agreed: every noted part is then only here.
        let read = bases(root).noted("device", "note-bases-unreadable");
        let agreed = read.unwrap_or_default();
        let read = held(root).noted("device", "held-notes-unreadable");
        let waiting = read.unwrap_or_default().into_iter().map(|item| item.path);
        let waiting: BTreeSet<String> = waiting.collect();
        let parts = self.noted_parts().into_iter().chain(agreed.keys().cloned());
        parts
            .chain(waiting.iter().cloned())
            .collect::<BTreeSet<String>>()
            .into_iter()
            .filter_map(|path| {
                let mine = digest(&hashes(&self.part_notes(&path).unwrap_or_default()));
                let was = digest(&agreed.get(&path).cloned().unwrap_or_default());
                (mine != was || waiting.contains(&path)).then_some((path, mine))
            })
            .collect()
    }

    /// Writes what the Mac holds of a part's notes, keeps her own of the ones both changed, and remembers what both now agree.
    fn take_merged(
        &self,
        root: &Path,
        mine: &[Note],
        base: &BTreeMap<String, String>,
        merged: MergedNotes,
    ) -> Result<(), EngineError> {
        let path = merged.path.clone();
        let (kept, agreed, waiting) = settled(mine, base, merged);
        // Both lists are read before her notes are written: what cannot be kept is not merged.
        let held = held(root)?;
        let mut all = bases_to_write(root)?;
        self.put_notes(&path, Some(mine), kept)?;
        if agreed.is_empty() {
            all.remove(&path);
        } else {
            all.insert(path.clone(), agreed);
        }
        set_bases(root, &all)?;
        let mut left: Vec<Held> = held.into_iter().filter(|item| item.path != path).collect();
        left.extend(waiting);
        set_held(root, &left)
    }

    /// The notes that wait for her choice, as the sheet shows them: her version beside the Mac's.
    pub(crate) fn note_conflicts(&self, root: &Path) -> Vec<(String, NoteConflict)> {
        let held = held(root).noted("device", "held-notes-unreadable");
        held.unwrap_or_default()
            .into_iter()
            .map(|item| {
                let mine = self
                    .part_notes(&item.path)
                    .unwrap_or_default()
                    .into_iter()
                    .find(|note| note.comment.id == item.id)
                    .map(|note| note.comment);
                (
                    item.path,
                    NoteConflict {
                        id: item.id,
                        mine,
                        mac: item.mac,
                    },
                )
            })
            .collect()
    }

    /// Settles a note both sides changed: hers stays, or the Mac's takes its place by a write like any other. Either way the phone now
    /// counts the Mac's version as the one both agree on, so that her choice travels at the next sync. `stamp` is the one of what she
    /// was shown (`ConflictView`): when either version changed since, nothing is settled and she is shown what there is now.
    ///
    /// # Errors
    /// When the app was not launched on a space, the note does not wait for her or is not what she was shown, or it cannot be written;
    /// `Busy` while a sync runs, and then it is asked again when it ends.
    pub fn resolve_note_conflict(
        &self,
        path: &str,
        id: &str,
        choice: SyncChoice,
        stamp: &str,
    ) -> Result<(), EngineError> {
        let _no_sync = self.between_syncs()?;
        let root = self.phone_root()?;
        self.still_as_shown(&root, (path, id), stamp)?;
        let (item, waiting) = take_held_note(&root, path, id)?;
        if choice == SyncChoice::Mac {
            self.put_mac_note(path, id, item.mac.clone())?;
        }
        agree_on(&root, path, id, item.mac.as_ref())?;
        set_held(&root, &waiting)
    }

    /// Refuses when the note that waits is no longer what she was shown.
    fn still_as_shown(
        &self,
        root: &Path,
        (path, id): (&str, &str),
        stamp: &str,
    ) -> Result<(), EngineError> {
        let mut shown = self.note_conflicts(root).into_iter();
        let moved = shown.any(|(at, note)| at == path && note.id == id && note.stamp() != stamp);
        if moved {
            return Err(EngineError::ExternalEditConflict);
        }
        Ok(())
    }

    /// Puts the Mac's version of a note in place of hers, or takes hers out when the Mac deleted it.
    fn put_mac_note(&self, path: &str, id: &str, mac: Option<Comment>) -> Result<(), EngineError> {
        let mut notes = self.part_notes(path)?;
        let at = notes.iter().position(|note| note.comment.id == id);
        match (at, mac) {
            (Some(at), Some(comment)) => notes[at].comment = comment,
            (Some(at), None) => {
                notes.remove(at);
            }
            (None, Some(comment)) => notes.push(Note {
                comment,
                anchor: None,
            }),
            (None, None) => {}
        }
        self.put_notes(path, None, notes).map(|_| ())
    }
}
