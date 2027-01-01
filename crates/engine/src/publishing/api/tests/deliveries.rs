//! Entregas, the decision's actions and what is noted when a published part is redone, driven
//! through the engine over the Tidewater fixture.

use std::fs;
use std::path::Path;

use crate::base::error::EngineError;
use crate::engine::{Engine, Services};
use crate::language;
use crate::notebook::decisions::DecisionMark;
use crate::notebook::{NotebookEdit, NotebookEntry};
use crate::publishing::deliveries::{DeliveryChange, DeliveryMove};
use crate::publishing::publication::PublicationChange;
use crate::roots::api::tests::relation_scenes::{PART_1, PART_2, Test, WORK, tidewater};
use crate::text::payload::{Block, BlockEdit, Run};
use crate::tree::payload::BranchStatus;
use crate::writing::api::tests::support::answered;

const FIRST: &str = "La vigía bajó al muelle.\n\nNora la esperaba.\n";

/// The fixture with both parts as drafts.
fn drafts() -> Result<(tempfile::TempDir, Engine), Box<dyn std::error::Error>> {
    let (space, engine) = tidewater(FIRST, FIRST)?;
    for part in [PART_1, PART_2] {
        let text =
            format!("---\ntype: Branch\nx-vivarium-level: part\nstatus: draft\n---\n\n{FIRST}");
        fs::write(space.path().join(WORK).join(part), text)?;
    }
    Ok((space, engine))
}

fn source(space: &Path, id: &str) -> Result<String, std::io::Error> {
    fs::read_to_string(space.join(WORK).join(id))
}

fn moved(part: &str, day: Option<&str>) -> DeliveryMove {
    DeliveryMove {
        branch_id: part.to_owned(),
        change: DeliveryChange::Day {
            day: day.map(str::to_owned),
        },
    }
}

fn status_of(engine: &Engine, part: &str) -> Result<BranchStatus, EngineError> {
    let parts = engine.deliveries(WORK)?.parts;
    parts
        .iter()
        .find(|delivery| delivery.branch_id == part)
        .map(|delivery| delivery.status)
        .ok_or_else(|| EngineError::NotFound(part.to_owned()))
}

/// Saves the open part with its first paragraph reading `text`.
fn redo(
    engine: &Engine,
    part: &str,
    text: &str,
) -> Result<Option<BranchStatus>, Box<dyn std::error::Error>> {
    let view = engine.open_branch(WORK, part)?;
    let edits: Vec<BlockEdit> = view
        .blocks
        .into_iter()
        .enumerate()
        .map(|(at, block)| match block {
            Block::Paragraph { id, .. } if at == 0 => BlockEdit::Paragraph {
                id: Some(id),
                runs: vec![Run {
                    text: text.to_owned(),
                    bold: false,
                    italic: false,
                    strike: false,
                    code: false,
                    link: None,
                }],
            },
            other => other.unchanged_edit(),
        })
        .collect();
    let receipt = engine.save_branch(WORK, part, edits, &view.revision, false, None)?;
    Ok(receipt.status)
}

fn revisions(engine: &Engine) -> Result<Vec<NotebookEntry>, EngineError> {
    Ok(engine
        .notebook(WORK)?
        .sections
        .into_iter()
        .filter(|section| section.kind == "revision")
        .flat_map(|section| section.entries)
        .collect())
}

#[test]
fn e73_a_day_moves_in_front_matter_alone_and_taking_it_back_puts_the_bytes_back() -> Test {
    let (space, engine) = drafts()?;
    let held = [source(space.path(), PART_1)?, source(space.path(), PART_2)?];

    let undo = engine.change_deliveries(
        WORK,
        &[
            moved(PART_1, Some("2026-12-22")),
            moved(PART_2, Some("2026-12-23")),
        ],
    )?;

    let now = source(space.path(), PART_1)?;
    assert!(now.contains("2026-12-22") && now.ends_with(FIRST), "{now}");
    engine.take_back(WORK, undo.undo.as_deref().unwrap_or_default())?;
    assert_eq!(
        [source(space.path(), PART_1)?, source(space.path(), PART_2)?],
        held
    );
    Ok(())
}

