//! What is half done in a space when the app is killed or the computer goes off, or when she opens another one.

use std::cell::Cell;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::mpsc;

use crate::engine::Engine;
use crate::library::payload::SpaceStatus;
use crate::store;
use crate::team::api::tests::tool_server::{PART_2, Run, Test, WORK};
use crate::writing::api::tests::outside_files::{git, opened, she_writes};
use crate::writing::api::tests::support::{ORIGINAL, space_with_a_part_moved_aside};

/// The app as it starts, on the space it was in the last time.
fn started_again(run: &Run) -> Result<Engine, Box<dyn std::error::Error>> {
    let settings = run.space.path().with_extension("json");
    let chosen = serde_json::json!({ "folder": run.space.path(), "name": "Ria" });
    fs::write(&settings, chosen.to_string())?;
    let (events, _) = mpsc::channel();
    let engine = Engine::start(events, String::new)?;
    engine.restore_space(settings.clone(), None);
    fs::remove_file(settings)?;
    Ok(engine)
}

/// Opens the space given by hand, as the phone does.
fn opened_again(run: &Run) -> Result<Engine, Box<dyn std::error::Error>> {
    run.engine.open_space(run.space.path());
    Ok(run.engine.clone())
}

/// What Vivarium has in the repository of the space while it makes a version, and the lock of the author's index.
fn being_made(run: &Run) -> Result<Vec<String>, Box<dyn std::error::Error>> {
    let mut names = Vec::new();
    for entry in fs::read_dir(run.space.path().join(".git"))? {
        names.push(entry?.file_name().to_string_lossy().into_owned());
    }
    names.retain(|name| name.starts_with("vivarium-") || name == "index.lock");
    Ok(names)
}

/// A folder of the work that Vivarium may not look into.
fn unreadable_folder(work: &Path) -> std::io::Result<PathBuf> {
    let folder = work.join("reference");
    fs::create_dir(&folder)?;
    fs::write(folder.join("notes.md"), "Notas")?;
    fs::set_permissions(&folder, fs::Permissions::from_mode(0o000))?;
    Ok(folder)
}

#[test]
fn a_version_that_was_cut_does_not_stop_the_ones_after_it() -> Test {
    let run = opened()?;
    run.engine.close_work();
    for open in [started_again, opened_again] {
        store::cut_a_version(run.space.path(), None)?;
        assert_eq!(being_made(&run)?.len(), 3);

        open(&run)?;

        let left = being_made(&run)?;
        assert!(left.is_empty(), "{left:?}");
    }
    run.engine.open_work(WORK)?;
    she_writes(&run.engine)?;
    run.engine.close_work();
    assert_eq!(git(&run, &["log", "-1", "--format=%s"])?, "Automática\n");
    Ok(())
}

/// Leaves a file of the space as a save that is cut does: under the name it was moved aside to, and nowhere else.
fn cut_a_save(run: &Run, path: &str) -> Test {
    let file = run.space.path().join(path);
    let folder = file.parent().ok_or("no folder")?;
    let name = file.file_name().ok_or("no name")?.to_string_lossy();
    fs::create_dir_all(folder)?;
    if !file.exists() {
        fs::write(&file, path)?;
    }
    fs::rename(&file, folder.join(format!(".{name}.vivarium-old-1-1")))?;
    Ok(())
}

#[test]
fn a_save_that_was_cut_anywhere_in_the_space_is_undone_when_it_opens() -> Test {
    let run = opened()?;
    run.engine.close_work();
    let files = [
        "vivarium.yml",
        "voice/log.md",
        ".vivarium/agent/memory/memory.md",
        "tidewater/index.md",
        "tidewater/.vivarium/publication.json",
    ];
    for open in [started_again, opened_again] {
        for path in files {
            cut_a_save(&run, path)?;
        }

        let engine = open(&run)?;

        for path in files {
            assert!(run.space.path().join(path).exists(), "{path}");
        }
        let status = engine.space_status();
        assert!(
            matches!(&status, SpaceStatus::Space { works, .. } if works.len() == 1),
            "{status:?}"
        );
    }
    Ok(())
}

