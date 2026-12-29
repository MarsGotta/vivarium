//! What the author is told of what other programs do to the open work, against a real folder with versions.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

use super::tool_server_tests::{PART_2, Run, Test, WORK, started};
use super::{Engine, EngineEvent, lock};
use crate::decisions::PlaceKind;
use crate::error::EngineError;
use crate::outside_files::{OutsideKind, OutsideNotice};
use crate::{Block, BlockEdit, OutsidePieceKind, Run as Run_};

const NORA: &str = "roots/characters/nora.md";
const NORA_TEXT: &str = "---\ntype: Character\ntitle: Nora Vance\ncar: azul\n---\nCuida el faro.\n";
const TOLD: Duration = Duration::from_secs(12);
/// Longer than the watcher takes to tell a change.
const LONG_ENOUGH: Duration = Duration::from_secs(5);

fn git(run: &Run, arguments: &[&str]) -> Result<String, Box<dyn std::error::Error>> {
    let done = Command::new("git")
        .arg("-C")
        .arg(run.space.path())
        .args(["-c", "user.name=Nora", "-c", "user.email=nora@example.com"])
        .args(arguments)
        .output()?;
    Ok(String::from_utf8(done.stdout)?)
}

fn at(run: &Run, path: &str) -> PathBuf {
    run.space.path().join(WORK).join(path)
}