/// A card of a conversation keeps its token on disk, and «Deshacer» stays on it while the app runs.
#[test]
fn e73_what_takes_a_change_back_takes_nothing_else_back_once_the_space_is_opened_again() -> Test {
    let (space, engine) = drafts()?;
    let old = engine.change_deliveries(WORK, &[moved(PART_1, Some("2026-12-22"))])?;
    engine.open_space(space.path());
    engine.change_deliveries(WORK, &[moved(PART_1, Some("2026-12-23"))])?;
    let kept = source(space.path(), PART_1)?;

    let refused = engine.take_back(WORK, old.undo.as_deref().unwrap_or_default());

    assert!(
        matches!(refused, Err(EngineError::NotFound(_))),
        "{refused:?}"
    );
    assert_eq!(source(space.path(), PART_1)?, kept);
    Ok(())
}

#[test]
fn e73_nothing_is_taken_back_over_a_file_that_changed_since() -> Test {
    let (space, engine) = drafts()?;
    let undo = engine.change_deliveries(WORK, &[moved(PART_1, Some("2026-12-22"))])?;
    let outside = format!("{}\nMás.\n", source(space.path(), PART_1)?);
    fs::write(space.path().join(WORK).join(PART_1), &outside)?;

    let refused = engine.take_back(WORK, undo.undo.as_deref().unwrap_or_default());

    assert!(matches!(refused, Err(EngineError::ExternalEditConflict)));
    assert_eq!(source(space.path(), PART_1)?, outside);
    Ok(())
}

#[test]
fn e73_the_open_part_keeps_taking_saves_after_its_day_moves() -> Test {
    let (space, engine) = drafts()?;
    engine.open_branch(WORK, PART_1)?;

    engine.change_deliveries(WORK, &[moved(PART_1, Some("2026-12-22"))])?;
    redo(&engine, PART_1, "La vigía esperó.")?;

    let now = source(space.path(), PART_1)?;
    assert!(
        now.contains("2026-12-22") && now.contains("La vigía esperó."),
        "{now}"
    );
    Ok(())
}

#[test]
fn a_published_part_does_not_move() -> Test {
    let (space, engine) = drafts()?;
    let publish = DeliveryMove {
        branch_id: PART_1.to_owned(),
        change: DeliveryChange::Publish {
            day: "2026-12-11".to_owned(),
            link: Some("https://example.com/1".to_owned()),
        },
    };
    engine.change_deliveries(WORK, &[publish])?;
    let held = source(space.path(), PART_1)?;

    let refused = engine.change_deliveries(WORK, &[moved(PART_1, Some("2026-12-22"))]);

    assert!(refused.is_err());
    assert!(held.contains("https://example.com/1"), "{held}");
    assert_eq!(source(space.path(), PART_1)?, held);
    Ok(())
}

const CABO: &str = "roots/details/cabo.md";

/// A draft root born from the first part, with a footnoted fact of each part that is still a draft.
fn with_cape(space: &Path) -> Result<String, std::io::Error> {
    let text = format!(
        "---\ntype: Detail\ntitle: El cabo\nstatus: draft\nsources:\n  - resource: ../../{PART_1}\n---\n\nUn cabo.[^1]\n\nY un nudo.[^2]\n\n[^1]: [Primera](../../{PART_1}), borrador\n[^2]: [Segunda](../../{PART_2}), borrador\n"
    );
    fs::create_dir_all(space.join(WORK).join("roots/details"))?;
    fs::write(space.join(WORK).join(CABO), &text)?;
    Ok(text)
}

fn published(part: &str) -> DeliveryMove {
    DeliveryMove {
        branch_id: part.to_owned(),
        change: DeliveryChange::Publish {
            day: "2026-12-11".to_owned(),
            link: None,
        },
    }
}

