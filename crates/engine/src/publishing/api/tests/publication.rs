//! The publication state of a part on a real author space: one state in the part's front matter,
//! the calendar and the library read from it, approved and published text locked until the author
//! unlocks it and the unlock recorded, and the outputs written beside nothing of her prose.

use std::fs;

use crate::base::error::EngineError;
use crate::library::finder::RevealTarget;
use crate::publishing::outputs::{self, OutputFormat};
use crate::publishing::payload::PublishOutcome;
use crate::publishing::publication::PublicationChange;
use crate::store;
use crate::team::api::tests::tool_server::{PART_1, PART_2, Run, Test, WORK, started_at};
use crate::text::payload::{Block, BlockEdit};
use crate::tree::payload::{BranchStatus, NodeStatus};
use crate::writing::api::tests::support::while_a_pipe_waits;
use crate::writing::payload::BranchView;

/// The space served on the day the decisions of these tests are dated.
fn started() -> Result<Run, Box<dyn std::error::Error>> {
    started_at("2026-12-12T12:00:00Z")
}

fn part(run: &Run) -> std::path::PathBuf {
    run.space.path().join(WORK).join(PART_2)
}

fn decisions(run: &Run) -> Result<Vec<serde_json::Value>, Box<dyn std::error::Error>> {
    let log = fs::read_to_string(
        run.space
            .path()
            .join(WORK)
            .join(".vivarium/decisions.jsonl"),
    )
    .unwrap_or_default();
    Ok(log
        .lines()
        .map(serde_json::from_str)
        .collect::<Result<_, _>>()?)
}

/// What the editor holds for the part, with a word added to the first paragraph.
fn edit_first_paragraph(view: &BranchView) -> Vec<BlockEdit> {
    let mut changed = false;
    view.blocks
        .iter()
        .map(|block| match block {
            Block::Paragraph { id, runs } => {
                let mut runs = runs.clone();
                if !changed {
                    changed = true;
                    if let Some(run) = runs.first_mut() {
                        run.text.push_str(" Ya.");
                    }
                }
                BlockEdit::Paragraph {
                    id: Some(id.clone()),
                    runs,
                }
            }
            other => other.clone().unchanged_edit(),
        })
        .collect()
}

#[test]
fn a_part_goes_from_draft_to_approved_to_scheduled_and_every_view_reads_it() -> Test {
    let run = started()?;
    let before = fs::read_to_string(part(&run))?;
    let view = run.engine.open_branch(WORK, PART_2)?;
    assert_eq!(view.status, Some(BranchStatus::Draft));
    assert!(!view.locked);

    let approved =
        run.engine
            .set_branch_state(WORK, PART_2, &PublicationChange::Approved, &view.revision)?;
    assert_eq!(approved.status, BranchStatus::Approved);
    assert!(approved.locked);
    let after = fs::read_to_string(part(&run))?;
    assert_eq!(after.replace("status: approved", "status: draft"), before);

    let scheduled = run.engine.set_branch_state(
        WORK,
        PART_2,
        &PublicationChange::Scheduled {
            day: "2026-12-19".to_owned(),
        },
        &approved.revision,
    )?;
    assert_eq!(scheduled.status, BranchStatus::Scheduled);
    assert_eq!(scheduled.planned.as_deref(), Some("2026-12-19"));
    let source = fs::read_to_string(part(&run))?;
    assert!(source.contains("status: scheduled") && source.contains("x-vivarium-planned"));
    Ok(())
}

#[test]
fn the_calendar_and_the_navigator_read_the_scheduled_state_from_the_front_matter() -> Test {
    let run = started()?;
    let view = run.engine.open_branch(WORK, PART_2)?;
    let day = PublicationChange::Scheduled {
        day: "2026-12-19".to_owned(),
    };
    run.engine
        .set_branch_state(WORK, PART_2, &day, &view.revision)?;
    let calendar = run.engine.work_calendar(WORK)?;
    let entry = calendar
        .entries
        .iter()
        .find(|entry| entry.branch_id == PART_2)
        .ok_or("part 2 is on the calendar")?;
    assert_eq!(entry.status, BranchStatus::Scheduled);
    assert_eq!(entry.date.as_deref(), Some("2026-12-19"));
    // Part 1 is published and dated by its own front matter; the draft part is not there.
    let tree = run.engine.open_work(WORK)?;
    let node = tree
        .nodes
        .iter()
        .find(|node| node.id == PART_2)
        .ok_or("the navigator lists part 2")?;
    assert_eq!(node.status, Some(NodeStatus::Scheduled));
    assert_eq!(node.planned.as_deref(), Some("2026-12-19"));
    Ok(())
}

