//! The space Vivarium was in the last time, as the app starts: gone, on a disk that is not there, or not to be remembered.

use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};

use crate::base::error::EngineError;
use crate::engine::Engine;
use crate::library::payload::SpaceStatus;
use crate::library::space::SpaceChoice;
use crate::team::api::tests::tool_server::Test;

fn engine() -> Result<Engine, EngineError> {
    let (events, _receiver) = std::sync::mpsc::channel();
    Engine::start(events, || "2026-12-09T12:00:00Z".to_owned())
}

#[test]
fn a_saved_space_that_is_gone_shows_the_welcome_and_can_be_chosen_again() -> Test {
    let home = tempfile::tempdir()?;
    let gone = home.path().join("gone");
    fs::create_dir(&gone)?;
    let settings = home.path().join("settings.json");
    fs::write(
        &settings,
        serde_json::to_vec(&serde_json::json!({ "folder": gone, "name": "gone" }))?,
    )?;
    fs::remove_dir(&gone)?;
    let engine = engine()?;

    engine.restore_space(settings, None);

    assert!(matches!(engine.space_status(), SpaceStatus::None));
    let other = tempfile::tempdir()?;
    engine.choose_space(SpaceChoice {
        folder: other.path().to_string_lossy().into_owned(),
        name: Some("Mi espacio".into()),
        versions: false,
    })?;
    Ok(())
}

/// space-8: a disk that was not plugged in at one start is no reason to forget the space that is on it.
#[test]
fn a_space_on_a_disk_that_was_unplugged_opens_again_once_it_is_back() -> Test {
    let home = tempfile::tempdir()?;
    let (disk, away) = (home.path().join("disk"), home.path().join("away"));
    fs::create_dir(&disk)?;
    let settings = home.path().join("settings.json");
    let first = engine()?;
    first.restore_space(settings.clone(), None);
    first.choose_space(SpaceChoice {
        folder: disk.to_string_lossy().into_owned(),
        name: Some("Mi espacio".into()),
        versions: false,
    })?;

    fs::rename(&disk, &away)?;
    let unplugged = engine()?;
    unplugged.restore_space(settings.clone(), None);
    assert!(matches!(unplugged.space_status(), SpaceStatus::None));

    fs::rename(&away, &disk)?;
    let back = engine()?;
    back.restore_space(settings, None);
    assert!(
        matches!(back.space_status(), SpaceStatus::Space { folder, .. } if folder == "Mi espacio")
    );
    Ok(())
}

/// Leaves unreadable the file of the conversations paused in the space at `root`, and says where it is.
fn corrupt_draft_file(engine: &Engine, root: &Path) -> Result<PathBuf, Box<dyn Error>> {
    let path = engine.state().library.draft_path_for_tests(root);
    let path = path.ok_or("no draft path")?;
    fs::create_dir_all(path.parent().ok_or("no parent")?)?;
    fs::write(&path, b"{ not json")?;
    Ok(path)
}

#[test]
fn a_corrupt_paused_conversation_file_is_no_draft() -> Test {
    let home = tempfile::tempdir()?;
    let space = tempfile::tempdir()?;
    fs::write(space.path().join("vivarium.yml"), "")?;
    let engine = engine()?;
    engine.restore_space(home.path().join("settings.json"), Some(space.path()));
    let kept = corrupt_draft_file(&engine, &fs::canonicalize(space.path())?)?;

    assert!(engine.new_tree_options()?.drafts.is_empty());
    // Nor is it written over with the next one left for later.
    let why = engine
        .discard_tree_draft("any")
        .err()
        .ok_or("a refusal")?
        .to_string();
    assert!(why.contains("new-trees/"), "{why}");
    assert_eq!(fs::read(kept)?, b"{ not json");
    Ok(())
}

// settings-5. A folder that cannot be remembered is not opened: memory and disk both keep the old space.
#[test]
fn a_new_space_that_cannot_be_remembered_leaves_the_current_one_open() -> Test {
    let home = tempfile::tempdir()?;
    let (current, other) = (tempfile::tempdir()?, tempfile::tempdir()?);
    for space in [&current, &other] {
        fs::write(space.path().join("vivarium.yml"), "")?;
    }
    // The app's settings cannot be written: their folder is a file.
    fs::write(home.path().join("blocked"), "")?;
    let engine = engine()?;
    engine.restore_space(
        home.path().join("blocked").join("settings.json"),
        Some(current.path()),
    );
    let folder = engine.space_folder()?;

    assert!(
        engine
            .change_space(&other.path().to_string_lossy())
            .is_err()
    );

    assert_eq!(engine.space_folder()?, folder);
    assert!(!home.path().join("blocked").join("settings.json").exists());
    Ok(())
}
