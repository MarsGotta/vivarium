//! Reading a version of a part and recovering it: its exact bytes come back, what was there before is a version of its own, and
//! nothing is written when it cannot be done.

use std::fs;

use crate::base::error::EngineError;
use crate::store::Moment;
use crate::store::version_names::OUTSIDE;
use crate::team::api::tests::tool_server::Test;
use crate::writing::api::tests::support::{
    FIRST_PROSE, FRONT, PART, Space, ask_in, first_version, type_in, while_git_waits, write_space,
};

/// A space where the author typed one paragraph, saved it, and then recovered the version
/// before it. Gives the space, the version recovered and the versions now listed, newest first.
fn recovered(name: &str) -> Result<(Space, String, Vec<String>), Box<dyn std::error::Error>> {
    let space = Space::open(name, true)?;
    let first = space.versions()?.remove(0);
    space.type_in("Lo que se arrepiente.")?;
    let recovered = space.engine.restore_version("work", PART, &first)?;
    assert_eq!(
        recovered.revision, space.revision,
        "the branch does not read as the version's bytes"
    );
    let versions = space.versions()?;
    Ok((space, first, versions))
}

#[test]
fn recovering_a_version_writes_its_exact_bytes_and_adds_a_version_without_losing_any() -> Test {
    let (space, first, versions) = recovered("recover")?;

    assert_eq!(
        space.read()?,
        format!("{FRONT}{FIRST_PROSE}"),
        "the file does not hold the version's exact bytes"
    );
    assert_eq!(space.history()?, ["First", "Automática", "Automática"]);
    assert_eq!(versions.len(), 3, "a version is gone");
    assert_eq!(
        versions[2], first,
        "the version recovered is no longer listed"
    );
    Ok(())
}

#[test]
fn what_was_saved_before_recovering_is_in_a_version_of_its_own() -> Test {
    let (space, _, versions) = recovered("kept")?;

    assert_eq!(
        space.prose_of(&versions[1])?,
        ["Lo que se arrepiente."],
        "the text that was there before recovering is in no version"
    );
    assert_eq!(space.prose_of(&versions[0])?, [FIRST_PROSE.trim_end()]);
    Ok(())
}

#[test]
fn recovery_checkpoints_the_current_draft_even_without_a_pending_save() -> Test {
    let space = Space::open("recover-unversioned", true)?;
    let first = space.versions()?.remove(0);
    let draft = format!("{FRONT}A draft with no version.\n");
    fs::write(space.part(), &draft)?;
    space.engine.open_branch("work", PART)?;

    space.engine.restore_version("work", PART, &first)?;

    let versions = space.versions()?;
    assert_eq!(versions.len(), 3);
    assert_eq!(space.read()?, format!("{FRONT}{FIRST_PROSE}"));
    assert_eq!(space.prose_of(&versions[1])?, ["A draft with no version."]);
    assert_eq!(versions[2], first);
    Ok(())
}

#[test]
fn recovering_bytes_that_already_match_creates_a_visible_version() -> Test {
    let space = Space::open("recover-same", true)?;
    let first = space.versions()?.remove(0);

    space.engine.restore_version("work", PART, &first)?;

    let versions = space.versions()?;
    assert_eq!(versions.len(), 2);
    assert_eq!(space.prose_of(&versions[0])?, [FIRST_PROSE.trim_end()]);
    assert_eq!(versions[1], first);
    assert_eq!(space.read()?, format!("{FRONT}{FIRST_PROSE}"));
    Ok(())
}

#[test]
fn the_editor_goes_on_from_the_recovered_text() -> Test {
    let (space, first, _) = recovered("after")?;

    space.type_in("Después de recuperar.")?;

    assert_eq!(space.read()?, format!("{FRONT}Después de recuperar.\n"));
    assert_eq!(
        space.versions()?.last().cloned().as_deref(),
        Some(first.as_str())
    );
    Ok(())
}

#[test]
fn a_recovery_that_cannot_advance_the_ref_leaves_the_current_bytes_in_place() -> Test {
    let space = Space::open("recover-locked", true)?;
    let first = space.versions()?.remove(0);
    space.type_in("The draft that stays.")?;
    assert!(space.engine.version(Moment::Now).is_recorded());
    let before = space.read()?;
    let versions = space.versions()?;
    fs::write(space.root.join(".git/refs/heads/main.lock"), "")?;

    let result = space.engine.restore_version("work", PART, &first);

    assert!(matches!(result, Err(EngineError::SaveFailed(_))));
    assert_eq!(space.read()?, before);
    assert_eq!(space.versions()?, versions);
    Ok(())
}