#[test]
fn a_draft_with_a_day_it_is_due_is_on_the_calendar_and_stays_a_draft() -> Test {
    let run = started()?;
    let path = part(&run);
    let source = fs::read_to_string(&path)?;
    let due = source.replacen(
        "status: draft",
        "status: draft\nx-vivarium-planned: 2026-12-20",
        1,
    );
    fs::write(&path, due)?;
    let calendar = run.engine.work_calendar(WORK)?;
    let entry = calendar
        .entries
        .iter()
        .find(|entry| entry.branch_id == PART_2)
        .ok_or("the draft is on the calendar")?;
    assert_eq!(entry.status, BranchStatus::Draft);
    assert_eq!(entry.date.as_deref(), Some("2026-12-20"));
    Ok(())
}

#[test]
fn a_scheduled_part_whose_day_is_cleared_is_approved_again() -> Test {
    let run = started()?;
    let view = run.engine.open_branch(WORK, PART_2)?;
    let scheduled = run.engine.set_branch_state(
        WORK,
        PART_2,
        &PublicationChange::Scheduled {
            day: "2026-12-19".to_owned(),
        },
        &view.revision,
    )?;
    let cleared = run
        .engine
        .set_branch_planned(WORK, PART_2, None, &scheduled.revision)?;
    assert!(cleared.planned.is_none());
    let source = fs::read_to_string(part(&run))?;
    assert!(source.contains("status: approved"), "{source}");
    assert!(!source.contains("x-vivarium-planned"));
    Ok(())
}

#[test]
fn a_published_part_keeps_its_state_and_a_wrong_day_writes_nothing() -> Test {
    let run = started()?;
    let published = run.engine.open_branch(WORK, PART_1)?;
    let refused = run.engine.set_branch_state(
        WORK,
        PART_1,
        &PublicationChange::Approved,
        &published.revision,
    );
    assert!(matches!(refused, Err(EngineError::Invalid(_))));
    let view = run.engine.open_branch(WORK, PART_2)?;
    let before = fs::read(part(&run))?;
    let wrong = run.engine.set_branch_state(
        WORK,
        PART_2,
        &PublicationChange::Scheduled {
            day: "2026-13-40".to_owned(),
        },
        &view.revision,
    );
    assert!(matches!(wrong, Err(EngineError::Invalid(_))));
    assert_eq!(fs::read(part(&run))?, before);
    Ok(())
}

#[test]
fn approved_text_is_locked_until_it_is_unlocked_and_the_unlock_is_recorded() -> Test {
    let run = started()?;
    let view = run.engine.open_branch(WORK, PART_2)?;
    let approved =
        run.engine
            .set_branch_state(WORK, PART_2, &PublicationChange::Approved, &view.revision)?;
    let locked_view = run.engine.open_branch(WORK, PART_2)?;
    assert!(locked_view.locked);
    let bytes = fs::read(part(&run))?;
    let edits = edit_first_paragraph(&locked_view);
    let refused =
        run.engine
            .save_branch(WORK, PART_2, edits.clone(), &approved.revision, false, None);
    assert!(matches!(refused, Err(EngineError::Locked)), "{refused:?}");
    assert_eq!(fs::read(part(&run))?, bytes, "nothing was written");
    assert!(decisions(&run)?.iter().all(|line| line["kind"] != "unlock"));
    Ok(())
}

