//! Two sides' notes of one part joined note by note, by id, from what both last agreed. One added on either side is on both; one
//! changed on one side only takes that change; one deleted on one side and untouched on the other is deleted; one changed on both,
//! or deleted on one and changed on the other, is named as a conflict, and the list keeps this side's.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::Comment;
use crate::store::hash;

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

/// The hash of a note's record: what tells whether it changed.
pub(crate) fn note_hash(comment: &Comment) -> String {
    hash(&serde_json::to_vec(comment).unwrap_or_default())
}

/// How one of this side's notes comes out of the merge, given the other's version and what both last agreed: the note that is kept
/// (none when the other side deleted it and this one did not change it), and whether both changed it.
fn merge_one(note: &Note, theirs: Option<&Note>, was: Option<&String>) -> (Option<Note>, bool) {
    let held = note_hash(&note.comment);
    let Some(theirs) = theirs else {
        return match was {
            Some(was) if *was == held => (None, false),
            Some(_) => (Some(note.clone()), true),
            None => (Some(note.clone()), false),
        };
    };
    let other = note_hash(&theirs.comment);
    if other == held || was == Some(&other) {
        (Some(note.clone()), false)
    } else if was == Some(&held) {
        (Some(theirs.clone()), false)
    } else {
        (Some(note.clone()), true)
    }
}

/// How a note this side does not hold comes out of the merge: added on the other, deleted here and untouched there (gone), or
/// deleted here and changed there (left to choose).
fn only_theirs(note: &Note, was: Option<&String>) -> (Option<Note>, bool) {
    match was {
        None => (Some(note.clone()), false),
        Some(was) if *was == note_hash(&note.comment) => (None, false),
        Some(_) => (None, true),
    }
}

/// Merges the other side's notes of a part into this side's, from the hashes both last agreed (`base`): the list that is kept, and
/// the ids both changed, which keep this side's version.
pub(crate) fn merge(
    base: &BTreeMap<String, String>,
    theirs: &[Note],
    ours: &[Note],
) -> (Vec<Note>, Vec<String>) {
    let by_id: BTreeMap<&str, &Note> = theirs
        .iter()
        .map(|note| (note.comment.id.as_str(), note))
        .collect();
    let held: BTreeSet<&str> = ours.iter().map(|note| note.comment.id.as_str()).collect();
    let merged = ours
        .iter()
        .map(|note| {
            let id = note.comment.id.as_str();
            (id, merge_one(note, by_id.get(id).copied(), base.get(id)))
        })
        .chain(
            theirs
                .iter()
                .filter(|note| !held.contains(note.comment.id.as_str()))
                .map(|note| {
                    (
                        note.comment.id.as_str(),
                        only_theirs(note, base.get(&note.comment.id)),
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
