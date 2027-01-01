//! Where a comment sits when the text around it changes, in Vivarium or outside it, and the marks in
//! headings, lists, quotes and tables, on a real author space. Comments live in the author's files, so none is ever
//! lost, copied or moved to other words.

use std::error::Error;
use std::fs;
use std::path::PathBuf;

use vivarium_core::{CommentProse, CommentSpan, Document, split};

use crate::base::error::EngineError;
use crate::store::{Directory, Store, review};
use crate::team::api::tests::tool_server::{PART_2, Run, Test, WORK, opened};
use crate::writing::api::tests::support::{
    BRANCH, COMMENT_ID, ORIGINAL, branch_with_comment, offered_ranges,
};
use crate::writing::comments::{
    self, CommentAction, CommentCard, CommentEditState, CommentPlacement, CommentRange,
    CommentStatus, Place, Proposal,
};
use crate::writing::open_part::editor_edits;
use crate::writing::payload::BranchView;

const FRONT: &str =
    "---\ntype: Branch\nstatus: draft\nx-vivarium-level: part\nx-vivarium-order: 2\n---\n";

fn part_path(run: &Run) -> PathBuf {
    run.space.path().join(WORK).join(PART_2)
}

/// A space whose open part holds `prose`, read by the engine.
fn with_prose(prose: &str) -> Result<(Run, BranchView), Box<dyn Error>> {
    let run = opened()?;
    fs::write(part_path(&run), format!("{FRONT}{prose}"))?;
    let shown = run.engine.open_branch(WORK, PART_2)?;
    Ok((run, shown))
}

fn ids(shown: &BranchView) -> Vec<String> {
    shown
        .blocks
        .iter()
        .map(|block| block.id().to_owned())
        .collect()
}

/// The AI's comment on `quote` inside the block `id`, kept the way a review keeps it.
fn propose(run: &Run, id: &str, quote: &str, start: u32) -> Test {
    let work = Directory::open(&run.space.path().join(WORK))?;
    let source = fs::read_to_string(part_path(run))?;
    let document = Document::parse(source);
    let prose = CommentProse::new(&document);
    let spans = [CommentSpan {
        block_id: id.to_owned(),
        start,
        end: start + u32::try_from(quote.encode_utf16().count())?,
    }];
    let range = prose.range(&spans).ok_or("the word is not there")?;
    let within = Place::of(&prose, range, document.body()).ok_or("no place")?;
    comments::propose(
        &mut Store::default(),
        &work,
        &part_path(run),
        &[Proposal {
            quote,
            label: None,
            root: None,
            within: Some(&within),
            place: None,
            rationale: "Mira esta palabra.",
            proposal: Some("niebla"),
            model: None,
            second_reading: false,
            at: "2026-12-09T12:00:00Z",
        }],
    )?;
    Ok(())
}

/// The cards the app would show for the part as it is on disk now.
fn cards(run: &Run) -> Result<Vec<CommentCard>, Box<dyn Error>> {
    let shown = run.engine.open_branch(WORK, PART_2)?;
    Ok(shown.comments.unwrap_or_default())
}

const TWINS: &str = "\nAntes.\n\nLa marea subía.\n\nLa marea subía.\n\nDespués.\n";

/// The part with the twin at `at` (0 first, 1 second) deleted, as an editor outside Vivarium would.
fn without_twin(at: usize) -> String {
    let mut seen = 0;
    let kept: Vec<&str> = TWINS
        .trim_matches('\n')
        .split("\n\n")
        .filter(|paragraph| {
            if *paragraph != "La marea subía." {
                return true;
            }
            seen += 1;
            seen - 1 != at
        })
        .collect();
    format!("\n{}\n", kept.join("\n\n"))
}

