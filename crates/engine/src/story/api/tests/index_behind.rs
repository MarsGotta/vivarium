//! What the index keeps of the texts of a work, over the Tidewater fixture: when Salud says that it is behind them.

use std::error::Error;
use std::fs;
use std::path::Path;
use std::sync::mpsc;

use crate::engine::Engine;
use crate::roots::api::tests::relation_scenes::{FRONT, PART_1, PART_2, Test, WORK, tidewater};
use crate::story::index::HealthFinding;
use crate::text::payload::{Block, BlockEdit, Run};
use crate::tree::payload::BranchMove;

const EPISODE: &str = "branches/ep3-harvest-festival";

/// The space opened again, as the next time the app starts.
fn opened(space: &Path) -> Result<Engine, Box<dyn Error>> {
    let (events, _inbox) = mpsc::channel();
    let engine = Engine::start(events, || "2026-12-12T10:00:00Z".to_owned())?;
    engine.open_space(space);
    engine.open_work(WORK)?;
    Ok(engine)
}

/// The Tidewater work with these texts in its two parts, which are still drafts.
fn drafts(first: &str, second: &str) -> Result<(tempfile::TempDir, Engine), Box<dyn Error>> {
    let (space, engine) = tidewater("", "")?;
    drop(engine);
    let draft = FRONT.replace("status: stable", "status: draft");
    for (part, text) in [(PART_1, first), (PART_2, second)] {
        fs::write(space.path().join(WORK).join(part), format!("{draft}{text}"))?;
    }
    let engine = opened(space.path())?;
    Ok((space, engine))
}

/// She writes over the first paragraph of a part, and it is saved.
fn she_writes(engine: &Engine, part: &str, text: &str) -> Test {
    let view = engine.open_branch(WORK, part)?;
    let edits = vec![BlockEdit::Paragraph {
        id: view
            .blocks
            .first()
            .map(|block: &Block| block.id().to_owned()),
        runs: vec![Run {
            text: text.to_owned(),
            ..Run::default()
        }],
    }];
    engine.save_branch(WORK, part, edits, &view.revision, false, None)?;
    Ok(())
}

/// Whether Salud says that the work has to be read again.
fn is_behind(engine: &Engine) -> Result<bool, Box<dyn Error>> {
    Ok(engine
        .project_health(WORK)?
        .iter()
        .any(|finding| matches!(finding, HealthFinding::IndexStale { .. })))
}

/// project-health-live-4: the notice is for a text that was changed outside Vivarium, not for the ones she writes in it.
#[test]
fn only_a_text_changed_outside_leaves_the_index_behind() -> Test {
    let (space, engine) = drafts("Nora Vance abrió la puerta.\n", "Iris Calloway entró.\n")?;
    engine.work_metrics(WORK, None)?;
    she_writes(&engine, PART_1, "Nora Vance cerró la puerta.")?;
    assert!(!is_behind(&engine)?, "she wrote it");

    let outside = format!("{FRONT}Iris Calloway salió.\n");
    fs::write(space.path().join(WORK).join(PART_2), outside)?;
    assert!(is_behind(&engine)?, "another program wrote it");
    engine.rebuild_index(WORK)?;
    assert!(!is_behind(&engine)?, "it was read again");
    Ok(())
}

#[test]
fn what_she_wrote_the_last_time_does_not_leave_the_index_behind_when_the_work_opens_again() -> Test
{
    let (space, engine) = drafts("Nora Vance abrió la puerta.\n", "Iris Calloway entró.\n")?;
    engine.work_metrics(WORK, None)?;
    she_writes(&engine, PART_1, "Nora Vance cerró la puerta.")?;
    drop(engine);

    assert!(!is_behind(&opened(space.path())?)?);
    Ok(())
}

#[test]
fn a_part_she_moves_or_archives_does_not_leave_the_index_behind() -> Test {
    let (space, engine) = drafts("Nora Vance abrió la puerta.\n", "Iris Calloway entró.\n")?;
    let work = space.path().join(WORK);
    let next = format!("{EPISODE}/ch-06-nora/branch.md");
    fs::create_dir_all(work.join(EPISODE).join("ch-06-nora"))?;
    fs::write(
        work.join(&next),
        "---\ntype: Branch\nx-vivarium-level: chapter\nx-vivarium-order: 6\n---\n",
    )?;

    let mut part = PART_2.to_owned();
    for target in [next, format!("{EPISODE}/ch-05-iris/branch.md")] {
        part = engine
            .move_branch(WORK, &part, &BranchMove::Into { target })?
            .id;
        assert!(!is_behind(&engine)?, "{part}");
        engine.work_metrics(WORK, None)?;
    }
    engine.archive_branch(WORK, &part)?;
    assert!(!is_behind(&engine)?, "archived");
    Ok(())
}