#[test]
fn recovering_writes_nothing_over_a_change_made_outside() -> Test {
    let space = Space::open("outside", true)?;
    let first = space.versions()?.remove(0);
    let outside = format!("{FRONT}Cambio de otro programa.\n");
    fs::write(space.part(), &outside)?;
    let revision = space.engine.peek_branch("work", PART)?.revision;
    assert_ne!(revision, space.revision, "the outside change is not seen");

    let refused = space.engine.restore_version("work", PART, &first);

    assert!(
        matches!(refused, Err(EngineError::ExternalEditConflict)),
        "the outside change was written over"
    );
    assert_eq!(space.read()?, outside);
    // The change made outside may be a version by now; recovering added none.
    let history = space.history()?;
    assert!(
        history == ["First"] || history == ["First", OUTSIDE],
        "{history:?}"
    );
    Ok(())
}

#[test]
fn recovery_refuses_historical_markdown_without_branch_metadata_before_writing() -> Test {
    let (space, invalid) = opened_after_legacy("recover-without-branch")?;
    space.type_in("The current draft.")?;
    let head = space.git(&["rev-parse", "HEAD"])?;
    let before = space.read()?;
    let index = fs::read(space.root.join(".git/index"))?;

    let result = space.engine.restore_version("work", PART, invalid.trim());

    assert!(matches!(result, Err(EngineError::Invalid(_))));
    assert_eq!(space.read()?, before);
    assert_eq!(space.git(&["rev-parse", "HEAD"])?, head);
    assert_eq!(fs::read(space.root.join(".git/index"))?, index);
    assert!(space.engine.open_branch("work", PART).is_ok());
    Ok(())
}

/// A space whose first version of the part is older than branches having a header, and whose second
/// has the part as it is. Both are there before the engine starts, so nothing changes under it.
fn opened_after_legacy(name: &str) -> Result<(Space, String), Box<dyn std::error::Error>> {
    let root = std::env::temp_dir().join(format!("vivarium-engine-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    write_space(&root)?;
    let part = root.join("work").join(PART);
    let current = fs::read(&part)?;
    fs::write(&part, "Markdown from before the migration.\n")?;
    first_version(&root)?;
    let legacy = ask_in(&root, &["rev-parse", "HEAD"])?;
    fs::write(&part, current)?;
    ask_in(&root, &["add", "-A"])?;
    let author = [
        "-c",
        "user.name=Author",
        "-c",
        "user.email=author@example.invalid",
    ];
    ask_in(
        &root,
        &[&author[..], &["commit", "-q", "-m", "Migrated"][..]].concat(),
    )?;
    Ok((Space::started(root, true)?, legacy))
}

#[test]
fn reading_a_version_writes_nothing() -> Test {
    let space = Space::open("read", true)?;
    let first = space.versions()?.remove(0);
    space.type_in("Nuevo texto.")?;

    let text = space.engine.version_text("work", PART, &first)?;

    assert_eq!(text.blocks.len(), 1);
    assert_eq!(space.read()?, format!("{FRONT}Nuevo texto.\n"));
    assert_eq!(
        space.history()?,
        ["First"],
        "reading a version recorded one"
    );
    assert!(
        space
            .engine
            .version_text("work", PART, "no-such-version")
            .is_err()
    );
    assert!(
        space
            .engine
            .restore_version("work", "branches/other.md", &first)
            .is_err()
    );
    Ok(())
}

/// Restoring runs git several times. None of them holds a save up, and what she saves meanwhile is not written over.
#[test]
fn a_save_made_while_git_puts_a_version_back_is_taken_and_is_not_written_over() -> Test {
    let space = Space::open("recover-slow", true)?;
    let first = space.versions()?.remove(0);
    space.type_in("Lo que se arrepiente.")?;
    space.engine.version(Moment::Now);
    let (restoring, saving) = (space.engine.clone(), space.engine.clone());

    let (restored, saved) = while_git_waits(
        (&space.root, "commit-tree"),
        move || restoring.restore_version("work", PART, &first),
        move || type_in(&saving, "Escrito mientras tanto."),
    )?;

    saved?;
    assert!(matches!(restored, Err(EngineError::ExternalEditConflict)));
    assert_eq!(space.read()?, format!("{FRONT}Escrito mientras tanto.\n"));
    Ok(())
}