/// comments-edges: a proposal on one of two identical paragraphs is not handed to the other when the
/// first is deleted outside Vivarium: it stays, detached, with its quote.
fn twin_deleted(commented: u32, deleted: usize) -> Test {
    let (run, shown) = with_prose(TWINS)?;
    let block = ids(&shown)[1 + commented as usize].clone();
    propose(&run, &block, "marea", 3)?;
    assert_eq!(
        cards(&run)?[0].ranges.len(),
        1,
        "anchored before the outside edit"
    );
    fs::write(part_path(&run), format!("{FRONT}{}", without_twin(deleted)))?;
    let after = cards(&run)?;
    assert_eq!(after.len(), 1, "the comment is kept, never lost or copied");
    assert_eq!(after[0].comment.status, CommentStatus::Open);
    assert_eq!(after[0].comment.quote, "marea");
    assert!(
        after[0].ranges.is_empty(),
        "detached rather than moved to the other twin"
    );
    Ok(())
}

#[test]
fn the_first_of_two_identical_paragraphs_deleted_detaches_the_comment_on_it() -> Test {
    twin_deleted(0, 0)
}

#[test]
fn the_second_of_two_identical_paragraphs_deleted_detaches_the_comment_on_it() -> Test {
    twin_deleted(1, 1)
}

#[test]
fn deleting_the_other_twin_detaches_the_comment_on_the_first() -> Test {
    twin_deleted(0, 1)
}

#[test]
fn deleting_the_other_twin_detaches_the_comment_on_the_second() -> Test {
    twin_deleted(1, 0)
}

/// A comment written into the leaves file with only its quote and the words around it, as the files of
/// the earliest versions and an assistant's hand-written file hold it: no placement was ever recorded.
fn leaves_only(run: &Run, quote: &str, prefix: &str, suffix: &str) -> Test {
    let work = Directory::open(&run.space.path().join(WORK))?;
    review::leaves(&work, &part_path(run))?
        .save(
            &mut Store::default(),
            &serde_json::json!({
                "version": 1,
                "comments": [{
                    "id": "735bf8e1-f71f-4f20-917a-abac5059a4e7", "author": "ai", "label": "voz",
                    "quote": quote, "prefix": prefix, "suffix": suffix,
                    "rationale": "Mira esta palabra.", "proposal": "niebla",
                    "status": "open", "reason": null, "createdAt": "2026-12-09T12:00:00Z", "thread": []
                }]
            }),
        )
        .map_err(EngineError::from)?;
    Ok(())
}

/// comments-edges: a comment with no recorded placement, on one of two identical paragraphs, is not
/// handed to the survivor when the other is deleted while Vivarium is closed.
fn untracked_twin_deleted(deleted: usize) -> Test {
    let (run, _) = with_prose("\nAntes.\n\nLa marea subía.\n\nDespués.\n")?;
    // Written when the twins were both there: the comment is on the second.
    fs::write(part_path(&run), format!("{FRONT}{TWINS}"))?;
    leaves_only(
        &run,
        "marea",
        "Antes.\n\nLa marea subía.\n\nLa ",
        " subía.\n\nDespués.",
    )?;
    assert_eq!(
        cards(&run)?[0].ranges.len(),
        1,
        "anchored on the second twin"
    );
    // The part is changed outside Vivarium before it is opened again, and its record of placements is gone.
    let work = Directory::open(&run.space.path().join(WORK))?;
    review::tracking(&work, &part_path(&run))?.clear(&Store::default())?;
    fs::write(part_path(&run), format!("{FRONT}{}", without_twin(deleted)))?;
    let after = cards(&run)?;
    assert_eq!(after.len(), 1);
    assert!(
        after[0].ranges.is_empty(),
        "detached rather than moved to the other twin"
    );
    Ok(())
}

#[test]
fn a_comment_with_no_recorded_place_does_not_follow_the_survivor_of_the_first_twin() -> Test {
    untracked_twin_deleted(0)
}

#[test]
fn a_comment_with_no_recorded_place_does_not_follow_the_survivor_of_the_second_twin() -> Test {
    untracked_twin_deleted(1)
}

