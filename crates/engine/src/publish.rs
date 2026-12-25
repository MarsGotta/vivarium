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

use vivarium_core::{Document, Kit, RootHeader, is_published, mark_published, split};

use crate::additions::{draft_facts, firm};
use crate::comments::{CommentEditState, CommentPlacement};
use crate::engine::{Open, advance_review, blocks_of, reading_minutes};
use crate::error::EngineError;
use crate::kit::{additions, preparation, publish_facts};
use crate::knowers;
use crate::payload::{BlockEdit, PublishOutcome, PublishReceipt};
use crate::roots::{link_path, reference_path, root_sources};
use crate::store::{self, Stamp, Store};

/// The facts the open branch's saved text establishes, worded by the kit: what the roots declare
/// as known since this branch, and the roots that name it as their source. They turn from draft
/// to firm with the branch, so the dialog tells the author which ones that is. Nothing is written.
pub(crate) fn established_facts(
    work: &store::Directory,
    branch_id: &str,
    kit: &Kit,
) -> Vec<String> {
    let (Some(words), Some(preparation)) = (publish_facts(kit), preparation(kit)) else {
        return Vec::new();
    };
    let roots = root_sources(work);
    let name_of = |id: &str| {
        roots
            .iter()
            .find(|root| root.id == id)
            .map_or_else(|| id.to_owned(), |root| root.name.clone())
    };
    let config = additions(kit);
    let mut facts: Vec<String> = Vec::new();
    for root in &roots {
        let Some(header) = RootHeader::read(split(&root.source).front) else {
            continue;
        };
        let known = knowers::entries(&header, &preparation.knowledge)
            .into_iter()
            .filter(|line| {
                line.since
                    .is_some_and(|since| reference(&root.id, since).as_deref() == Some(branch_id))
            })
            .filter_map(|line| {
                let said = if line.suspects {
                    &words.suspects
                } else {
                    &words.known_by
                };
                let who = reference(&root.id, line.who)?;
                Some(
                    said.replace("{who}", &name_of(&who))
                        .replace("{what}", &root.name),
                )
            });
        let sourced = header
            .records("sources", &["resource".to_owned()])
            .into_iter()
            .filter_map(|row| row.into_iter().flatten().next().map(str::to_owned))
            .filter_map(link_path)
            .filter(|path| reference(&root.id, path).as_deref() == Some(branch_id))
            .map(|_| words.sourced.replace("{name}", &root.name));
        let added = (!draft_facts(root, branch_id, &config).is_empty())
            .then(|| words.sourced.replace("{name}", &root.name));
        for fact in known.chain(sourced).chain(added) {
            if !facts.contains(&fact) {
                facts.push(fact);
            }
        }
    }
    facts
}

fn reference(from: &str, to: &str) -> Option<String> {
    let id = reference_path(from, to)?.to_str()?.to_owned();
    (id != from).then_some(id)
}

/// How long a debug build holds the write for a check that changes the file in between.
#[cfg(debug_assertions)]
const HOLD_LIMIT: Duration = Duration::from_secs(60);

/// Marks the open branch as published on `today`, with the words the editor holds.
///
/// # Errors
/// When the file changed outside since it was read and the editor holds unsaved words, or since the
/// read made to mark it (nothing is written), when the folder does not let the file be written
/// (nothing is written), or when the branch has no front matter to mark.
#[allow(clippy::too_many_arguments)]
pub(crate) fn publish(
    store: &mut Store,
    work: &Path,
    kit: &Kit,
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
            write_mark(store, work, kit, open, edited, &base, today, placements)?,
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
        open.document.reread(source)
    } else {
        open.document.resplice(source)
    };
    Ok((document, base, changed_outside || editor_is_behind))
}

#[allow(clippy::too_many_arguments)]
fn write_mark(
    store: &mut Store,
    work: &Path,
    kit: &Kit,
    open: &Open,
    document: Document,
    base: &str,
    today: &str,
    placements: Option<Vec<CommentPlacement>>,
) -> Result<Document, EngineError> {
    let marked = mark_published(document.source(), today)
        .ok_or_else(|| EngineError::Invalid("the branch has no front matter to mark".to_owned()))?;
    // What the branch is called when it is published is what it stays called: its number is written
    // with the mark, so that nothing counted before it can change it afterwards.
    let nodes = crate::tree::scan(work, kit);
    let node = nodes.iter().find(|node| node.id == open.branch_id);
    // The level is read from the file as it is now: a part another program made into something a mark
    // does not belong on is not marked, and the author is told it changed.
    if !node.is_some_and(|node| kit.is_publishable(&node.level.id)) {
        return Err(EngineError::ExternalEditConflict);
    }
    let number = node.and_then(|node| node.number);
    let marked = number
        .and_then(|number| vivarium_core::with_number(&marked, Some(number)))
        .unwrap_or(marked);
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
    if let Ok(directory) = store::Directory::open(work) {
        firm(store, &directory, &open.branch_id, &additions(kit));
    }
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

#[cfg(test)]
mod facts_tests {
    use std::fs;

    use super::*;
    use crate::kit::default_kit;

    const PART: &str = "branches/part-2.md";

    fn work() -> Result<tempfile::TempDir, Box<dyn std::error::Error>> {
        let work = tempfile::tempdir()?;
        for (path, text) in [
            (
                "roots/characters/theo.md",
                "---\ntype: Character\ntitle: Theo\n---\n\nUn amigo.\n",
            ),
            (
                "roots/secrets/letters.md",
                "---\ntype: Secret\ntitle: Las cartas\nx-vivarium-known-by:\n  - who: ../characters/theo.md\n    since: ../../branches/part-2.md\n  - who: ../characters/theo.md\n    since: ../../branches/part-1.md\n---\n\nEl fajo.\n",
            ),
            (
                "roots/details/cord.md",
                "---\ntype: Detail\ntitle: El cordel del abrigo\nsources:\n  - resource: ../../branches/part-2.md\n---\n\nUn cordel.\n",
            ),
            (
                "roots/details/other.md",
                "---\ntype: Detail\ntitle: Otro\nsources:\n  - resource: ../../branches/part-1.md\n---\n\nNada.\n",
            ),
        ] {
            let file = work.path().join(path);
            fs::create_dir_all(file.parent().ok_or("no parent")?)?;
            fs::write(file, text)?;
        }
        Ok(work)
    }

    #[test]
    fn a_part_lists_the_facts_that_name_it_in_the_kits_words()
    -> Result<(), Box<dyn std::error::Error>> {
        let work = work()?;
        let kit = default_kit()?.kit;
        let facts = established_facts(&store::Directory::open(work.path())?, PART, &kit);
        assert_eq!(facts, ["El cordel del abrigo", "Theo sabe de Las cartas"]);
        let none = established_facts(
            &store::Directory::open(work.path())?,
            "branches/part-3.md",
            &kit,
        );
        assert!(none.is_empty());
        Ok(())
    }
}
