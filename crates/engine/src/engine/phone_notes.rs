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
//! The phone's half keeps what it last agreed (`.vivarium/phone/notes-base.json`: each part's note ids with the hash of each record)
//! and the notes that wait for her (`.vivarium/phone/note-conflicts.json`), neither of which travels.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::{Engine, Moment, SyncChoice, lock};
use crate::comments::{self, Comment};
use crate::error::EngineError;
use crate::hub::Session;
use crate::store::{self, Directory, hash, review};
use crate::sync::{Call, MAX_FILES, Reply, relative};

/// The most notes one part may carry.
const MAX_NOTES: usize = 2_000;
/// The longest text of one field of a note.
const MAX_FIELD: usize = 64 * 1024;
/// The most messages of a note's thread.
const MAX_THREAD: usize = 500;
/// The longest placement a note may carry, as JSON.
const MAX_ANCHOR: usize = 16 * 1024;

/// One note as it travels: the record, and where its side last placed it in the text.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Note {
    /// The record, as the leaves keep it.
    pub comment: Comment,
    /// Where the side that sends it places it, when it does.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub anchor: Option<Value>,
}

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

/// A note both sides changed, as the sheet shows it: her version and the Mac's, none for the side that deleted it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NoteConflict {
    /// The note's id.
    pub id: String,
    /// Her version on the phone.
    pub mine: Option<Comment>,
    /// The Mac's version.
    pub mac: Option<Comment>,
}

/// A note that waits for her choice on the phone, with the Mac's version of it.
#[derive(Debug, Clone, Serialize, Deserialize)]
struct Held {
    path: String,
    id: String,
    mac: Option<Comment>,
}

/// The hash of a note's record: what tells whether it changed.
fn note_hash(comment: &Comment) -> String {
    hash(&serde_json::to_vec(comment).unwrap_or_default())
}

/// The hashes of a part's notes by id.
fn hashes(notes: &[Note]) -> BTreeMap<String, String> {
    notes
        .iter()
        .map(|note| (note.comment.id.clone(), note_hash(&note.comment)))
        .collect()
}

/// What a part's notes come to in one hash, from their ids and hashes.
fn digest(hashes: &BTreeMap<String, String>) -> String {
    hash(&serde_json::to_vec(hashes).unwrap_or_default())
}

fn bounded(text: &str) -> bool {
    text.len() <= MAX_FIELD
}

/// Whether an id is a plain one.
fn plain_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 64
        && id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | ':' | '.'))
}