#[test]
fn unlocking_writes_the_entry_first_and_lets_the_words_in_until_the_author_leaves() -> Test {
    let run = started()?;
    let view = run.engine.open_branch(WORK, PART_2)?;
    let approved =
        run.engine
            .set_branch_state(WORK, PART_2, &PublicationChange::Approved, &view.revision)?;
    let edits = edit_first_paragraph(&run.engine.open_branch(WORK, PART_2)?);
    let unlocked = run.engine.unlock_branch(WORK, PART_2)?;
    assert!(unlocked.recorded);
    let log = decisions(&run)?;
    let entry = log
        .iter()
        .find(|line| line["kind"] == "unlock")
        .ok_or("the unlock is in the decision log")?;
    assert_eq!(entry["state"], "approved");
    assert_eq!(entry["date"], "2026-12-12");
    assert_eq!(entry["branch"], PART_2);
    run.engine
        .save_branch(WORK, PART_2, edits, &approved.revision, false, None)?;
    let source = fs::read_to_string(part(&run))?;
    // P16, board EntregasEstados («La cambiaste después de aprobarla»): an approved part that is changed is a draft
    // again, and says so in its own front matter.
    assert!(source.contains("status: draft"), "{source}");
    assert!(source.contains("x-vivarium-reopened:"), "{source}");
    Ok(())
}

#[test]
fn the_lock_comes_back_when_the_author_leaves_the_part_and_opens_it_again() -> Test {
    let run = started()?;
    let view = run.engine.open_branch(WORK, PART_2)?;
    run.engine
        .set_branch_state(WORK, PART_2, &PublicationChange::Approved, &view.revision)?;
    run.engine.unlock_branch(WORK, PART_2)?;
    assert!(
        !run.engine.open_branch(WORK, PART_2)?.locked,
        "same opening"
    );
    run.engine.open_branch(WORK, PART_1)?;
    assert!(run.engine.open_branch(WORK, PART_2)?.locked);
    Ok(())
}

#[test]
fn published_text_is_locked_too_and_marking_a_part_published_dates_it() -> Test {
    let run = started()?;
    let view = run.engine.open_branch(WORK, PART_1)?;
    assert!(view.locked);
    assert_eq!(view.status, Some(BranchStatus::Published));
    let draft = run.engine.open_branch(WORK, PART_2)?;
    let approved =
        run.engine
            .set_branch_state(WORK, PART_2, &PublicationChange::Approved, &draft.revision)?;
    let receipt = run
        .engine
        .publish_branch(WORK, PART_2, None, &approved.revision, None)?;
    assert_eq!(receipt.outcome, PublishOutcome::Marked);
    let source = fs::read_to_string(part(&run))?;
    assert!(
        source.contains("status: stable") && source.contains("x-vivarium-published: 2026-12-12")
    );
    let calendar = run.engine.work_calendar(WORK)?;
    let entry = calendar
        .entries
        .iter()
        .find(|entry| entry.branch_id == PART_2)
        .ok_or("part 2 stays on the calendar")?;
    assert_eq!(entry.status, BranchStatus::Published);
    assert_eq!(entry.date.as_deref(), Some("2026-12-12"));
    Ok(())
}

#[test]
fn a_level_changed_outside_while_the_dialog_is_open_stops_the_mark() -> Test {
    let run = started()?;
    let draft = run.engine.open_branch(WORK, PART_2)?;
    let approved =
        run.engine
            .set_branch_state(WORK, PART_2, &PublicationChange::Approved, &draft.revision)?;
    // Another program turns the part into a chapter, which is not what a mark is written on.
    let source = fs::read_to_string(part(&run))?;
    assert!(source.contains("x-vivarium-level: part"));
    let changed = source.replace("x-vivarium-level: part", "x-vivarium-level: chapter");
    fs::write(part(&run), &changed)?;

    let refused = run
        .engine
        .publish_branch(WORK, PART_2, None, &approved.revision, None);

    assert!(matches!(refused, Err(EngineError::ExternalEditConflict)));
    assert_eq!(fs::read_to_string(part(&run))?, changed);
    Ok(())
}

