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

use std::fs;
use std::path::Path;

use vivarium_core::{Document, Kit, RootHeader, is_published, split};

use crate::base::error::EngineError;
use crate::base::trouble_log::Heeded;
use crate::kit::{AdditionsConfig, additions, preparation, publish_facts};
use crate::publishing::payload::{PublishOutcome, PublishReceipt};
use crate::publishing::publication;
use crate::roots::additions::{Named, draft_facts};
use crate::roots::{RootSource, knowers, link_path, linked_now, root_sources};
use crate::store::{self, Store};
use crate::text::blocks::{blocks_of, reading_minutes};
use crate::text::payload::BlockEdit;
use crate::tree::{self, Locations};
use crate::writing::comments::CommentEditState;
use crate::writing::open_part::{CommentsGo, Open, advance_review};

#[cfg(debug_assertions)]
use std::{
    path::PathBuf,
    time::{Duration, Instant},
};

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
    let moves = Locations::read(work).noted("publish", "moves-unread");
    let moves = moves.unwrap_or_default();
    let part = Named {
        branch: branch_id,
        moves: &moves,
    };
    let mut facts: Vec<String> = Vec::new();
    for root in &roots {
        let Some(header) = RootHeader::read(split(root.seen()).front) else {
            continue;
        };
        let known = knowers::entries(&header, &preparation.knowledge)
            .into_iter()
            .filter(|line| line.since.is_some_and(|since| part.by(&root.id, since)))
            .filter_map(|line| {
                let who = name_of(&reference(&moves, &root.id, line.who)?);
                let said = if line.suspects {
                    &words.suspects
                } else {
                    &words.known_by
                };
                Some(said.replace("{who}", &who).replace("{what}", &root.name))
            });
        let sourced = comes_from(root, &header, &part, &config)
            .then(|| words.sourced.replace("{name}", &root.name));
        for fact in known.chain(sourced) {
            if !facts.contains(&fact) {
                facts.push(fact);
            }
        }
    }
    facts
}

/// Whether the sheet names the part as where it comes from, or keeps a draft fact from it.
fn comes_from(
    root: &RootSource,
    header: &RootHeader<'_>,
    part: &Named<'_>,
    config: &AdditionsConfig,
) -> bool {
    let named = header
        .records("sources", &["resource".to_owned()])
        .into_iter()
        .filter_map(|row| row.into_iter().flatten().next().map(str::to_owned))
        .filter_map(link_path)
        .any(|path| part.by(&root.id, &path));
    named || !draft_facts(root, part, config).is_empty()
}

/// What a link of the sheet `from` names now, when it is not the sheet itself.
fn reference(moves: &Locations, from: &str, to: &str) -> Option<String> {
    linked_now(moves, from, to).filter(|id| id != from)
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
    let (comments, checkpoint) = open.comments_said(review);
    let (document, outcome) = if is_published(document.source()) {
        (document, PublishOutcome::AlreadyPublished)
    } else {
        let edited = match edits {
            Some(edits) => open.compose(edits, checkpoint.as_deref())?,
            None => document,
        };
        (
            write_mark(store, work, kit, open, edited, &base, today, comments)?,
            PublishOutcome::Marked,
        )
    };
    open.take(document);
    if outcome == PublishOutcome::Marked {
        open.set_comment_checkpoint(checkpoint);
    }
    Ok(PublishReceipt {
        outcome,
        revision: open.hash().to_owned(),
        reading_minutes: reading_minutes(open.document()),
        blocks: reload.then(|| blocks_of(open.document())),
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
    let on_disk = fs::read(open.path())?;
    let base = store::hash(&on_disk);
    let editor_is_behind = editor_base != open.hash();
    if has_edits && (base != editor_base || editor_is_behind) {
        return Err(EngineError::ExternalEditConflict);
    }
    let source = String::from_utf8(on_disk)
        .map_err(|_| EngineError::Invalid("the file is not UTF-8 text".to_owned()))?;
    let changed_outside = split(&source).body != open.document().body();
    let document = if changed_outside {
        open.document().reread(source)
    } else {
        open.document().resplice(source)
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
    comments: CommentsGo,
) -> Result<Document, EngineError> {
    // What the branch is called when it is published is what it stays called: its number is written
    // with the mark, so that nothing counted before it can change it afterwards.
    let nodes = tree::scan(work, kit);
    let node = nodes.iter().find(|node| node.id == open.branch_id());
    // The level is read from the file as it is now: a part another program made into something a mark
    // does not belong on is not marked, and the author is told it changed.
    if !node.is_some_and(|node| kit.is_publishable(&node.level.id)) {
        return Err(EngineError::ExternalEditConflict);
    }
    let number = node.and_then(|node| node.number);
    let marked = publication::published(document.source(), today, number, None)
        .ok_or_else(|| EngineError::Invalid("the branch has no front matter to mark".to_owned()))?;
    let marked = document.resplice(marked);
    let revision = store::hash(marked.source().as_bytes());
    let comments = match comments {
        CommentsGo::Unasked if document.body() == open.document().body() => {
            CommentsGo::WithTheirWords
        }
        comments => comments,
    };
    let review = open.stage_review(store, work, (&marked, &revision), comments)?;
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