#[test]
fn a_known_repeat_keeps_its_position_through_publication_and_detaches_after_an_outside_edit() -> Test
{
    let head = split(ORIGINAL).front;
    let paragraph = format!("{}eco{}", "a".repeat(32), "b".repeat(32));
    let source = format!("{head}\n{paragraph}\n\n{paragraph}");
    let (_space, engine, path, shown) = branch_with_comment(&source, " subía.")?;
    const NOTE: &str = "dbe172ff-504d-4612-9b67-a0d62cd45b02";
    engine.comment_action(
        WORK,
        BRANCH,
        &shown.revision,
        CommentAction::Note {
            id: NOTE.to_owned(),
            ranges: vec![comments::CommentRange {
                block_id: "b0".to_owned(),
                start: 32,
                end: 35,
            }],
            text: "Revisar el eco.".to_owned(),
        },
    )?;
    engine.publish_branch(WORK, BRANCH, None, &shown.revision, None)?;
    let published = engine.open_branch(WORK, BRANCH)?;
    let note = published
        .comments
        .as_deref()
        .unwrap_or_default()
        .iter()
        .find(|card| card.comment.id == NOTE)
        .ok_or("missing note")?;
    assert_eq!(note.ranges[0].block_id, "b0");

    let published_source = fs::read_to_string(&path)?;
    let outside = format!("{}\n{paragraph}", split(&published_source).front);
    fs::write(&path, outside)?;
    let reloaded = engine.open_branch(WORK, BRANCH)?;
    let note = reloaded
        .comments
        .as_deref()
        .unwrap_or_default()
        .iter()
        .find(|card| card.comment.id == NOTE)
        .ok_or("missing note")?;
    assert!(note.ranges.is_empty());
    Ok(())
}

#[test]
fn a_deleted_anchor_stays_detached_even_when_the_same_words_return() -> Test {
    let original = format!("{ORIGINAL}\n\nLa marea bajaba.");
    let (_space, engine, path, shown) = branch_with_comment(&original, " subía.")?;
    assert_eq!(offered_ranges(&shown).len(), 1);
    let changed = original.replacen("marea", "niebla", 1);
    let typing = editor_edits(&Document::parse(changed.clone()));
    let placements = vec![CommentPlacement {
        id: COMMENT_ID.to_owned(),
        ranges: vec![],
    }];
    engine.save_branch(
        WORK,
        BRANCH,
        typing,
        &shown.revision,
        false,
        Some(CommentEditState {
            placements,
            checkpoint: None,
        }),
    )?;
    assert_eq!(fs::read_to_string(&path)?, changed);
    engine.close_work();
    assert!(offered_ranges(&engine.open_branch(WORK, BRANCH)?).is_empty());
    fs::write(path, original)?;
    assert!(offered_ranges(&engine.open_branch(WORK, BRANCH)?).is_empty());
    Ok(())
}

// ── marks-in-rich-blocks ─────────────────────────────────────────────────────────────────────────

const RICH: &str = "\n# La marea\n\nLa marea sube.\n\n- Iris sube\n- Theo baja la marea\n\n> Nora calla\n\n| Quién | Dónde |\n|---|---|\n| Iris | el faro |\n";

fn note(run: &Run, revision: &str, id: &str, block: &str, start: u32, end: u32) -> Test {
    run.engine.comment_action(
        WORK,
        PART_2,
        revision,
        CommentAction::Note {
            id: id.to_owned(),
            ranges: vec![CommentRange {
                block_id: block.to_owned(),
                start,
                end,
            }],
            text: "Una nota.".to_owned(),
        },
    )?;
    Ok(())
}

fn card<'a>(cards: &'a [CommentCard], id: &str) -> Result<&'a CommentCard, Box<dyn Error>> {
    Ok(cards
        .iter()
        .find(|card| card.comment.id == id)
        .ok_or("missing comment")?)
}

const IN_HEADING: &str = "11111111-aaaa-4bbb-8ccc-000000000001";
const IN_LIST: &str = "11111111-aaaa-4bbb-8ccc-000000000002";
const IN_QUOTE: &str = "11111111-aaaa-4bbb-8ccc-000000000003";
const IN_TABLE: &str = "11111111-aaaa-4bbb-8ccc-000000000004";