#[test]
fn ids_and_folders_that_escape_are_refused() -> Test {
    let run = started()?;
    let view = run.engine.open_branch(WORK, PART_2)?;
    let outside = tempfile::tempdir()?;
    run.engine.choose_outputs_folder(WORK, outside.path())?;
    for id in ["../x.md", "/etc/passwd", "branches/../../x.md"] {
        assert!(
            run.engine.write_outputs(WORK, id, &view.revision).is_err(),
            "{id}"
        );
        assert!(run.engine.unlock_branch(WORK, id).is_err(), "{id}");
        assert!(
            run.engine
                .set_branch_state(WORK, id, &PublicationChange::Approved, &view.revision)
                .is_err(),
            "{id}"
        );
    }
    assert!(outputs::stem("branches/../x.md").is_err());
    assert!(outputs::stem("/abs/x.md").is_err());
    assert!(
        run.engine
            .choose_outputs_folder(WORK, std::path::Path::new("relative/dir"))
            .is_err()
    );
    assert!(run.engine.work_calendar("../x").is_err());
    assert_eq!(fs::read_dir(outside.path())?.count(), 0);
    Ok(())
}

#[test]
fn the_outputs_go_to_the_chosen_folder_and_never_inside_the_prose() -> Test {
    let run = started()?;
    let view = run.engine.open_branch(WORK, PART_2)?;
    let nothing = run.engine.write_outputs(WORK, PART_2, &view.revision)?;
    assert!(nothing.folder.is_none() && nothing.files.is_empty());

    let inside = run.space.path().join(WORK).join("branches");
    let refused = run.engine.choose_outputs_folder(WORK, &inside);
    assert!(matches!(refused, Err(EngineError::Invalid(_))));

    Ok(())
}

#[test]
fn the_outputs_are_written_to_the_chosen_folder_and_replaced_by_the_next_run() -> Test {
    let run = started()?;
    let view = run.engine.open_branch(WORK, PART_2)?;
    let outside = tempfile::tempdir()?;
    run.engine.choose_outputs_folder(WORK, outside.path())?;
    let before = store::hash(&fs::read(part(&run))?);
    let receipt = run.engine.write_outputs(WORK, PART_2, &view.revision)?;
    assert_eq!(receipt.files.len(), 2);
    let html = fs::read_to_string(outside.path().join(&receipt.files[0]))?;
    assert!(html.contains("<p>"));
    assert!(!html.contains("status:"));
    let pdf = fs::read(outside.path().join(&receipt.files[1]))?;
    assert!(pdf.starts_with(b"%PDF-1.4"));
    assert_eq!(store::hash(&fs::read(part(&run))?), before);
    Ok(())
}

/// Writing the two files takes as long as the pictures and the disk do: a save is taken meanwhile.
#[test]
fn a_save_is_taken_while_the_outputs_are_being_written() -> Test {
    let run = started()?;
    let view = run.engine.open_branch(WORK, PART_2)?;
    let outside = tempfile::tempdir()?;
    run.engine.choose_outputs_folder(WORK, outside.path())?;
    // A pipe by the name of the HTML: what is there is read before it is replaced.
    let pipe = outside
        .path()
        .join("ep3-harvest-festival-ch-05-iris-part-2.html");
    let (exporting, revision) = (run.engine.clone(), view.revision.clone());
    let (saving, edits) = (run.engine.clone(), edit_first_paragraph(&view));
    let (receipt, saved) = while_a_pipe_waits(
        &pipe,
        move || exporting.write_outputs(WORK, PART_2, &revision),
        move || saving.save_branch(WORK, PART_2, edits, &view.revision, false, None),
    )?;

    saved?;
    let receipt = receipt?;
    assert_eq!(receipt.failed, [OutputFormat::Html]);
    assert_eq!(receipt.files.len(), 1);
    assert!(receipt.recorded);
    Ok(())
}