#[test]
fn e47_publishing_from_entregas_turns_the_facts_firm_and_taking_it_back_makes_them_drafts() -> Test
{
    let (space, engine) = drafts()?;
    let held = with_cape(space.path())?;

    let undo = engine.change_deliveries(WORK, &[published(PART_1), published(PART_2)])?;

    let firm = source(space.path(), CABO)?;
    assert!(!firm.contains("borrador"), "{firm}");
    assert!(firm.contains("status: stable"), "{firm}");
    engine.take_back(WORK, undo.undo.as_deref().unwrap_or_default())?;
    assert_eq!(source(space.path(), CABO)?, held);
    assert!(source(space.path(), PART_1)?.contains("status: draft"));
    Ok(())
}

#[test]
fn a_part_published_from_its_dialog_no_longer_says_it_was_reopened() -> Test {
    let (space, engine) = drafts()?;
    approved_and_unlocked(&engine)?;
    redo(&engine, PART_1, "La vigía bajó al faro.")?;
    let view = engine.open_branch(WORK, PART_1)?;

    engine.publish_branch(WORK, PART_1, None, &view.revision, None)?;

    let now = source(space.path(), PART_1)?;
    assert!(!now.contains("x-vivarium-reopened"), "{now}");
    Ok(())
}

/// A part written by hand may say no state: the library takes it for a draft, and so does every screen.
#[test]
fn a_part_that_says_no_state_is_a_draft_in_entregas_and_on_the_calendar() -> Test {
    let (space, engine) = drafts()?;
    let bare = format!(
        "---\ntype: Branch\nx-vivarium-level: part\nx-vivarium-planned: 2026-12-22\n---\n\n{FIRST}"
    );
    fs::write(space.path().join(WORK).join(PART_1), bare)?;

    assert_eq!(status_of(&engine, PART_1)?, BranchStatus::Draft);
    let calendar = engine.work_calendar(WORK)?;
    let entry = calendar
        .entries
        .iter()
        .find(|entry| entry.branch_id == PART_1);
    assert_eq!(
        entry.map(|entry| (entry.status, entry.date.as_deref())),
        Some((BranchStatus::Draft, Some("2026-12-22")))
    );
    Ok(())
}

/// macOS may take its time over the clipboard: no save waits for it, from either way of copying.
#[test]
fn the_engine_answers_while_the_clipboard_is_being_written() -> Test {
    let (_space, engine) = drafts()?;
    let view = engine.open_branch(WORK, PART_1)?;
    let writing = || {
        let other = engine.clone();
        move |_: &str, _: &str| {
            answered(move || other.still_typing())
                .map_err(|error| EngineError::Invalid(error.to_string()))
        }
    };

    let open = engine.copy_for_publishing(WORK, PART_1, &view.revision, writing())?;
    let by_name = engine.copy_part(WORK, PART_2, writing())?;

    assert!(open.recorded && by_name.recorded);
    Ok(())
}

#[test]
fn an_approved_part_that_is_touched_goes_back_to_draft_and_says_so() -> Test {
    let (_space, engine) = drafts()?;
    approved_and_unlocked(&engine)?;

    let status = redo(&engine, PART_1, "La vigía esperó.")?;

    assert_eq!(status, Some(BranchStatus::Draft));
    assert!(engine.open_branch(WORK, PART_1)?.reopened);
    assert_eq!(status_of(&engine, PART_1)?, BranchStatus::Draft);
    assert!(
        engine
            .deliveries(WORK)?
            .parts
            .iter()
            .any(|part| part.reopened)
    );
    Ok(())
}

/// Part 1 approved, open and unlocked.
fn approved_and_unlocked(engine: &Engine) -> Test {
    approve(engine)?;
    engine.open_branch(WORK, PART_1)?;
    engine.unlock_branch(WORK, PART_1)?;
    Ok(())
}

