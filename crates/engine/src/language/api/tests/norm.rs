//! The check against the norm reads the saved file, whoever wrote it, and notes itself in the log of decisions when it can.

use std::fs;

use crate::engine::Engine;
use crate::store;
use crate::team::api::tests::tool_server::{Test, WORK};
use crate::writing::api::tests::support::{
    BRANCH, ORIGINAL, PART, Space, space_with_a_part_moved_aside,
};

#[test]
fn check_records_an_outside_edit_before_the_branch_is_reloaded() -> Test {
    let (space, branches, backup) = space_with_a_part_moved_aside()?;
    let path = branches.join("part-2.md");
    fs::rename(backup, &path)?;
    let (events, _receiver) = std::sync::mpsc::channel();
    let engine = Engine::start(events, || "2026-12-09T12:00:00Z".to_owned())?;
    engine.open_space(space.path());
    engine.open_branch(WORK, BRANCH)?;
    let outside = format!("{ORIGINAL} Y entonces...");
    fs::write(&path, &outside)?;

    let report = engine.check_norm(WORK, BRANCH)?;
    let log = fs::read_to_string(space.path().join(WORK).join(".vivarium/decisions.jsonl"))?;

    assert_eq!(report.revision, store::hash(outside.as_bytes()));
    assert_eq!(report.slips.len(), 1);
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(&log)?["normWarnings"],
        1
    );
    assert_eq!(fs::read_to_string(path)?, outside);
    Ok(())
}

#[test]
fn a_check_whose_log_entry_cannot_be_written_still_shows_and_says_it_was_not_noted() -> Test {
    let space = Space::open("check-log-refused", true)?;
    let log = space.root.join("work/.vivarium/decisions.jsonl");
    fs::create_dir_all(&log)?;

    let report = space.engine.check_norm("work", PART)?;

    assert!(!report.recorded);
    assert!(!report.revision.is_empty());
    Ok(())
}
