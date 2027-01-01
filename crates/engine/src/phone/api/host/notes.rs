//! The Mac's half of the notes of a sync (`api/notes.rs`): it says what each part's notes are and merges what the phone
//! sends.

use crate::base::error::EngineError;
use crate::engine::Engine;
use crate::phone::notes::{MAX_NOTES, MergedNotes, PartNotes, all_sound, digest, hashes};
use crate::phone::rounds::{Reply, SyncContext, mac};
use crate::store::places::Agreed;
use crate::store::{Moment, Planned};

impl Engine {
    /// What each of the Mac's parts with notes comes to, in one hash per part.
    pub(crate) fn serve_note_digests(&self) -> Reply {
        let parts = self
            .noted_parts()
            .into_iter()
            .filter_map(|path| {
                let notes = self.part_notes(&path).ok()?;
                Some((path, digest(&hashes(&notes))))
            })
            .collect();
        Reply::NoteDigests { parts }
    }

    /// Whether the notes of a part are the ones that were going to be put, when that is what was planned.
    pub(crate) fn notes_landed(&self, planned: &Planned) -> Option<bool> {
        let of_notes = |one: &Agreed| matches!(one, Agreed::Notes { .. });
        planned.agreed.iter().any(of_notes).then(|| {
            self.part_notes(&planned.at)
                .is_ok_and(|notes| Some(digest(&hashes(&notes))) == planned.after)
        })
    }

    /// Takes one part's notes from the phone in, note by note, and answers with what the Mac holds now.
    pub(crate) fn serve_notes(&self, context: &SyncContext<'_>, part: PartNotes) -> Reply {
        if !all_sound(&part.notes) || part.base.len() > MAX_NOTES * 2 {
            return Reply::refused("tooBig");
        }
        let mut noted = mac::go_on(context, &part.sync);
        let conflicts = match self.merge_part(&part, &mut noted) {
            Ok((conflicts, wrote)) => {
                if wrote {
                    self.version(Moment::Now);
                }
                conflicts
            }
            Err(EngineError::Invalid(_) | EngineError::NotFound(_)) => {
                return Reply::refused("path");
            }
            Err(_) => return Reply::refused("bad"),
        };
        match self.part_notes(&part.path) {
            Ok(notes) => Reply::Notes {
                merged: MergedNotes {
                    path: part.path,
                    notes,
                    conflicts,
                },
            },
            Err(_) => Reply::refused("bad"),
        }
    }
}