#[test]
fn opening_a_work_restores_an_interrupted_save_before_scanning_branches() -> Test {
    let (space, branches, backup) = space_with_a_part_moved_aside()?;
    let (events, _receiver) = std::sync::mpsc::channel();
    let engine = Engine::start(events, || "2026-12-09T12:00:00Z".to_owned())?;
    engine.open_space(space.path());
    let opened = engine.open_work("tidewater")?;

    assert!(
        opened
            .nodes
            .iter()
            .any(|node| node.id == "branches/part-2.md")
    );
    assert_eq!(fs::read(branches.join("part-2.md"))?, ORIGINAL.as_bytes());
    assert!(!backup.exists());
    Ok(())
}

#[test]
fn opening_a_work_restores_an_interrupted_save_beside_a_folder_it_cannot_read() -> Test {
    let (space, branches, _) = space_with_a_part_moved_aside()?;
    let reference = unreadable_folder(&space.path().join("tidewater"))?;
    let (events, _receiver) = std::sync::mpsc::channel();
    let engine = Engine::start(events, || "2026-12-09T12:00:00Z".to_owned())?;
    engine.open_space(space.path());
    let opened = engine.open_work("tidewater")?;
    fs::set_permissions(&reference, fs::Permissions::from_mode(0o755))?;

    assert!(
        opened
            .nodes
            .iter()
            .any(|node| node.id == "branches/part-2.md"),
        "the work opens with the part an interrupted save left aside"
    );
    assert_eq!(fs::read(branches.join("part-2.md"))?, ORIGINAL.as_bytes());
    Ok(())
}

#[test]
fn what_the_phone_keeps_for_itself_is_in_its_place_while_it_is_replaced() -> Test {
    let space = tempfile::tempdir()?;
    store::set_ai_queue(space.path(), b"[1]")?;
    let file = space.path().join(".vivarium/phone/ai-queue.json");
    let there = Rc::new(Cell::new(true));
    let seen = there.clone();
    store::on_aside_read(Some(Box::new(move |_| seen.set(file.exists()))));

    let replaced = store::set_ai_queue(space.path(), b"[1,2]");

    store::on_aside_read(None);
    replaced?;
    assert!(there.get(), "cut there, the phone would find no queue");
    assert_eq!(store::ai_queue(space.path()), b"[1,2]");
    Ok(())
}

/// Whoever writes it read it before, and took it for empty.
#[test]
fn what_the_phone_keeps_for_itself_and_cannot_be_read_now_is_not_replaced() -> Test {
    let space = tempfile::tempdir()?;
    store::set_ai_queue(space.path(), b"[1]")?;
    let file = space.path().join(".vivarium/phone/ai-queue.json");
    fs::set_permissions(&file, fs::Permissions::from_mode(0o000))?;
    assert_eq!(store::ai_queue(space.path()), b"");

    let replaced = store::set_ai_queue(space.path(), b"[2]");

    fs::set_permissions(&file, fs::Permissions::from_mode(0o600))?;
    assert!(replaced.is_err(), "{replaced:?}");
    assert_eq!(store::ai_queue(space.path()), b"[1]");
    Ok(())
}

#[test]
fn what_waits_in_a_space_is_done_there_when_she_opens_another() -> Test {
    let run = opened()?;
    she_writes(&run.engine)?;
    let moved = PART_2.replace("part-2", "part-7");
    let whole = |path: &str| format!("{WORK}/{path}");
    run.engine
        .state()
        .to_move
        .insert("iPhone".into(), vec![(whole(PART_2), whole(&moved))]);
    let other = tempfile::tempdir()?;
    fs::write(other.path().join("vivarium.yml"), "")?;

    run.engine.change_space(&other.path().to_string_lossy())?;

    let hers = run.space.path().join(whole(&moved));
    assert!(fs::read_to_string(hers)?.contains("La marea no espera."));
    let kept = git(&run, &["log", "-1", "--format=%s", "--", &whole(PART_2)])?;
    assert_eq!(kept, "Automática\n");
    Ok(())
}
