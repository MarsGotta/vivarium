//! The notes of a part, as the phone and the Mac tell them to each other.

use std::collections::{BTreeMap, BTreeSet};
use std::io;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use crate::base::error::EngineError;
use crate::base::trouble_log::Heeded;
use crate::phone::rounds::{MAX_FILES, relative};
use crate::store::places::{moved_path, rekey};
use crate::store::{self, Directory, hash};
use crate::writing::comments::Comment;
use crate::writing::comments::merge::note_hash;

/// One part's notes as the phone holds them, with what it last agreed with the Mac.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PartNotes {
    /// The part's file in the space.
    pub path: String,
    /// Each note's id with the hash of its record, as both sides last held it.
    pub base: BTreeMap<String, String>,
    /// The notes now.
    pub notes: Vec<Note>,
    /// The id of the sync they go with, which the Mac notes what it takes under.
    #[serde(default)]
    pub sync: String,
}

/// One part's notes as the Mac holds them once it took the phone's in, and the notes both changed, which it left as it had them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MergedNotes {
    /// The part's file in the space.
    pub path: String,
    /// The notes the Mac holds now.
    pub notes: Vec<Note>,
    /// The notes both sides changed: the Mac kept its own, and the author chooses on the phone.
    pub conflicts: Vec<String>,
}

pub use crate::writing::comments::merge::Note;

/// The most notes one part may carry.
pub(crate) const MAX_NOTES: usize = 2_000;

/// The longest text of one field of a note.
pub(crate) const MAX_FIELD: usize = 64 * 1024;

/// The most messages of a note's thread.
pub(crate) const MAX_THREAD: usize = 500;

/// The longest placement a note may carry, as JSON.
pub(crate) const MAX_ANCHOR: usize = 16 * 1024;

/// A note both sides changed, as the sheet shows it: her version and the Mac's, none for the side that deleted it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct NoteConflict {
    /// The note's id.
    pub id: String,
    /// Her version on the phone.
    pub mine: Option<Comment>,
    /// The Mac's version.
    pub mac: Option<Comment>,
}

impl NoteConflict {
    /// What tells these two versions from any others: her choice carries it, and settles nothing else.
    pub(crate) fn stamp(&self) -> String {
        let versions = (&self.mine, &self.mac);
        hash(&serde_json::to_vec(&versions).unwrap_or_default())
    }
}

/// A note that waits for her choice on the phone, with the Mac's version of it.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct Held {
    pub(crate) path: String,
    pub(crate) id: String,
    pub(crate) mac: Option<Comment>,
}

/// The hashes of a part's notes by id.
pub(crate) fn hashes(notes: &[Note]) -> BTreeMap<String, String> {
    notes
        .iter()
        .map(|note| (note.comment.id.clone(), note_hash(&note.comment)))
        .collect()
}

/// What a part's notes come to in one hash, from their ids and hashes.
pub(crate) fn digest(hashes: &BTreeMap<String, String>) -> String {
    hash(&serde_json::to_vec(hashes).unwrap_or_default())
}

/// What both sides hold of a part's notes once the Mac took the phone's in and before the phone heard: the ones the phone said and the
/// Mac has, and what both held before of the others.
pub(crate) fn met(part: &PartNotes, mac: &BTreeMap<String, String>) -> BTreeMap<String, String> {
    let phone = hashes(&part.notes);
    let ids: BTreeSet<&String> = phone.keys().chain(mac.keys()).collect();
    ids.into_iter()
        .filter_map(|id| {
            let said = phone.get(id).filter(|said| mac.get(id) == Some(*said));
            Some((id.clone(), said.or_else(|| part.base.get(id))?.clone()))
        })
        .collect()
}

pub(crate) fn bounded(text: &str) -> bool {
    text.len() <= MAX_FIELD
}

/// Whether an id is a plain one.
pub(crate) fn plain_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 64
        && id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | ':' | '.'))
}

/// Whether the texts of a note's record are within bounds.
pub(crate) fn texts_bounded(comment: &Comment) -> bool {
    [
        &comment.quote,
        &comment.prefix,
        &comment.suffix,
        &comment.rationale,
    ]
    .into_iter()
    .all(|text| bounded(text))
        && comment.proposal.as_deref().is_none_or(bounded)
        && comment
            .root
            .as_deref()
            .is_none_or(|root| root.len() <= 1024)
        && comment.created_at.len() <= 64
}

