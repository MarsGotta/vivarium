//! The text in the editor can always be saved, whatever happens around it: a change of the tree, of the outline, of the
//! levels or of a card leaves it open where its file is now, with what its file says now. What another program wrote there is
//! not written over by a save that did not see it.

use std::fs;
use std::path::Path;

use crate::base::error::EngineError;
use crate::documents::api::tests::outline_views::{EP2, EP3, OUTLINE, serial};
use crate::documents::outline::OutlineChange;
use crate::engine::Engine;
use crate::kit::species::SpeciesEdit;
use crate::store::Directory;
use crate::team::api::tests::tool_server::{Run, Test, WORK};
use crate::text::payload::{Block, BlockEdit, Run as Words};
use crate::tree::payload::BranchMove;
use crate::writing::api::tests::support::{BRANCH, ORIGINAL, space_with_a_part_moved_aside};
use crate::writing::open_part::Open;
use crate::writing::payload::BranchView;

const TYPED: &str = "Y Nora sigue contando.";

fn chapter() -> String {
    format!("{EP2}/ch-03/branch.md")
}

/// The first and the second part of the chapter being written, and the only one of the next.
fn parts() -> [String; 3] {
    [
        format!("{EP2}/ch-03/part-1.md"),
        format!("{EP2}/ch-03/part-2.md"),
        format!("{EP3}/ch-04/part-1.md"),
    ]
}

fn into(target: &str) -> BranchMove {
    BranchMove::Into {
        target: target.to_owned(),
    }
}

/// What the editor sends when the author writes on after what it shows.
fn typed(view: &BranchView) -> Vec<BlockEdit> {
    let shown = view.blocks.iter().cloned().map(Block::unchanged_edit);
    let more = BlockEdit::Paragraph {
        id: None,
        runs: vec![Words {
            text: TYPED.to_owned(),
            ..crate::text::payload::Run::default()
        }],
    };
    shown.chain([more]).collect()
}

fn save(run: &Run, id: &str, view: &BranchView) -> Test {
    run.engine
        .save_branch(WORK, id, typed(view), &view.revision, false, None)?;
    let saved = fs::read_to_string(run.space.path().join(WORK).join(id))?;
    assert!(saved.contains(TYPED), "{saved}");
    Ok(())
}

/// The text is open at `at`, and nobody else is said to have changed it.
pub(crate) fn held_at(engine: &Engine, at: &str) {
    assert_eq!(engine.open_place(), Some((WORK.to_owned(), at.to_owned())));
    let told = engine.state().open.as_mut().and_then(Open::outside_change);
    assert!(told.is_none(), "{told:?}");
}

/// The text is open at `at` as its file has it, and it takes what the author writes.
fn goes_on(run: &Run, at: &str) -> Test {
    held_at(&run.engine, at);
    save(run, at, &run.engine.open_branch(WORK, at)?)
}

#[test]
fn a_text_goes_on_with_what_the_editor_has_when_another_one_moves() -> Test {
    let run = serial()?;
    let [_, open, other] = parts();
    let view = run.engine.open_branch(WORK, &open)?;
    run.engine.move_branch(WORK, &other, &into(&chapter()))?;
    save(&run, &open, &view)
}

#[test]
fn a_text_goes_on_when_its_neighbour_takes_its_place() -> Test {
    let run = serial()?;
    let [open, neighbour, _] = parts();
    run.engine.open_branch(WORK, &open)?;
    run.engine.move_branch(WORK, &neighbour, &BranchMove::Up)?;
    goes_on(&run, &open)
}

#[test]
fn a_text_goes_on_where_it_is_taken_to() -> Test {
    let run = serial()?;
    let [_, open, _] = parts();
    run.engine.open_branch(WORK, &open)?;
    run.engine.move_branch(WORK, &open, &BranchMove::Up)?;
    goes_on(&run, &open)?;
    let next = format!("{EP3}/ch-04/branch.md");
    let moved = run.engine.move_branch(WORK, &open, &into(&next))?;
    assert_eq!(moved.id, format!("{EP3}/ch-04/part-2.md"));
    goes_on(&run, &moved.id)
}