#[test]
fn a_file_the_author_keeps_by_the_name_of_an_output_is_not_replaced() -> Test {
    let run = started()?;
    let view = run.engine.open_branch(WORK, PART_2)?;
    let outside = tempfile::tempdir()?;
    run.engine.choose_outputs_folder(WORK, outside.path())?;
    let first = run.engine.write_outputs(WORK, PART_2, &view.revision)?;
    let mine = outside.path().join(&first.files[0]);
    let other = outside.path().join(&first.files[1]);
    fs::write(&mine, "my own notes, not an output")?;
    fs::remove_file(&other)?;
    // E112: the one that fails is said, and the other stays saved.
    let receipt = run.engine.write_outputs(WORK, PART_2, &view.revision)?;
    assert_eq!(receipt.failed, [OutputFormat::Html]);
    assert_eq!(receipt.files, [first.files[1].clone()]);
    assert_eq!(fs::read_to_string(&mine)?, "my own notes, not an output");
    assert!(other.is_file());
    Ok(())
}

#[test]
fn with_both_names_taken_nothing_is_saved_or_recorded() -> Test {
    let run = started()?;
    let view = run.engine.open_branch(WORK, PART_2)?;
    let outside = tempfile::tempdir()?;
    run.engine.choose_outputs_folder(WORK, outside.path())?;
    for extension in ["html", "pdf"] {
        let name = format!("ep3-harvest-festival-ch-05-iris-part-2.{extension}");
        fs::write(outside.path().join(name), "mine")?;
    }
    let neither = run.engine.write_outputs(WORK, PART_2, &view.revision)?;
    assert!(neither.files.is_empty() && !neither.recorded);
    assert_eq!(neither.failed.len(), 2);
    let shown = run.engine.reveal_path(&RevealTarget::Outputs {
        work_id: WORK.into(),
        branch_id: PART_2.into(),
    })?;
    assert!(shown.ends_with("ep3-harvest-festival-ch-05-iris-part-2.html"));
    Ok(())
}

#[test]
fn a_second_run_replaces_the_files_the_first_left_and_is_recorded_again() -> Test {
    let run = started()?;
    let view = run.engine.open_branch(WORK, PART_2)?;
    let outside = tempfile::tempdir()?;
    run.engine.choose_outputs_folder(WORK, outside.path())?;
    let first = run.engine.write_outputs(WORK, PART_2, &view.revision)?;
    let again = run.engine.write_outputs(WORK, PART_2, &view.revision)?;
    assert_eq!(again.files, first.files);
    assert_eq!(fs::read_dir(outside.path())?.count(), 2);
    let log = decisions(&run)?;
    assert_eq!(
        log.iter().filter(|line| line["kind"] == "outputs").count(),
        2
    );
    Ok(())
}

/// The part shows each picture, marked to go out.
fn show_told_pictures(file: &std::path::Path) -> Test {
    use crate::publishing::outputs::pictures::tests::{told_files, written_into};
    let assets = file.with_extension("assets");
    fs::create_dir_all(&assets)?;
    let files = told_files()?;
    written_into(&assets, &files)?;
    let name = assets
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or_default();
    let mut source = fs::read_to_string(file)?;
    for (picture, _) in files {
        source.push_str(&format!(
            "\n<!-- vivarium: goes-out -->\n![Nora]({name}/{picture})\n"
        ));
    }
    Ok(fs::write(file, source)?)
}

/// The HTML and the PDF of the part show the pictures and none of what they say.
fn says_nothing_of_itself(folder: &std::path::Path, files: &[String]) -> Test {
    use crate::publishing::outputs::pictures::tests::{SECRET, holds};
    let [html, pdf] = files else {
        return Err("two files".into());
    };
    let (html, pdf) = (fs::read(folder.join(html))?, fs::read(folder.join(pdf))?);
    assert!(!holds(&html, SECRET) && !holds(&pdf, SECRET));
    assert!(holds(&html, "data:image/gif;base64,") && holds(&pdf, "/Subtype /Image"));
    Ok(())
}

#[test]
fn e156_a_parts_own_outputs_hold_nothing_a_picture_says_of_itself() -> Test {
    let run = started()?;
    show_told_pictures(&part(&run))?;
    let view = run.engine.open_branch(WORK, PART_2)?;
    let outside = tempfile::tempdir()?;
    run.engine.choose_outputs_folder(WORK, outside.path())?;
    let receipt = run.engine.write_outputs(WORK, PART_2, &view.revision)?;
    says_nothing_of_itself(outside.path(), &receipt.files)?;
    Ok(())
}
