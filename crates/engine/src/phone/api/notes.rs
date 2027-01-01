//! Her notes and the review's cards, kept the same on the phone and its Mac as their texts are: each side keeps its own, they meet
//! at a sync, and when both changed the same note she sees both and chooses. The records live in each work's `.vivarium/leaves/`,
//! which never travels as files: once the sync has merged the texts, the phone sends each part's notes (with what it last agreed with
//! the Mac) and the Mac merges them note by note with the desktop's own records, through its store, and answers with what it holds.
//!
//! Note by note, by id: one added on either side is on both; one changed (resolved, rejected, accepted, answered) on one side only
//! takes that change; one deleted on one side and untouched on the other is deleted; one changed differently on both sides, or
//! deleted on one and changed on the other, is left as each side has it, and the phone holds the Mac's version for her to choose,
//! on the sync's own sheet. Where a note stands in the text is each side's own (`comments::take_notes`).
//!
//! What both halves ask is here; the Mac's is `host/notes.rs` and the phone's `outbox/notes.rs`.

use std::collections::BTreeSet;
use std::path::Path;

use crate::base::error::EngineError;
use crate::engine::Engine;
use crate::phone::notes::{
    Note, PartNotes, digest, hashes, listed, met, notes_from, part_of, parts_with_notes,
};
use crate::store::places::Agreed;
use crate::store::{Directory, Ledger, Planned};
use crate::writing::comments;
use crate::writing::comments::merge::merge;

impl Engine {
    /// The works of the open space by their folders.
    pub(super) fn work_ids(&self) -> Vec<String> {
        let state = self.state();
        let Ok(root) = state.root() else {
            return Vec::new();
        };
        let Ok(space) = Directory::open(root) else {
            return Vec::new();
        };
        space
            .entries(Path::new(""))
            .unwrap_or_default()
            .into_iter()
            .filter(|(_, is_dir)| *is_dir)
            .filter_map(|(name, _)| name.into_string().ok())
            .filter(|name| state.work(name).is_ok())
            .collect()
    }

    /// A part's notes as this side holds them, read under the work's review lock.
    pub(crate) fn part_notes(&self, path: &str) -> Result<Vec<Note>, EngineError> {
        let (work, branch) = part_of(path).ok_or_else(|| EngineError::Invalid(path.to_owned()))?;
        let mut hold = self.hold(work)?;
        let (_, directory) = hold.parts();
        Ok(notes_from(comments::notes_of(directory, &branch)?))
    }

    /// Puts `notes` in place of a part's through this side's store, when the part's notes are still `expected` (none to put them
    /// whatever they are); says whether they changed. A part whose notes changed meanwhile is left for the next sync.
    pub(super) fn put_notes(
        &self,
        path: &str,
        expected: Option<&[Note]>,
        notes: Vec<Note>,
    ) -> Result<bool, EngineError> {
        let (work, branch) = part_of(path).ok_or_else(|| EngineError::Invalid(path.to_owned()))?;
        let mut hold = self.hold(work)?;
        let (state, directory) = hold.parts();
        if directory.open_regular(&branch).is_err() {
            return Err(EngineError::NotFound(path.to_owned()));
        }
        if let Some(expected) = expected {
            let now = notes_from(comments::notes_of(directory, &branch)?);
            if hashes(&now) != hashes(expected) {
                return Err(EngineError::StaleComment);
            }
        }
        comments::take_notes(&mut state.store, directory, &branch, listed(notes))
    }

    /// Merges the phone's notes of a part into this side's under one hold of the work, so that nothing the author does meanwhile is
    /// written over: the ids both changed, and whether the notes changed here.
    pub(super) fn merge_part(
        &self,
        part: &PartNotes,
        noted: &mut Option<Ledger>,
    ) -> Result<(Vec<String>, bool), EngineError> {
        let (work, branch) =
            part_of(&part.path).ok_or_else(|| EngineError::Invalid(part.path.clone()))?;
        let mut hold = self.hold(work)?;
        let (state, directory) = hold.parts();
        if directory.open_regular(&branch).is_err() {
            return Err(EngineError::NotFound(part.path.clone()));
        }
        let mac = notes_from(comments::notes_of(directory, &branch)?);
        let (kept, conflicts) = merge(&part.base, &part.notes, &mac);
        let after = hashes(&kept);
        let planned = Planned {
            at: part.path.clone(),
            before: Some(digest(&hashes(&mac))),
            after: Some(digest(&after)),
            agreed: vec![Agreed::Notes {
                path: part.path.clone(),
                notes: met(part, &after),
            }],
        };
        let number = noted.as_mut().and_then(|note| note.plan([&planned]).ok());
        let wrote = comments::take_notes(&mut state.store, directory, &branch, listed(kept));
        if let (Some(note), Some(number)) = (noted, number) {
            drop(note.note(number, wrote.is_ok()));
        }
        Ok((conflicts, wrote?))
    }

    /// The parts of the open space whose leaves hold records.
    pub(super) fn noted_parts(&self) -> BTreeSet<String> {
        let works = self.work_ids();
        let Ok(root) = self.root() else {
            return BTreeSet::new();
        };
        Directory::open(&root).map_or_else(
            |_| BTreeSet::new(),
            |space| parts_with_notes(&space, &works),
        )
    }
}