#[test]
fn a_text_goes_on_when_what_holds_it_moves() -> Test {
    let run = serial()?;
    let [_, open, _] = parts();
    run.engine.open_branch(WORK, &open)?;
    let next = format!("{EP3}/branch.md");
    run.engine.move_branch(WORK, &chapter(), &into(&next))?;
    goes_on(&run, &format!("{EP3}/ch-03/part-2.md"))
}

#[test]
fn a_text_goes_on_when_another_one_is_dropped_into_it() -> Test {
    let run = serial()?;
    let [_, open, other] = parts();
    run.engine.open_branch(WORK, &open)?;
    let moved = run.engine.move_branch(WORK, &other, &into(&open))?;
    assert_eq!(moved.id, format!("{EP2}/ch-03/part-2/part-1.md"));
    goes_on(&run, &format!("{EP2}/ch-03/part-2/branch.md"))
}

#[test]
fn a_drop_into_the_open_text_that_is_refused_leaves_everything_as_it_was() -> Test {
    let run = serial()?;
    let [_, open, other] = parts();
    let work = run.space.path().join(WORK);
    fs::write(
        work.join(&other),
        "---\ntype: Branch\nx-vivarium-level: part\nstatus: draft\nx-vivarium-order: {a: 1}\n---\n",
    )?;
    let view = run.engine.open_branch(WORK, &open)?;
    assert!(run.engine.move_branch(WORK, &other, &into(&open)).is_err());
    assert!(!work.join(format!("{EP2}/ch-03/part-2")).exists());
    save(&run, &open, &view)
}

#[test]
fn a_text_goes_on_when_a_branch_is_added_inside_it() -> Test {
    let run = serial()?;
    let [_, open, _] = parts();
    run.engine.open_branch(WORK, &open)?;
    let added = run.engine.add_branch(WORK, Some(&open), Some("part"))?;
    let now = format!("{EP2}/ch-03/part-2/branch.md");
    assert_eq!(added.parent.as_deref(), Some(now.as_str()));
    goes_on(&run, &now)
}

#[test]
fn a_text_goes_on_when_it_or_another_one_gets_a_name_or_a_type() -> Test {
    let run = serial()?;
    let [other, open, _] = parts();
    let view = run.engine.open_branch(WORK, &open)?;
    run.engine
        .rename_branch(WORK, &other, Some("El pregón otra vez"))?;
    save(&run, &open, &view)?;
    run.engine.rename_branch(WORK, &open, Some("Las barcas"))?;
    goes_on(&run, &open)?;
    run.engine.set_branch_type(WORK, &open, Some("eve"))?;
    goes_on(&run, &open)
}

/// The serial in a space that keeps versions, without which nothing is deleted.
fn with_versions() -> Result<Run, Box<dyn std::error::Error>> {
    let run = serial()?;
    let init = std::process::Command::new("git")
        .args(["init", "-q", "-b", "main"])
        .current_dir(run.space.path())
        .status()?;
    assert!(init.success());
    Ok(run)
}

#[test]
fn a_text_goes_on_when_another_one_is_set_aside_taken_back_or_deleted() -> Test {
    let run = with_versions()?;
    let [other, open, _] = parts();
    let view = run.engine.open_branch(WORK, &open)?;
    run.engine.archive_branch(WORK, &other)?;
    save(&run, &open, &view)?;
    run.engine.restore_branch(WORK, &other)?;
    goes_on(&run, &open)?;
    run.engine.delete_branch(WORK, &other)?;
    goes_on(&run, &open)
}