/// Whether a note's thread is within bounds.
pub(crate) fn thread_bounded(comment: &Comment) -> bool {
    comment.thread.len() <= MAX_THREAD
        && comment
            .thread
            .iter()
            .all(|message| bounded(&message.text) && message.at.len() <= 64)
}

/// Whether a note that came from the other side is one the engine keeps: a plain id, and every text and list within bounds.
pub(crate) fn sound(note: &Note) -> bool {
    plain_id(&note.comment.id)
        && texts_bounded(&note.comment)
        && thread_bounded(&note.comment)
        && note
            .anchor
            .as_ref()
            .is_none_or(|anchor| anchor.to_string().len() <= MAX_ANCHOR)
}

pub(crate) fn all_sound(notes: &[Note]) -> bool {
    notes.len() <= MAX_NOTES
        && notes.iter().all(sound)
        && notes
            .iter()
            .map(|note| &note.comment.id)
            .collect::<BTreeSet<_>>()
            .len()
            == notes.len()
}

/// The work and the part of a path in the space, when it is one that travels and names a part's file.
pub(crate) fn part_of(path: &str) -> Option<(&str, PathBuf)> {
    let (work, branch) = path.split_once('/')?;
    let branch = relative(branch).filter(|_| path.ends_with(".md") && relative(path).is_some())?;
    Some((work, branch))
}

pub(crate) fn notes_from(listed: Vec<(Comment, Option<Value>)>) -> Vec<Note> {
    listed
        .into_iter()
        .map(|(comment, anchor)| Note { comment, anchor })
        .collect()
}

pub(crate) fn listed(notes: Vec<Note>) -> Vec<(Comment, Option<Value>)> {
    notes
        .into_iter()
        .map(|note| (note.comment, note.anchor))
        .collect()
}

/// Every part of the space whose leaves hold records, by its path in the space.
pub(crate) fn parts_with_notes(space: &Directory, works: &[String]) -> BTreeSet<String> {
    let mut found = BTreeSet::new();
    for work in works {
        let folder = Path::new(work).join(".vivarium/leaves");
        walk(space, &folder, &folder, work, &mut found);
    }
    found
}

pub(crate) fn walk(
    space: &Directory,
    top: &Path,
    folder: &Path,
    work: &str,
    found: &mut BTreeSet<String>,
) {
    let Ok(entries) = space.entries(folder) else {
        return;
    };
    for (name, is_dir) in entries {
        let at = folder.join(&name);
        if is_dir {
            walk(space, top, &at, work, found);
            continue;
        }
        let branch = at
            .strip_prefix(top)
            .ok()
            .and_then(Path::to_str)
            .and_then(|leaf| leaf.strip_suffix(".json"));
        if let Some(path) = branch.map(|branch| format!("{work}/{branch}"))
            && part_of(&path).is_some()
            && found.len() < MAX_FILES
        {
            found.insert(path);
        }
    }
}

/// The notes of a part the phone tells the Mac: its place on each side, what both agreed, and what the phone holds.
pub(crate) struct DueNotes {
    pub(crate) path: String,
    pub(crate) on_the_mac: String,
    pub(crate) base: BTreeMap<String, String>,
    pub(crate) mine: Vec<Note>,
}

pub(crate) type Bases = BTreeMap<String, BTreeMap<String, String>>;

pub(crate) fn bases(root: &Path) -> io::Result<Bases> {
    store::phone_record(root, store::NOTES_BASE)
}

/// What both agreed, about to be written over: a list that cannot be read is put aside first.
pub(crate) fn bases_to_write(root: &Path) -> io::Result<Bases> {
    store::phone_record_anew(root, store::NOTES_BASE)
}

pub(crate) fn set_bases(root: &Path, bases: &Bases) -> Result<(), EngineError> {
    let bytes = serde_json::to_vec_pretty(bases).map_err(|e| EngineError::Io(e.to_string()))?;
    store::set_phone_file(root, store::NOTES_BASE, &bytes)
        .map_err(|e| EngineError::SaveFailed(e.to_string()))
}

