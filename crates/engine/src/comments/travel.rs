//! Her notes and the review's cards as they travel between the phone and its Mac: what a part's leaves hold, each record with where
//! its side last placed it in the text, and the same taken in on the other side through the store. A decision she took on a card on
//! the phone is written on the Mac with the records the desktop's own decision writes.
//!
//! Where a note stands is each side's own: the other side's placement is taken only for a note new to this side, and only when it
//! places the note in this side's text by the desktop's own rules (the same revision, or a context that finds it again). Otherwise
//! the note's quote places it, as an imported comment's does.

use std::collections::BTreeSet;
use std::path::Path;

use serde_json::Value;
use vivarium_core::Document;

use super::{
    Comment, Context, Leaves, Pending, Tracking, TrackingFile, prose_revision, remember_outcome,
};
use crate::error::EngineError;
use crate::store::{Decision, Directory, Store, hash, review};

/// A part's comments, oldest first, each with where its side last placed it (none when it has no placement of its own).
///
/// # Errors
/// When the part's records cannot be read.
pub(crate) fn notes_of(
    work: &Directory,
    branch: &Path,
) -> Result<Vec<(Comment, Option<Value>)>, EngineError> {
    let Some(saved) = review::leaves(work, &work.path().join(branch))?.decode::<Leaves>()? else {
        return Ok(Vec::new());
    };
    let tracked = review::tracking(work, &work.path().join(branch))?
        .decode::<TrackingFile>()?
        .unwrap_or_default()
        .anchors;
    let Leaves {
        comments,
        initial_anchors,
        ..
    } = saved;
    Ok(comments
        .into_iter()
        .map(|comment| {
            let placed = tracked
                .get(&comment.id)
                .or_else(|| initial_anchors.get(&comment.id))
                .cloned()
                .flatten()
                .and_then(|context| serde_json::to_value(context).ok());
            (comment, placed)
        })
        .collect())
}

/// Puts `notes` in place of what the part's leaves hold, through the store, and says whether they changed. A note new to this side
/// takes the other side's placement when that places it here.
///
/// # Errors
/// When the part's records cannot be read or written.
pub(crate) fn take_notes(
    store: &mut Store,
    work: &Directory,
    branch: &Path,
    notes: Vec<(Comment, Option<Value>)>,
) -> Result<bool, EngineError> {
    let mut leaves = review::leaves(work, &work.path().join(branch))?;
    let saved = leaves.decode::<Leaves>()?.unwrap_or(Leaves {
        version: 1,
        comments: Vec::new(),
        initial_anchors: Tracking::new(),
    });
    if saved.version != 1 {
        return Err(EngineError::Invalid("unknown leaves version".to_owned()));
    }
    let comments: Vec<Comment> = notes.iter().map(|(comment, _)| comment.clone()).collect();
    if comments == saved.comments {
        return Ok(false);
    }
    let known: BTreeSet<&str> = saved.comments.iter().map(|c| c.id.as_str()).collect();
    let placed: Vec<(String, Context)> = notes
        .into_iter()
        .filter(|(comment, _)| !known.contains(comment.id.as_str()))
        .filter_map(|(comment, placed)| Some((comment.id, serde_json::from_value(placed?).ok()?)))
        .collect();
    place(store, work, branch, placed)?;
    let initial_anchors = saved
        .initial_anchors
        .into_iter()
        .filter(|(id, _)| comments.iter().any(|comment| &comment.id == id))
        .collect();
    leaves.save(
        store,
        &Leaves {
            version: 1,
            comments,
            initial_anchors,
        },
    )?;
    Ok(true)
}

/// Puts the notes left at the place a part had with the ones it has where it is now, the older first, and leaves none at the old place.
///
/// # Errors
/// When the records of either place cannot be read or written. Nothing leaves the old place before it is at the new one.
pub(crate) fn join_notes(
    store: &mut Store,
    (work, from): (&Directory, &Path),
    (other, to): (&Directory, &Path),
) -> Result<(), EngineError> {
    let _files = review::lock_at(other)?;
    let here = notes_of(other, to)?;
    let known: BTreeSet<String> = here.iter().map(|(note, _)| note.id.clone()).collect();
    let mut notes = notes_of(work, from)?;
    notes.retain(|(note, _)| !known.contains(&note.id));
    notes.extend(here);
    take_notes(store, other, to, notes)?;
    let from = work.path().join(from);
    review::tracking(work, &from)?.clear(store)?;
    Ok(review::leaves(work, &from)?.clear(store)?)
}

/// Keeps the other side's placement of new notes where it places them in this side's text, as this side's own tracking would.
fn place(
    store: &mut Store,
    work: &Directory,
    branch: &Path,
    placed: Vec<(String, Context)>,
) -> Result<(), EngineError> {
    let Ok(bytes) = work.read(branch) else {
        return Ok(());
    };
    let revision = hash(&bytes);
    let source = String::from_utf8_lossy(&bytes).into_owned();
    let body = prose_revision(Document::parse(source).body());
    let usable: Vec<_> = placed
        .into_iter()
        .filter(|(_, context)| {
            context.unique || context.revision == body || context.revision == revision
        })
        .collect();
    if usable.is_empty() {
        return Ok(());
    }
    let mut tracking = review::tracking(work, &work.path().join(branch))?;
    let mut file: TrackingFile = tracking.decode()?.unwrap_or_default();
    for (id, context) in usable {
        if let Some(pending) = &mut file.pending {
            pending.anchors.insert(id.clone(), Some(context.clone()));
        }
        file.anchors.insert(id, Some(context));
    }
    tracking.save(store, &file)?;
    Ok(())
}

/// The decision log's line for a decision she took on a card, as the desktop's review writes it.
///
/// # Errors
/// When the line cannot be written down.
fn card_line(
    branch: &str,
    date: &str,
    comment: &Comment,
    proposed: Option<&str>,
) -> Result<String, EngineError> {
    let pending = Pending::new(
        String::new(),
        date,
        comment.clone(),
        proposed.map(str::to_owned),
    );
    let decision = Decision {
        date,
        branch,
        action: pending.action(),
    };
    let line = serde_json::to_string(&decision).map_err(|e| EngineError::Io(e.to_string()))?;
    Ok(format!("{line}\n"))
}

/// Writes on the Mac what she decided on a card on the phone with the records the desktop's decision writes: its line in the decision
/// log (unless the log holds it already), the outcome and, when she corrected the proposal, the correction. Says whether the line was
/// new. The card's state itself travels with the notes.
///
/// # Errors
/// When the log cannot be written.
pub(crate) fn record_card(
    store: &mut Store,
    work: &Path,
    branch: &str,
    date: &str,
    comment: Comment,
    proposed: Option<String>,
) -> Result<bool, EngineError> {
    let line = card_line(branch, date, &comment, proposed.as_deref())?;
    let wrote = store.append_decision_lines(work, &line)?;
    let pending = Pending::new(String::new(), date, comment, proposed);
    remember_outcome(store, work, branch, &pending);
    Ok(wrote)
}