#[test]
fn a_text_that_is_deleted_is_no_longer_open() -> Test {
    let run = with_versions()?;
    let [_, open, _] = parts();
    run.engine.open_branch(WORK, &open)?;
    run.engine.delete_branch(WORK, &chapter())?;
    assert_eq!(run.engine.open_place(), None);
    assert!(run.engine.open_text(WORK)?.is_none());
    Ok(())
}

/// The editor asks for its text once the work changed: it is where its file is now, and its blocks are the ones it has.
#[test]
fn the_text_in_the_editor_is_told_where_it_is_with_the_blocks_it_has() -> Test {
    let run = serial()?;
    let [_, open, _] = parts();
    let view = run.engine.open_branch(WORK, &open)?;
    save(&run, &open, &view)?;
    let ids = |view: &BranchView| {
        let ids = view.blocks.iter().map(|block| block.id().to_owned());
        ids.collect::<Vec<_>>()
    };
    let saved = run.engine.open_text(WORK)?.ok_or("no text is open")?;
    run.engine
        .move_branch(WORK, &chapter(), &into(&format!("{EP3}/branch.md")))?;
    let moved = run.engine.open_text(WORK)?.ok_or("no text is open")?;
    assert_eq!(moved.id, format!("{EP3}/ch-03/part-2.md"));
    assert_ne!(moved.trail, saved.trail);
    assert_eq!(ids(&moved), ids(&saved));
    save(&run, &moved.id, &moved)
}

/// What another program did to the text beside a move of its own is still told, wherever the text is now.
#[test]
fn a_move_does_not_hide_what_another_program_wrote() -> Test {
    let run = serial()?;
    let [_, open, _] = parts();
    run.engine.open_branch(WORK, &open)?;
    let file = run.space.path().join(WORK).join(&open);
    fs::write(
        &file,
        format!("{}\nDe fuera.\n", fs::read_to_string(&file)?),
    )?;
    run.engine.add_branch(WORK, Some(&open), Some("part"))?;
    let told = {
        let mut state = run.engine.state();
        let held = state.open.as_mut().ok_or("no text open")?;
        // The engine's own watcher may have told it already, at the old place or at this one.
        held.tell_again();
        held.outside_change().ok_or("nothing told")?
    };
    assert_eq!(told.branch_id, format!("{EP2}/ch-03/part-2/branch.md"));
    Ok(())
}

/// A change that writes nothing in the open file, such as a proposal rejected, takes nothing in: what another program
/// left there stays to be told.
#[test]
fn taking_in_a_write_leaves_what_another_program_wrote_to_be_told() -> Test {
    let run = serial()?;
    let [_, open, _] = parts();
    let view = run.engine.open_branch(WORK, &open)?;
    let file = run.space.path().join(WORK).join(&open);
    fs::write(
        &file,
        format!("{}\nDe fuera.\n", fs::read_to_string(&file)?),
    )?;
    let work = Directory::open(&run.space.path().canonicalize()?.join(WORK))?;
    run.engine.state().take_in(&work, Path::new(&open));
    let mut state = run.engine.state();
    let held = state.open.as_mut().ok_or("no text is open")?;
    assert_eq!(held.hash(), view.revision);
    assert!(held.outside_change().is_some(), "nothing told");
    Ok(())
}

/// An approved part she unlocked stays unlocked while the tree changes around it.
#[test]
fn a_part_she_unlocked_is_not_locked_again_by_a_change_of_the_tree() -> Test {
    let run = serial()?;
    let [_, open, _] = parts();
    let file = run.space.path().join(WORK).join(&open);
    let source = fs::read_to_string(&file)?;
    fs::write(&file, source.replace("status: draft", "status: approved"))?;
    run.engine.open_branch(WORK, &open)?;
    assert!(run.engine.unlock_branch(WORK, &open)?.recorded);
    run.engine
        .move_branch(WORK, &chapter(), &into(&format!("{EP3}/branch.md")))?;
    let moved = run.engine.open_text(WORK)?.ok_or("no text is open")?;
    assert!(!moved.locked);
    save(&run, &moved.id, &moved)
}