/// From now on the phone and the Mac agree on what the Mac says of a note: none when it deleted it.
pub(crate) fn agree_on(
    root: &Path,
    path: &str,
    id: &str,
    mac: Option<&Comment>,
) -> Result<(), EngineError> {
    let mut all = bases_to_write(root)?;
    let part = all.entry(path.to_owned()).or_default();
    match mac.map(note_hash) {
        Some(mac) => part.insert(id.to_owned(), mac),
        None => part.remove(id),
    };
    set_bases(root, &all)
}

pub(crate) fn held(root: &Path) -> io::Result<Vec<Held>> {
    store::phone_record(root, store::NOTE_CONFLICTS)
}

pub(crate) fn set_held(root: &Path, held: &[Held]) -> Result<(), EngineError> {
    let bytes = serde_json::to_vec_pretty(held).map_err(|e| EngineError::Io(e.to_string()))?;
    store::set_phone_file(root, store::NOTE_CONFLICTS, &bytes)
        .map_err(|e| EngineError::SaveFailed(e.to_string()))
}

/// The note `id` of `path` that waits for a choice, and the others that wait.
pub(crate) fn take_held_note(
    root: &Path,
    path: &str,
    id: &str,
) -> Result<(Held, Vec<Held>), EngineError> {
    let mut waiting = held(root)?;
    let at = waiting
        .iter()
        .position(|item| item.path == path && item.id == id)
        .ok_or_else(|| EngineError::Invalid(format!("no note waits: {id}")))?;
    let item = waiting.remove(at);
    Ok((item, waiting))
}

/// What the phone keeps of one part once the Mac answered: the Mac's notes, her own for the ones both changed; the base it now agrees
/// with the Mac; and the notes that wait for her.
pub(crate) fn settled(
    mine: &[Note],
    base: &BTreeMap<String, String>,
    merged: MergedNotes,
) -> (Vec<Note>, BTreeMap<String, String>, Vec<Held>) {
    let both: BTreeSet<String> = merged.conflicts.iter().cloned().collect();
    let own = |id: &str| mine.iter().find(|note| note.comment.id == id).cloned();
    let (mut kept, mut agreed, mut waiting) = (Vec::new(), BTreeMap::new(), Vec::new());
    for note in merged.notes {
        let id = note.comment.id.clone();
        if both.contains(&id) {
            kept.extend(own(&id));
            waiting.push(Held {
                path: merged.path.clone(),
                id: id.clone(),
                mac: Some(note.comment),
            });
            agreed.extend(base.get(&id).map(|was| (id, was.clone())));
        } else {
            agreed.insert(id, note_hash(&note.comment));
            kept.push(note);
        }
    }
    let answered: BTreeSet<String> = waiting.iter().map(|held| held.id.clone()).collect();
    for id in both.difference(&answered) {
        kept.extend(own(id));
        waiting.push(Held {
            path: merged.path.clone(),
            id: id.clone(),
            mac: None,
        });
        agreed.extend(base.get(id).map(|was| (id.clone(), was.clone())));
    }
    (kept, agreed, waiting)
}

/// What the phone keeps of a part's notes goes by the place the part has now.
pub(crate) fn notes_go_by(root: &Path, from: &str, to: &str) {
    // A list that cannot be read reads as empty here: nothing of it moves, so nothing is written over it.
    let read = bases(root).noted("device", "note-bases-unreadable");
    let mut all = read.unwrap_or_default();
    if all.keys().any(|path| moved_path(path, from, to).is_some()) {
        rekey(&mut all, from, to);
        set_bases(root, &all).noted("device", "note-bases-not-saved");
    }
    let read = held(root).noted("device", "held-notes-unreadable");
    let (mut waiting, mut touched) = (read.unwrap_or_default(), false);
    for item in &mut waiting {
        if let Some(path) = moved_path(&item.path, from, to) {
            (item.path, touched) = (path, true);
        }
    }
    if touched {
        set_held(root, &waiting).noted("device", "held-notes-not-saved");
    }
}

/// Remembers what both hold of a part's notes.
pub(crate) fn agree_on_part(root: &Path, path: &str, notes: &BTreeMap<String, String>) {
    let Some(mut all) = bases_to_write(root).noted("device", "note-bases-unreadable") else {
        return;
    };
    all.insert(path.to_owned(), notes.clone());
    set_bases(root, &all).noted("device", "note-bases-not-saved");
}
