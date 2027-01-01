//! A conversion taken back.

use super::*;

#[test]
fn going_back_leaves_the_space_as_it_was_with_no_voice_or_practice_made() -> Test {
    let (_dir, space, engine) = started()?;
    let before = files(&space)?;
    converted(&engine, &space)?;
    engine.undo_migration(FOLDER)?;
    assert_eq!(files(&space)?, before);
    assert!(!space.join("voice").exists() && !space.join("practice").exists());
    assert_eq!(git(&space, &["status", "--porcelain"])?.trim(), "");
    Ok(())
}

#[test]
fn a_conversion_that_was_undone_can_be_done_again_to_the_same_result() -> Test {
    let (_dir, space, engine) = started()?;
    converted(&engine, &space)?;
    let done = files(&space)?;
    engine.undo_migration(FOLDER)?;
    converted(&engine, &space)?;
    assert_eq!(files(&space)?, done);
    Ok(())
}