fn approve(engine: &Engine) -> Test {
    engine.change_deliveries(
        WORK,
        &[DeliveryMove {
            branch_id: PART_1.to_owned(),
            change: DeliveryChange::Approve,
        }],
    )?;
    Ok(())
}

/// A checker that knows the words of part 1 and «faro», so that «bajo» is misspelt.
fn with_speller(engine: &Engine) {
    engine.hand_services(Services {
        speller: Some(Box::new(move |context, paragraphs| {
            Ok(paragraphs
                .iter()
                .map(|paragraph| {
                    let found = language::fixed_misspellings(
                        &paragraph.text,
                        "la vigía bajó al muelle faro",
                    );
                    context.result(paragraph, found)
                })
                .collect())
        })),
        ..Services::default()
    });
}

#[test]
fn e84_putting_a_misspelt_word_right_leaves_the_part_approved() -> Test {
    let (space, engine) = drafts()?;
    with_speller(&engine);
    engine.open_branch(WORK, PART_1)?;
    redo(&engine, PART_1, "La vigía bajo al muelle.")?;
    approved_and_unlocked(&engine)?;

    assert_eq!(redo(&engine, PART_1, "La vigía bajó al muelle.")?, None);
    assert_eq!(status_of(&engine, PART_1)?, BranchStatus::Approved);

    // Another word is another text, and putting it back is the text she approved.
    let changed = redo(&engine, PART_1, "La vigía bajó al faro.")?;
    assert_eq!(changed, Some(BranchStatus::Draft));
    let back = redo(&engine, PART_1, "La vigía bajó al muelle.")?;
    assert_eq!(back, Some(BranchStatus::Approved));
    assert!(!source(space.path(), PART_1)?.contains("x-vivarium-reopened"));
    Ok(())
}

#[test]
fn e84_a_word_put_wrong_or_a_checker_that_does_not_answer_returns_the_part_to_draft() -> Test {
    let (_space, engine) = drafts()?;
    approved_and_unlocked(&engine)?;
    let unasked = redo(&engine, PART_1, "La vigía bajo al muelle.")?;
    assert_eq!(unasked, Some(BranchStatus::Draft), "no checker to ask");

    let (_space, engine) = drafts()?;
    with_speller(&engine);
    approved_and_unlocked(&engine)?;
    let wrong = redo(&engine, PART_1, "La vigía bajo al muelle.")?;
    assert_eq!(wrong, Some(BranchStatus::Draft));
    Ok(())
}

#[test]
fn e84_what_changed_since_it_was_approved_is_told_and_leaving_it_approved_locks_it() -> Test {
    let (_space, engine) = drafts()?;
    approved_and_unlocked(&engine)?;
    redo(&engine, PART_1, "La vigía bajó al faro.")?;

    let told = engine.approved_changes(WORK, PART_1)?.ok_or("no text")?;
    let words: Vec<_> = told[0].pieces.iter().map(|piece| &piece.text).collect();
    assert_eq!(told.len(), 1, "{told:?}");
    assert!(
        words.iter().any(|word| word.contains("muelle"))
            && words.iter().any(|word| word.contains("faro")),
        "{words:?}"
    );

    approve(&engine)?;
    let view = engine.open_branch(WORK, PART_1)?;
    assert_eq!(view.status, Some(BranchStatus::Approved));
    assert!(view.locked && !view.reopened);
    Ok(())
}

#[test]
fn e84_saying_it_stays_a_draft_ends_the_matter() -> Test {
    let (space, engine) = drafts()?;
    approved_and_unlocked(&engine)?;
    redo(&engine, PART_1, "La vigía bajó al faro.")?;
    let view = engine.open_branch(WORK, PART_1)?;

    engine.set_branch_state(WORK, PART_1, &PublicationChange::Draft, &view.revision)?;

    assert!(!engine.open_branch(WORK, PART_1)?.reopened);
    assert!(!source(space.path(), PART_1)?.contains("x-vivarium-reopened"));
    // It does not go back to approved by itself any more, not even with the text she approved.
    assert_eq!(redo(&engine, PART_1, "La vigía bajó al muelle.")?, None);
    assert_eq!(status_of(&engine, PART_1)?, BranchStatus::Draft);
    Ok(())
}

