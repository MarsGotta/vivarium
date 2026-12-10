//! Marking the open branch as published: the author's pending words and the two front-matter lines
//! go to disk in one write through the store, so the file holds both or neither.
//!
//! What the mark is written onto is decided when the author confirms, from the file as it stands at
//! that moment:
//!
//! - a part that already says it is published keeps its publication as it stands, and nothing is
//!   written;
//! - a file that changed outside Vivarium since it was read, with no words waiting in the editor,
//!   takes the mark onto what the other program left;
//! - a file that changed outside Vivarium while the editor holds words that are not saved yet is
//!   left alone: saving those words would overwrite the other program's change, so the words stay
//!   in the editor for the choice between the two versions;
//! - any other file takes the mark and the pending words in one write, and only over the bytes that
//!   were read: a change that lands between the read and the write refuses the write, and nothing
//!   is retried.

use std::{fs, path::Path};
#[cfg(debug_assertions)]
use std::{
    path::PathBuf,
    time::{Duration, Instant},
};

use vivarium_core::{Document, is_published, mark_published, split};

use crate::comments::{CommentEditState, CommentPlacement};
use crate::engine::{Open, advance_review, blocks_of, reading_minutes};
use crate::error::EngineError;
use crate::payload::{BlockEdit, PublishOutcome, PublishReceipt};
use crate::store::{self, Stamp, Store};

/// How long a debug build holds the write for a check that changes the file in between.
#[cfg(debug_assertions)]
const HOLD_LIMIT: Duration = Duration::from_secs(60);

/// Marks the open branch as published on `today`, with the words the editor holds.
///
/// # Errors
/// When the file changed outside since it was read and the editor holds unsaved words, or since the
/// read made to mark it (nothing is written), when the folder does not let the file be written
/// (nothing is written), or when the branch has no front matter to mark.
pub(crate) fn publish(
    store: &mut Store,
    work: &Path,
    open: &mut Open,
    edits: Option<Vec<BlockEdit>>,
    editor_base: &str,
    today: &str,
    review: Option<CommentEditState>,
) -> Result<PublishReceipt, EngineError> {
    let (document, base, reload) = read_to_publish(open, editor_base, edits.is_some())?;
    let (placements, checkpoint) = review.map_or_else(
        || (None, open.comment_checkpoint.clone()),
        |review| (Some(review.placements), review.checkpoint),
    );
    let (document, outcome) = if is_published(document.source()) {
        (document, PublishOutcome::AlreadyPublished)
    } else {
        let edited = match edits {
            Some(edits) => open.compose(edits, checkpoint.as_deref())?,
            None => document,
        };
        (
            write_mark(store, work, open, edited, &base, today, placements)?,
            PublishOutcome::Marked,
        )
    };
    open.document = document.into();
    if outcome == PublishOutcome::Marked {
        open.comment_checkpoint = checkpoint;
    }
    open.hash = store::hash(open.document.source().as_bytes());
    if let Ok(stamp) = Stamp::of(&open.path) {
        open.stamp = stamp;
    }
    Ok(PublishReceipt {
        outcome,
        revision: open.hash.clone(),
        reading_minutes: reading_minutes(&open.document),
        blocks: reload.then(|| blocks_of(&open.document)),
        comments: reload
            .then(|| open.review_cards(store, work).ok())
            .flatten(),
    })
}

fn read_to_publish(
    open: &Open,
    editor_base: &str,
    has_edits: bool,
) -> Result<(Document, String, bool), EngineError> {
    let on_disk = fs::read(&open.path)?;
    let base = store::hash(&on_disk);
    let editor_is_behind = editor_base != open.hash;
    if has_edits && (base != editor_base || editor_is_behind) {
        return Err(EngineError::ExternalEditConflict);
    }
    let source = String::from_utf8(on_disk)
        .map_err(|_| EngineError::Invalid("the file is not UTF-8 text".to_owned()))?;
    let changed_outside = split(&source).body != split(open.document.source()).body;
    let document = if changed_outside {
        Document::parse(source)
    } else {
        open.document.resplice(source)
    };
    Ok((document, base, changed_outside || editor_is_behind))
}

fn write_mark(
    store: &mut Store,
    work: &Path,
    open: &Open,
    document: Document,
    base: &str,
    today: &str,
    placements: Option<Vec<CommentPlacement>>,
) -> Result<Document, EngineError> {
    let marked = mark_published(document.source(), today)
        .ok_or_else(|| EngineError::Invalid("the branch has no front matter to mark".to_owned()))?;
    let marked = document.resplice(marked);
    let revision = store::hash(marked.source().as_bytes());
    let review = if placements.is_some()
        || split(document.source()).body == split(open.document.source()).body
    {
        open.stage_review_edits(store, work, &marked, &revision, placements)?
    } else {
        None
    };
    hold_write();
    open.write_from(store, marked.source(), base)?;
    advance_review(review, store, &revision);
    Ok(marked)
}

/// Debug builds alone: `VIVARIUM_DEBUG_PUBLISH_HOLD=<path>` holds the write between the read made
/// to mark the part and the write of the mark, so a check can change the file or its folder in
/// between. The engine writes the file at that path once it has read the branch and waits until the
/// check removes it; the installed app has no such setting.
#[cfg(debug_assertions)]
fn hold_write() {
    let Ok(path) = std::env::var("VIVARIUM_DEBUG_PUBLISH_HOLD") else {
        return;
    };
    let path = PathBuf::from(path);
    if store::signal_publish_hold(&path).is_err() {
        return;
    }
    let deadline = Instant::now() + HOLD_LIMIT;
    while path.exists() && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(20));
    }
}

#[cfg(not(debug_assertions))]
fn hold_write() {}