/// Whether the texts of a note's record are within bounds.
fn texts_bounded(comment: &Comment) -> bool {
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
fn thread_bounded(comment: &Comment) -> bool {
    comment.thread.len() <= MAX_THREAD
        && comment
            .thread
            .iter()
            .all(|message| bounded(&message.text) && message.at.len() <= 64)
}

/// Whether a note that came from the other side is one the engine keeps: a plain id, and every text and list within bounds.
fn sound(note: &Note) -> bool {
    plain_id(&note.comment.id)
        && texts_bounded(&note.comment)
        && thread_bounded(&note.comment)
        && note
            .anchor
            .as_ref()
            .is_none_or(|anchor| anchor.to_string().len() <= MAX_ANCHOR)
}

fn all_sound(notes: &[Note]) -> bool {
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
fn part_of(path: &str) -> Option<(&str, PathBuf)> {
    let (work, branch) = path.split_once('/')?;
    let branch = relative(branch).filter(|_| path.ends_with(".md") && relative(path).is_some())?;
    Some((work, branch))
}

/// How one of the Mac's notes comes out of the merge, given the phone's version and what both last agreed: the note the Mac keeps (none
/// when the phone deleted it and the Mac did not change it), and whether both changed it.
fn merge_one(note: &Note, theirs: Option<&Note>, was: Option<&String>) -> (Option<Note>, bool) {
    let held = note_hash(&note.comment);
    let Some(theirs) = theirs else {
        return match was {
            Some(was) if *was == held => (None, false),
            Some(_) => (Some(note.clone()), true),
            None => (Some(note.clone()), false),
        };
    };
    let phone = note_hash(&theirs.comment);
    if phone == held || was == Some(&phone) {
        (Some(note.clone()), false)
    } else if was == Some(&held) {
        (Some(theirs.clone()), false)
    } else {
        (Some(note.clone()), true)
    }
}

/// How a note the Mac does not hold comes out of the merge: added on the phone, deleted on the Mac and untouched on the phone (gone), or
/// deleted on the Mac and changed on the phone (left for her).
fn phone_only(note: &Note, was: Option<&String>) -> (Option<Note>, bool) {
    match was {
        None => (Some(note.clone()), false),
        Some(was) if *was == note_hash(&note.comment) => (None, false),
        Some(_) => (None, true),
    }
}

/// Merges the phone's notes of a part into the Mac's, note by note, from what both last agreed: the list the Mac keeps, and the ids
/// both changed, which keep the Mac's version.
pub(crate) fn merge(
    base: &BTreeMap<String, String>,
    phone: &[Note],
    mac: &[Note],
) -> (Vec<Note>, Vec<String>) {
    let theirs: BTreeMap<&str, &Note> = phone
        .iter()
        .map(|note| (note.comment.id.as_str(), note))
        .collect();
    let ours: BTreeSet<&str> = mac.iter().map(|note| note.comment.id.as_str()).collect();
    let merged = mac
        .iter()
        .map(|note| {
            let id = note.comment.id.as_str();
            (id, merge_one(note, theirs.get(id).copied(), base.get(id)))
        })
        .chain(
            phone
                .iter()
                .filter(|note| !ours.contains(note.comment.id.as_str()))
                .map(|note| {
                    (
                        note.comment.id.as_str(),
                        phone_only(note, base.get(&note.comment.id)),
                    )
                }),
        );
    let (mut kept, mut conflicts) = (Vec::new(), Vec::new());
    for (id, (note, both)) in merged {
        kept.extend(note);
        if both {
            conflicts.push(id.to_owned());
        }
    }
    (kept, conflicts)
}

fn notes_from(listed: Vec<(Comment, Option<Value>)>) -> Vec<Note> {
    listed
        .into_iter()
        .map(|(comment, anchor)| Note { comment, anchor })
        .collect()
}

fn listed(notes: Vec<Note>) -> Vec<(Comment, Option<Value>)> {
    notes
        .into_iter()
        .map(|note| (note.comment, note.anchor))
        .collect()
}

/// Every part of the space whose leaves hold records, by its path in the space.
fn parts_with_notes(space: &Directory, works: &[String]) -> BTreeSet<String> {
    let mut found = BTreeSet::new();
    for work in works {
        let folder = Path::new(work).join(".vivarium/leaves");
        walk(space, &folder, &folder, work, &mut found);
    }
    found
}

fn walk(space: &Directory, top: &Path, folder: &Path, work: &str, found: &mut BTreeSet<String>) {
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

// ---------------------------------------------------------------------------------------------------------------------
// Both sides
// ---------------------------------------------------------------------------------------------------------------------

impl Engine {
    /// The works of the open space by their folders.
    fn work_ids(&self) -> Vec<String> {
        let state = lock(&self.state);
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
    pub(super) fn part_notes(&self, path: &str) -> Result<Vec<Note>, EngineError> {
        let (work, branch) = part_of(path).ok_or_else(|| EngineError::Invalid(path.to_owned()))?;
        let state = lock(&self.state);
        let directory = Directory::open(&state.work(work)?)?;
        let _files = review::lock_at(&directory)?;
        Ok(notes_from(comments::notes_of(&directory, &branch)?))
    }

    /// Puts `notes` in place of a part's through this side's store, when the part's notes are still `expected` (none to put them
    /// whatever they are); says whether they changed. A part whose notes changed meanwhile is left for the next sync.
    fn put_notes(
        &self,
        path: &str,
        expected: Option<&[Note]>,
        notes: Vec<Note>,
    ) -> Result<bool, EngineError> {
        let (work, branch) = part_of(path).ok_or_else(|| EngineError::Invalid(path.to_owned()))?;
        let mut state = lock(&self.state);
        let directory = Directory::open(&state.work(work)?)?;
        if directory.open_regular(&branch).is_err() {
            return Err(EngineError::NotFound(path.to_owned()));
        }
        let _files = review::lock_at(&directory)?;
        if let Some(expected) = expected {
            let now = notes_from(comments::notes_of(&directory, &branch)?);
            if hashes(&now) != hashes(expected) {
                return Err(EngineError::StaleComment);
            }
        }
        comments::take_notes(&mut state.store, &directory, &branch, listed(notes))
    }

    /// Merges the phone's notes of a part into this side's under one hold of the work, so that nothing the author does meanwhile is
    /// written over: the ids both changed, and whether the notes changed here.
    fn merge_part(&self, part: &PartNotes) -> Result<(Vec<String>, bool), EngineError> {
        let (work, branch) =
            part_of(&part.path).ok_or_else(|| EngineError::Invalid(part.path.clone()))?;
        let mut state = lock(&self.state);
        let directory = Directory::open(&state.work(work)?)?;
        if directory.open_regular(&branch).is_err() {
            return Err(EngineError::NotFound(part.path.clone()));
        }
        let _files = review::lock_at(&directory)?;
        let mac = notes_from(comments::notes_of(&directory, &branch)?);
        let (kept, conflicts) = merge(&part.base, &part.notes, &mac);
        let wrote = comments::take_notes(&mut state.store, &directory, &branch, listed(kept))?;
        Ok((conflicts, wrote))
    }

    /// The parts of the open space whose leaves hold records.
    fn noted_parts(&self) -> BTreeSet<String> {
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

// ---------------------------------------------------------------------------------------------------------------------
// The Mac
// ---------------------------------------------------------------------------------------------------------------------

impl Engine {
    /// What each of the Mac's parts with notes comes to, in one hash per part.
    pub(super) fn serve_note_digests(&self) -> Reply {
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

    /// Takes one part's notes from the phone in, note by note, and answers with what the Mac holds now.
    pub(super) fn serve_notes(&self, part: PartNotes) -> Reply {
        if !all_sound(&part.notes) || part.base.len() > MAX_NOTES * 2 {
            return Reply::refused("tooBig");
        }
        let conflicts = match self.merge_part(&part) {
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

// ---------------------------------------------------------------------------------------------------------------------
// The phone
// ---------------------------------------------------------------------------------------------------------------------

type Bases = BTreeMap<String, BTreeMap<String, String>>;

fn bases(root: &Path) -> Bases {
    serde_json::from_slice(&store::phone_file(root, store::NOTES_BASE)).unwrap_or_default()
}

fn set_bases(root: &Path, bases: &Bases) -> Result<(), EngineError> {
    let bytes = serde_json::to_vec_pretty(bases).map_err(|e| EngineError::Io(e.to_string()))?;
    store::set_phone_file(root, store::NOTES_BASE, &bytes)
        .map_err(|e| EngineError::SaveFailed(e.to_string()))
}

fn held(root: &Path) -> Vec<Held> {
    serde_json::from_slice(&store::phone_file(root, store::NOTE_CONFLICTS)).unwrap_or_default()
}

fn set_held(root: &Path, held: &[Held]) -> Result<(), EngineError> {
    let bytes = serde_json::to_vec_pretty(held).map_err(|e| EngineError::Io(e.to_string()))?;
    store::set_phone_file(root, store::NOTE_CONFLICTS, &bytes)
        .map_err(|e| EngineError::SaveFailed(e.to_string()))
}

/// What the phone keeps of one part once the Mac answered: the Mac's notes, her own for the ones both changed; the base it now agrees
/// with the Mac; and the notes that wait for her.
fn settled(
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

impl Engine {
    /// Sends every part whose notes may differ from the Mac's, takes the Mac's answer in and holds the notes both changed. Runs after
    /// the texts are merged, on the same connection; what fails waits for the next sync and never fails this one. Says how many
    /// parts were taken in.
    pub(super) async fn exchange_notes(&self, root: &Path, session: &mut Session) -> u32 {
        let Ok(Reply::NoteDigests { parts: theirs }) = session.call(Call::NoteDigests).await else {
            return 0;
        };
        let agreed = bases(root);
        let on_the_mac = store::phone_base(root).files;
        let mut paths = self.noted_parts();
        paths.extend(agreed.keys().cloned());
        paths.extend(theirs.keys().cloned());
        let mut taken = 0;
        for path in paths
            .into_iter()
            .filter(|path| on_the_mac.contains_key(path))
        {
            let Ok(mine) = self.part_notes(&path) else {
                continue;
            };
            let base = agreed.get(&path).cloned().unwrap_or_default();
            let (here, was) = (digest(&hashes(&mine)), digest(&base));
            let there = theirs
                .get(&path)
                .cloned()
                .unwrap_or_else(|| digest(&BTreeMap::new()));
            if here == was && was == there {
                continue;
            }
            let part = PartNotes {
                path: path.clone(),
                base: base.clone(),
                notes: mine.clone(),
            };
            match session.call(Call::Notes { part }).await {
                Ok(Reply::Notes { merged }) if merged.path == path && all_sound(&merged.notes) => {
                    taken += u32::from(self.take_merged(root, &mine, &base, merged).is_ok());
                }
                Ok(_) => {}
                Err(_) => break,
            }
        }
        taken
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
        self.put_notes(&path, Some(mine), kept)?;
        let mut all = bases(root);
        if agreed.is_empty() {
            all.remove(&path);
        } else {
            all.insert(path.clone(), agreed);
        }
        set_bases(root, &all)?;
        let mut left: Vec<Held> = held(root)
            .into_iter()
            .filter(|item| item.path != path)
            .collect();
        left.extend(waiting);
        set_held(root, &left)
    }

    /// The notes that wait for her choice, as the sheet shows them: her version beside the Mac's.
    pub(super) fn note_conflicts(&self, root: &Path) -> Vec<(String, NoteConflict)> {
        held(root)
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
    /// counts the Mac's version as the one both agree on, so that her choice travels at the next sync.
    ///
    /// # Errors
    /// When the app was not launched on a space, the note does not wait for her, or it cannot be written.
    pub fn resolve_note_conflict(
        &self,
        path: &str,
        id: &str,
        choice: SyncChoice,
    ) -> Result<(), EngineError> {
        let root = self.phone_root()?;
        let mut waiting = held(&root);
        let at = waiting
            .iter()
            .position(|item| item.path == path && item.id == id)
            .ok_or_else(|| EngineError::Invalid(format!("no note waits: {id}")))?;
        let item = waiting.remove(at);
        if choice == SyncChoice::Mac {
            self.put_mac_note(path, id, item.mac.clone())?;
        }
        let mut all = bases(&root);
        let part = all.entry(path.to_owned()).or_default();
        match item.mac.as_ref().map(note_hash) {
            Some(mac) => part.insert(id.to_owned(), mac),
            None => part.remove(id),
        };
        set_bases(&root, &all)?;
        set_held(&root, &waiting)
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