/// The space with part 1 published and unlocked, as the author leaves it to redo a passage.
fn published_and_unlocked() -> Result<(tempfile::TempDir, Engine), Box<dyn std::error::Error>> {
    let (space, engine) = drafts()?;
    let publish = DeliveryChange::Publish {
        day: "2026-12-11".to_owned(),
        link: None,
    };
    engine.change_deliveries(
        WORK,
        &[DeliveryMove {
            branch_id: PART_1.to_owned(),
            change: publish,
        }],
    )?;
    engine.open_branch(WORK, PART_1)?;
    engine.unlock_branch(WORK, PART_1)?;
    Ok((space, engine))
}

#[test]
fn e71_redoing_a_published_passage_is_noted_with_before_and_after() -> Test {
    let (space, engine) = published_and_unlocked()?;

    redo(&engine, PART_1, "La vigía bajó despacio.")?;
    redo(&engine, PART_1, "La vigía bajó muy despacio.")?;

    let noted = revisions(&engine)?;
    assert_eq!(noted.len(), 1, "{noted:?}");
    assert_eq!(noted[0].before.as_deref(), Some("La vigía bajó al muelle."));
    assert_eq!(
        noted[0].after.as_deref(),
        Some("La vigía bajó muy despacio.")
    );
    assert_eq!(noted[0].about.as_deref(), Some(PART_1));
    assert_eq!(noted[0].text, "");

    redo(&engine, PART_1, "La vigía bajó al muelle.")?;
    assert!(revisions(&engine)?.is_empty());
    assert!(source(space.path(), PART_1)?.ends_with(FIRST));
    Ok(())
}

#[test]
fn e55_a_decision_marked_settled_stops_asking_and_can_be_taken_back() -> Test {
    let (space, engine) = drafts()?;
    let written = engine.write_down_decision(WORK, "Nora ya no espera")?;
    let phrases = NotebookEdit {
        phrases: Some(vec!["Nora la esperaba".to_owned()]),
        ..NotebookEdit::default()
    };
    let entry = engine
        .edit_notebook_entry(WORK, &written.entry.id, &written.entry.revision, &phrases)?
        .entry;
    let held = source(space.path(), &entry.id)?;
    assert!(!engine.decision_report(WORK, &entry.id)?.places.is_empty());

    let marked = engine.mark_decision(WORK, &entry.id, &entry.revision, DecisionMark::Settled)?;

    assert!(engine.decision_report(WORK, &entry.id)?.places.is_empty());
    engine.take_back(WORK, marked.undo.undo.as_deref().unwrap_or_default())?;
    assert_eq!(source(space.path(), &entry.id)?, held);
    Ok(())
}

#[test]
fn a_change_of_the_notebook_leaves_nothing_behind_and_the_next_one_is_not_refused() -> Test {
    let (space, engine) = drafts()?;
    let first = engine.write_down_decision(WORK, "Lena vuelve en abril")?;
    engine.take_back(WORK, first.undo.undo.as_deref().unwrap_or_default())?;
    let second = engine.write_down_decision(WORK, "Lena vuelve en marzo")?;
    engine.take_back(WORK, second.undo.undo.as_deref().unwrap_or_default())?;

    assert!(source(space.path(), &second.entry.id).is_err());
    let left: Vec<_> = std::fs::read_dir(space.path().join(WORK).join("notebook/decisions"))?
        .filter_map(|file| Some(file.ok()?.file_name().to_string_lossy().into_owned()))
        .filter(|name| name.starts_with('.'))
        .collect();
    assert_eq!(left, Vec::<String>::new());
    Ok(())
}