/// marks-in-rich-blocks: a comment stands on words in a heading, a list item, a quote and a table cell,
/// is still there when the part is read again, and follows the words when text is added above them.
#[test]
fn a_comment_stands_on_words_in_a_heading_a_list_a_quote_and_a_table() -> Test {
    let (run, shown) = with_prose(RICH)?;
    let blocks = ids(&shown);
    for (id, block, start, end) in [
        (IN_HEADING, 0, 3, 8),
        (IN_LIST, 2, 15, 28),
        (IN_QUOTE, 3, 0, 4),
        (IN_TABLE, 4, 20, 24),
    ] {
        note(&run, &shown.revision, id, &blocks[block], start, end)?;
    }
    let reopened = run.engine.open_branch(WORK, PART_2)?;
    let cards = reopened.comments.unwrap_or_default();
    for (id, quote, block, start) in [
        (IN_HEADING, "marea", 0, 3),
        (IN_LIST, "baja la marea", 2, 15),
        (IN_QUOTE, "Nora", 3, 0),
        (IN_TABLE, "faro", 4, 20),
    ] {
        let shown = card(&cards, id)?;
        assert_eq!(shown.comment.quote, quote);
        assert_eq!(shown.ranges.len(), 1, "{id} is anchored");
        assert_eq!(shown.ranges[0].block_id, blocks[block]);
        assert_eq!(shown.ranges[0].start, start);
    }
    // Text added above, outside Vivarium: every comment follows its words and none is copied.
    let source = fs::read_to_string(part_path(&run))?;
    fs::write(
        part_path(&run),
        source.replacen("\n# La marea", "\nAntes de todo.\n\n# La marea", 1),
    )?;
    let moved = run.engine.open_branch(WORK, PART_2)?;
    let cards = moved.comments.unwrap_or_default();
    assert_eq!(cards.len(), 4);
    assert!(cards.iter().all(|card| card.ranges.len() == 1), "{cards:?}");
    Ok(())
}

/// marks-in-rich-blocks: the placement a comment was saved with before headings, lists, quotes and
/// tables were part of what a comment stands on is carried to the same words, not read as other words.
#[test]
fn a_placement_saved_before_rich_words_counted_keeps_its_words() -> Test {
    let (run, shown) = with_prose("\n# La marea\n\nLa marea sube.\n")?;
    let paragraph = ids(&shown)[1].clone();
    let source = fs::read_to_string(part_path(&run))?;
    let revision = comments::prose_revision(Document::parse(source).body());
    let work = Directory::open(&run.space.path().join(WORK))?;
    // The old prose held a barrier for the heading: "\0", a break, then "La marea sube.".
    review::leaves(&work, &part_path(&run))?
        .save(
            &mut Store::default(),
            &serde_json::json!({
                "version": 1,
                "comments": [{
                    "id": "735bf8e1-f71f-4f20-917a-abac5059a4e7", "author": "ai", "label": "voz",
                    "quote": "marea", "prefix": "La ", "suffix": " sube.",
                    "rationale": "Mira esta palabra.", "proposal": "niebla",
                    "status": "open", "reason": null, "createdAt": "2026-12-09T12:00:00Z", "thread": []
                }],
                "initial_anchors": {
                    "735bf8e1-f71f-4f20-917a-abac5059a4e7": {
                        "prefix": "La ", "suffix": " sube.", "revision": revision,
                        "range": {"start": 6, "end": 11}, "unique": false
                    }
                }
            }),
        )
        .map_err(EngineError::from)?;
    let cards = cards(&run)?;
    assert_eq!(cards.len(), 1);
    assert_eq!(cards[0].ranges.len(), 1);
    assert_eq!(
        cards[0].ranges[0].block_id, paragraph,
        "the paragraph's words, not the heading's"
    );
    assert_eq!((cards[0].ranges[0].start, cards[0].ranges[0].end), (3, 8));
    Ok(())
}