/// The sample work with a root, in a space that keeps versions, open.
fn opened() -> Result<Run, Box<dyn std::error::Error>> {
    let run = started()?;
    fs::create_dir_all(at(&run, "roots/characters"))?;
    fs::write(at(&run, NORA), NORA_TEXT)?;
    let index = "---\nokf_version: \"0.3\"\ntitle: Tidewater\nx-vivarium-kit: \"long-form-narrative\"\n---\n";
    fs::write(at(&run, "index.md"), index)?;
    for arguments in [
        &["init", "-q"][..],
        &["add", "-A"],
        &["commit", "-qm", "Primera"],
    ] {
        git(&run, arguments)?;
    }
    run.engine.open_space(run.space.path());
    run.engine.open_work(WORK)?;
    // The first look is what everything later is compared with.
    let deadline = Instant::now() + TOLD;
    while lock(&run.engine.state)
        .outside
        .as_ref()
        .is_none_or(crate::outside_files::Watched::is_new)
    {
        if Instant::now() > deadline {
            return Err("the work was never looked at".into());
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    Ok(run)
}

fn next(run: &Run, within: Duration) -> Option<OutsideNotice> {
    let deadline = Instant::now() + within;
    while let Ok(event) = run
        .events
        .recv_timeout(deadline.saturating_duration_since(Instant::now()))
    {
        if let EngineEvent::OutsideFiles(notice) = event {
            return Some(notice);
        }
    }
    None
}

fn told(run: &Run) -> Result<OutsideNotice, Box<dyn std::error::Error>> {
    next(run, TOLD).ok_or_else(|| "nothing was told".into())
}

fn nothing_told(run: &Run) {
    let notice = next(run, LONG_ENOUGH);
    assert!(notice.is_none(), "{notice:?}");
}

#[test]
fn what_changes_as_the_work_opens_is_told_even_the_first_time() -> Test {
    let run = started()?;
    fs::create_dir_all(at(&run, "roots/characters"))?;
    fs::write(at(&run, NORA), NORA_TEXT)?;
    run.engine.open_space(run.space.path());
    run.engine.open_work(WORK)?;
    // Before the folder is looked at for the first time: what the author sees already says «azul».
    fs::write(at(&run, NORA), NORA_TEXT.replace("azul", "gris"))?;
    let notice = told(&run)?;
    let changes: Vec<_> = notice
        .files
        .iter()
        .map(|file| (file.id.as_str(), file.change))
        .collect();
    assert_eq!(changes, [(NORA, OutsideKind::Changed)]);
    Ok(())
}

#[test]
fn a_changed_text_is_told_with_what_it_said_kept_in_a_version() -> Test {
    let run = opened()?;
    fs::write(at(&run, NORA), NORA_TEXT.replace("azul", "gris"))?;
    let notice = told(&run)?;
    assert!(notice.kept);
    assert_eq!(notice.files.len(), 1);
    let file = &notice.files[0];
    assert_eq!(
        (file.name.as_str(), file.place, file.change),
        ("Nora Vance", PlaceKind::Root, OutsideKind::Changed)
    );
    assert_eq!(file.type_id.as_deref(), Some("Character"));
    let subjects = git(&run, &["log", "--format=%s", "--", "tidewater/roots"])?;
    assert_eq!(subjects, "Cambio hecho fuera de Vivarium\nPrimera\n");

    let passages = run.engine.outside_passages(WORK, NORA)?;
    assert_eq!(passages.len(), 1);
    let pieces: Vec<_> = passages[0]
        .pieces
        .iter()
        .map(|piece| (piece.kind, piece.text.as_str()))
        .collect();
    assert_eq!(
        pieces,
        [
            (OutsidePieceKind::Removed, "azul"),
            (OutsidePieceKind::Added, "gris")
        ]
    );

    run.engine.take_back_outside(WORK, NORA)?;
    assert_eq!(fs::read_to_string(at(&run, NORA))?, NORA_TEXT);
    nothing_told(&run);
    Ok(())
}

#[test]
fn a_text_that_went_comes_back_where_it_was() -> Test {
    let run = opened()?;
    let held = fs::read(at(&run, PART_2))?;
    fs::remove_file(at(&run, PART_2))?;
    let notice = told(&run)?;
    assert_eq!(notice.files[0].change, OutsideKind::Missing);
    assert_eq!(notice.files[0].id, PART_2);
    run.engine.take_back_outside(WORK, PART_2)?;
    assert_eq!(fs::read(at(&run, PART_2))?, held);
    let tree = run.engine.tree_on_disk(WORK)?;
    assert!(tree.nodes.iter().any(|node| node.id == PART_2));
    Ok(())
}

#[test]
fn a_part_with_another_file_name_keeps_its_notes_and_stays_open() -> Test {
    let run = opened()?;
    run.engine.open_branch(WORK, PART_2)?;
    let notes = format!(".vivarium/leaves/{PART_2}.json");
    fs::create_dir_all(at(&run, &notes).parent().ok_or("no folder")?)?;
    fs::write(at(&run, &notes), "[]")?;
    let renamed = PART_2.replace("part-2", "la-vuelta");
    fs::rename(at(&run, PART_2), at(&run, &renamed))?;
    let notice = told(&run)?;
    let file = &notice.files[0];
    assert_eq!(notice.files.len(), 1);
    assert_eq!(file.change, OutsideKind::Renamed);
    assert_eq!(
        (file.id.as_str(), file.was.as_deref()),
        (renamed.as_str(), Some(PART_2))
    );
    assert_eq!(
        run.engine.open_place(),
        Some((WORK.to_owned(), renamed.clone()))
    );
    assert!(at(&run, &format!(".vivarium/leaves/{renamed}.json")).exists());
    Ok(())
}

#[test]
fn a_renamed_root_leaves_word_of_its_place_only_when_something_names_it() -> Test {
    let run = opened()?;
    let renamed = "roots/characters/nora-vance.md";
    fs::rename(at(&run, NORA), at(&run, renamed))?;
    assert_eq!(told(&run)?.files[0].change, OutsideKind::Renamed);
    assert!(!at(&run, NORA).exists(), "nothing named it");

    fs::write(
        at(&run, "roots/characters/theo.md"),
        format!("---\ntype: Character\ntitle: Theo\n---\nHermano de [Nora](/{renamed}).\n"),
    )?;
    assert_eq!(told(&run)?.files[0].change, OutsideKind::New);
    fs::rename(at(&run, renamed), at(&run, "roots/characters/n-vance.md"))?;
    assert_eq!(told(&run)?.files[0].change, OutsideKind::Renamed);
    let word = fs::read_to_string(at(&run, renamed))?;
    assert!(word.contains("superseded_by"), "{word}");
    nothing_told(&run);
    Ok(())
}

#[test]
fn a_text_that_cannot_be_read_is_shown_as_it_last_was() -> Test {
    let run = opened()?;
    fs::write(at(&run, NORA), "---\ntype: chara")?;
    let shown = run.engine.open_root(WORK, NORA)?;
    assert_eq!(shown.summary.name, "Nora Vance");
    assert_eq!(told(&run)?.files[0].change, OutsideKind::Unreadable);
    fs::write(at(&run, PART_2), [0xff, 0xfe])?;
    assert!(run.engine.open_branch(WORK, PART_2).is_ok());
    assert_eq!(told(&run)?.files[0].change, OutsideKind::Unreadable);
    run.engine.take_back_outside(WORK, NORA)?;
    assert_eq!(fs::read_to_string(at(&run, NORA))?, NORA_TEXT);
    Ok(())
}

#[test]
fn what_changed_while_the_work_was_closed_is_told_when_it_opens() -> Test {
    let run = opened()?;
    run.engine.close_work();
    fs::write(at(&run, NORA), NORA_TEXT.replace("azul", "gris"))?;
    nothing_told(&run);
    run.engine.open_work(WORK)?;
    let notice = told(&run)?;
    assert_eq!(notice.files.len(), 1);
    assert_eq!(notice.files[0].id, NORA);
    run.engine.close_work();
    run.engine.open_work(WORK)?;
    nothing_told(&run);
    Ok(())
}

#[test]
fn nothing_is_told_while_the_author_writes() -> Test {
    let run = opened()?;
    fs::write(at(&run, NORA), NORA_TEXT.replace("azul", "gris"))?;
    let until = Instant::now() + LONG_ENOUGH;
    while Instant::now() < until {
        run.engine.still_typing();
        assert!(next(&run, Duration::from_millis(400)).is_none());
    }
    assert_eq!(told(&run)?.files.len(), 1);
    Ok(())
}

/// The author changes the first paragraph of part 2 and it is saved.
fn she_writes(engine: &Engine) -> Test {
    let view = engine.open_branch(WORK, PART_2)?;
    let said = BlockEdit::Paragraph {
        id: view.blocks.first().map(|block| block.id().to_owned()),
        runs: vec![Run_ {
            text: "La marea no espera.".to_owned(),
            bold: false,
            italic: false,
            strike: false,
            code: false,
            link: None,
        }],
    };
    let mut edits = vec![said];
    edits.extend(view.blocks.into_iter().skip(1).map(Block::unchanged_edit));
    engine.save_branch(WORK, PART_2, edits, &view.revision, false, None)?;
    Ok(())
}

#[test]
fn what_vivarium_does_to_the_work_is_never_told() -> Test {
    let run = opened()?;
    let engine = &run.engine;
    let today = "2026-12-09";
    she_writes(engine)?;
    let faro = engine.create_root(WORK, "Place", "Faro", today, None)?;
    engine.create_root_group(WORK, "Place", "La costa")?;
    let group = "roots/places/la-costa";
    let id = faro.summary.id.clone();
    let faro = engine.move_root_to_group(WORK, "Place", &id, group, &faro.summary.revision)?;
    engine.delete_root(WORK, &faro.summary.id, &faro.summary.revision)?;
    engine.rename_branch(WORK, PART_2, Some("La vuelta"))?;
    engine.archive_branch(WORK, PART_2, today)?;
    nothing_told(&run);
    engine.close_work();
    engine.open_work(WORK)?;
    nothing_told(&run);
    Ok(())
}

#[test]
fn a_root_deleted_right_after_another_program_changed_it_stays_deleted_in_the_history() -> Test {
    let run = opened()?;
    let gray = NORA_TEXT.replace("azul", "gris");
    fs::write(at(&run, NORA), &gray)?;
    // The change is seen, and not told yet: she deletes the root meanwhile.
    std::thread::sleep(Duration::from_millis(1500));
    let revision = run.engine.open_root(WORK, NORA)?.summary.revision;
    run.engine.delete_root(WORK, NORA, &revision)?;
    nothing_told(&run);
    assert!(!at(&run, NORA).exists());
    let held = git(
        &run,
        &["ls-tree", "-r", "--name-only", "HEAD", "tidewater/roots"],
    )?;
    assert_eq!(held, "", "the last version has it as it is now");
    let deleted = run.engine.deleted_files(WORK)?;
    assert_eq!(deleted.len(), 1, "{deleted:?}");
    run.engine.restore_deleted(WORK, NORA)?;
    assert_eq!(
        fs::read_to_string(at(&run, NORA))?,
        gray,
        "with what the other program wrote"
    );
    Ok(())
}

#[test]
fn what_she_saves_right_after_another_program_is_the_last_version() -> Test {
    let run = opened()?;
    let gray = NORA_TEXT.replace("azul", "gris");
    fs::write(at(&run, NORA), &gray)?;
    std::thread::sleep(Duration::from_millis(1500));
    let green = gray.replace("gris", "verde");
    let work = crate::store::Directory::open(&run.engine.work(WORK)?)?;
    let base = crate::store::hash(gray.as_bytes());
    lock(&run.engine.state)
        .store
        .write_inside(&work, Path::new(NORA), green.as_bytes(), &base)
        .map_err(super::refused)?;
    let _ = next(&run, LONG_ENOUGH);
    let last = git(&run, &["show", &format!("HEAD:{WORK}/{NORA}")])?;
    assert_eq!(last, green);
    let subjects = git(&run, &["log", "--format=%s", "--", "tidewater/roots"])?;
    assert!(
        subjects.contains("Cambio hecho fuera de Vivarium"),
        "{subjects}"
    );
    Ok(())
}

#[test]
fn what_she_was_told_nothing_of_cannot_be_taken_back() -> Test {
    let run = opened()?;
    assert!(matches!(
        run.engine.take_back_outside(WORK, NORA),
        Err(EngineError::NotFound(_))
    ));
    Ok(())
}