#[test]
fn a_text_goes_on_when_the_outline_moves_it_and_when_that_is_undone() -> Test {
    let run = serial()?;
    let [_, open, other] = parts();
    run.engine.open_branch(WORK, &open)?;
    let receipt = run.engine.outline_change(
        WORK,
        &OutlineChange::Move {
            branch: open.clone(),
            action: BranchMove::Before { target: other },
        },
    )?;
    let there = format!("{EP3}/ch-04/part-2.md");
    assert_eq!(receipt.id.as_deref(), Some(there.as_str()));
    let place = run.engine.open_place().map(|place| place.1);
    assert_eq!(place, Some(there));
    run.engine
        .outline_undo(WORK, &receipt.undo.ok_or("a move can be undone")?)?;
    goes_on(&run, &open)
}

#[test]
fn a_text_goes_on_when_the_outline_writes_its_day_or_puts_a_part_before_it() -> Test {
    let run = serial()?;
    let [_, open, _] = parts();
    run.engine.open_branch(WORK, &open)?;
    run.engine.outline_change(
        WORK,
        &OutlineChange::Day {
            branch: open.clone(),
            day: "1986-10-09".to_owned(),
            after: None,
        },
    )?;
    goes_on(&run, &open)?;
    run.engine.outline_change(
        WORK,
        &OutlineChange::AddUnit {
            parent: chapter(),
            before: Some(open.clone()),
        },
    )?;
    goes_on(&run, &open)
}

#[test]
fn the_outline_goes_on_being_written_when_a_line_of_it_is_changed_from_its_views() -> Test {
    let run = serial()?;
    let [_, _, part] = parts();
    run.engine.open_branch(WORK, "outline.md")?;
    run.engine.outline_change(
        WORK,
        &OutlineChange::Summary {
            branch: part,
            text: "Iris abre la carta.".to_owned(),
        },
    )?;
    let written = fs::read_to_string(run.space.path().join(WORK).join("outline.md"))?;
    assert_ne!(written, OUTLINE);
    goes_on(&run, "outline.md")
}

#[test]
fn the_premise_goes_on_being_written_when_the_species_asks_other_questions() -> Test {
    let run = serial()?;
    let file = run.space.path().join(WORK).join("zeed.md");
    let asked = run.engine.species(WORK)?.zeed;
    let answered: String = asked
        .iter()
        .map(|question| format!("\n## {question}\n\nUna ría.\n"))
        .collect();
    fs::write(&file, format!("---\ntype: Zeed\n---\n{answered}"))?;
    run.engine.open_branch(WORK, "zeed.md")?;
    let edit = SpeciesEdit {
        species: Some("free".to_owned()),
        ..SpeciesEdit::default()
    };
    run.engine.set_species(WORK, &edit)?;
    assert!(fs::read_to_string(&file)?.contains("## Sin clasificar"));
    goes_on(&run, "zeed.md")
}

#[test]
fn copy_flush_refuses_a_snapshot_older_than_the_reloaded_file() -> Test {
    let (space, branches, backup) = space_with_a_part_moved_aside()?;
    let path = branches.join("part-2.md");
    fs::rename(backup, &path)?;
    let (events, _receiver) = std::sync::mpsc::channel();
    let engine = Engine::start(events, || "2026-12-09T12:00:00Z".to_owned())?;
    engine.open_space(space.path());
    let shown = engine.open_branch(WORK, BRANCH)?;
    let outside = format!("{ORIGINAL}\n\nNota del margen.");
    fs::write(&path, &outside)?;
    engine.open_branch(WORK, BRANCH)?;

    let save = engine.save_branch(WORK, BRANCH, Vec::new(), &shown.revision, false, None);

    assert!(matches!(save, Err(EngineError::ExternalEditConflict)));
    assert_eq!(fs::read_to_string(path)?, outside);
    Ok(())
}