/// Leaves beside the part the note on «una vez» and its place, as 0.4.0 wrote them over its three blocks.
fn leave_the_note_of_0_4_0(run: &Run, id: &str, revision: &str) -> Test {
    let (prefix, suffix) = ("\n\nLena cruza la plaza ", " más y mira el reloj.");
    let comment = serde_json::json!({
        "id": id, "author": "author", "label": "gusto", "root": null, "quote": "una vez",
        "prefix": prefix, "suffix": suffix, "rationale": "Revisar.", "proposal": null,
        "status": "open", "reason": null, "createdAt": "2026-12-12T12:00:00Z", "thread": []
    });
    let place = serde_json::json!({
        "prefix": prefix, "suffix": suffix, "revision": revision,
        "range": {"start": 26, "end": 33}, "unique": true
    });
    let work = Directory::open(&run.space.path().join(WORK))?;
    review::leaves(&work, &part_path(run))?
        .save(
            &mut Store::default(),
            &serde_json::json!({"version": 1, "comments": [comment]}),
        )
        .map_err(EngineError::from)?;
    review::tracking(&work, &part_path(run))?
        .save(
            &mut Store::default(),
            &serde_json::json!({"anchors": {id: place}, "pending": null}),
        )
        .map_err(EngineError::from)?;
    Ok(())
}

/// A note of 0.4.0, which read this text cut otherwise: the range it kept ends inside a letter of the text as it is
/// read now. The part still opens, with the note on its words.
#[test]
fn a_note_kept_over_another_cut_that_ends_inside_a_letter_lets_the_part_open() -> Test {
    const NOTE: &str = "735bf8e1-f71f-4f20-917a-abac5059a4e7";
    const PROSE: &str = "\n- Escena del faro.\n\n  - Nora no sabe nada.\n\nLena cruza la plaza una vez más y mira el reloj.\n";
    let run = opened()?;
    let source = format!("{FRONT}{PROSE}");
    fs::write(part_path(&run), &source)?;
    let revision = comments::prose_revision(Document::parse(source).body());
    leave_the_note_of_0_4_0(&run, NOTE, &revision)?;

    let shown = run.engine.open_branch(WORK, PART_2)?;

    let cards = shown.comments.unwrap_or_default();
    let ranges = &card(&cards, NOTE)?.ranges;
    assert_eq!(ranges.len(), 1, "{ranges:?}");
    let block = shown.blocks.last().ok_or("no block")?.id();
    assert_eq!(ranges[0].block_id, block);
    assert_eq!((ranges[0].start, ranges[0].end), (20, 27));
    Ok(())
}

/// marks-in-rich-blocks: the norm check marks slips in a heading, a list and a table on the lines the
/// editor shows, and fixing them changes only those words in the file.
#[test]
fn the_norm_check_and_its_fix_reach_headings_lists_and_tables() -> Test {
    let prose = "\n# El faro...\n\nLa luz.\n\n- Iris dijo  hola\n- Theo \"calla\"\n\n| Quién | Dónde |\n|---|---|\n| Iris | el  faro |\n";
    let (run, shown) = with_prose(prose)?;
    let report = run.engine.check_norm(WORK, PART_2)?;
    let blocks = ids(&shown);
    assert_eq!(report.slips.len(), 4, "{:?}", report.slips);
    assert!(report.slips.iter().all(|slip| slip.block_id != blocks[1]));
    let heading = &report.slips[0];
    assert_eq!(
        (
            heading.block_id.as_str(),
            heading.mark_start,
            heading.mark_end
        ),
        (blocks[0].as_str(), 7, 10)
    );
    run.engine
        .fix_norm(WORK, PART_2, &report.revision, None, None)?;
    let fixed = fs::read_to_string(part_path(&run))?;
    assert_eq!(
        fixed,
        format!(
            "{FRONT}{}",
            prose
                .replace("El faro...", "El faro…")
                .replace("dijo  hola", "dijo hola")
                .replace("\"calla\"", "«calla»")
                .replace("el  faro", "el faro")
        )
    );
    assert!(run.engine.check_norm(WORK, PART_2)?.slips.is_empty());
    Ok(())
}
