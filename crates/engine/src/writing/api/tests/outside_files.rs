//! What the author is told of what other programs do to the open work, against a real folder with versions.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant, SystemTime};

use crate::base::error::EngineError;
use crate::base::locks::lock;
use crate::engine::{Engine, EngineEvent, State};
use crate::roots;
use crate::store::layout::PlaceKind;
use crate::store::{self, Directory, Store};
use crate::story::index::HealthFinding;
use crate::team::api::tests::tool_server::{PART_1, PART_2, Run, Test, WORK, started};
use crate::text::payload::{Block, BlockEdit, Run as Run_};
use crate::writing::api::tests::support::while_git_waits;
use crate::writing::event::WritingEvent;
use crate::writing::outside_files::{OutsideKind, OutsideNotice, Watched};
use crate::writing::payload::{BranchView, OutsidePieceKind};

const NORA: &str = "roots/characters/nora.md";
const NORA_TEXT: &str = "---\ntype: Character\ntitle: Nora Vance\ncar: azul\n---\nCuida el faro.\n";
const TOLD: Duration = Duration::from_secs(12);
/// Only a guard against a hang: what is waited for comes long before, also with the machine busy.
const HUNG: Duration = Duration::from_secs(60);
/// Longer than the watcher takes to tell a change.
const LONG_ENOUGH: Duration = Duration::from_secs(5);

pub(crate) fn git(run: &Run, arguments: &[&str]) -> Result<String, Box<dyn std::error::Error>> {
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
pub(crate) fn opened() -> Result<Run, Box<dyn std::error::Error>> {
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
    while run
        .engine
        .state()
        .outside
        .as_ref()
        .is_none_or(Watched::is_new)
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
        if let EngineEvent::Writing(WritingEvent::FilesChangedOutside(notice)) = event {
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

/// Waits for what a thread of the engine does in its own time, however long the machine takes to let it.
fn until(what: &str, mut holds: impl FnMut() -> Result<bool, Box<dyn std::error::Error>>) -> Test {
    let deadline = Instant::now() + HUNG;
    while !holds()? {
        if Instant::now() > deadline {
            return Err(format!("{what} did not happen").into());
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    Ok(())
}

/// Runs `act` while she goes on typing, so that nothing is told meanwhile however long it takes.
pub(crate) fn while_typing<T>(engine: &Engine, act: impl FnOnce() -> T) -> T {
    let done = AtomicBool::new(false);
    std::thread::scope(|scope| {
        scope.spawn(|| {
            while !done.load(Ordering::Relaxed) {
                engine.still_typing();
                std::thread::sleep(Duration::from_millis(50));
            }
        });
        let acted = act();
        done.store(true, Ordering::Relaxed);
        acted
    })
}

/// Whether the watcher saw the change of `path` and has not told it yet.
fn seen(state: &State, path: &str) -> bool {
    let watched = state.outside.as_ref();
    watched.is_some_and(|watched| watched.has_seen(Path::new(path)))
}

/// Saves `text` over Nora, who held `theirs`, once the watcher has seen that another program wrote it and before it tells it:
/// the state is held from the one to the other.
fn save_once_seen(run: &Run, theirs: &str, text: &str) -> Test {
    let work = Directory::open(&run.engine.work(WORK)?)?;
    let base = store::hash(theirs.as_bytes());
    until("the watcher seeing the change", || {
        run.engine.still_typing();
        let mut state = run.engine.state();
        if !seen(&state, NORA) {
            return Ok(false);
        }
        state
            .store
            .write_inside(&work, Path::new(NORA), text.as_bytes(), &base)
            .map_err(EngineError::from)?;
        Ok(true)
    })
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
            (OutsidePieceKind::Same, " "),
            (OutsidePieceKind::Added, "gris")
        ],
        "a space between what it said and what it says, as CambiosFuera draws them"
    );

    run.engine.take_back_outside(WORK, NORA)?;
    assert_eq!(fs::read_to_string(at(&run, NORA))?, NORA_TEXT);
    nothing_told(&run);
    Ok(())
}

/// The page was given what the other program left, so it has to learn that its text is back.
#[test]
fn the_page_of_a_root_is_told_that_its_text_is_put_back() -> Test {
    let run = opened()?;
    fs::write(at(&run, NORA), NORA_TEXT.replace("azul", "gris"))?;
    told(&run)?;
    run.engine.open_root(WORK, NORA)?;
    assert!(!run.page_told(), "it was given that text");
    run.engine.take_back_outside(WORK, NORA)?;
    assert!(run.page_told());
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

/// How many texts Salud would say cannot be read.
fn said_unreadable(run: &Run) -> usize {
    run.engine.with_unreadable(WORK, Vec::new()).len()
}

/// Another program leaves Nora half written, she is told, and Salud says so.
fn left_half_written(run: &Run) -> Test {
    fs::write(at(run, NORA), "---\ntype: chara")?;
    told(run)?;
    assert_eq!(said_unreadable(run), 1);
    Ok(())
}

/// Salud is asked right after a fix, long before the watcher looks again.
#[test]
fn a_text_put_right_is_at_once_no_longer_said_to_be_unreadable() -> Test {
    let run = opened()?;
    left_half_written(&run)?;
    run.engine.take_back_outside(WORK, NORA)?;
    assert_eq!(said_unreadable(&run), 0, "taken back by her");

    left_half_written(&run)?;
    fs::write(at(&run, NORA), NORA_TEXT)?;
    assert_eq!(said_unreadable(&run), 0, "put right by another program");
    told(&run)?;

    left_half_written(&run)?;
    fs::remove_file(at(&run, NORA))?;
    assert_eq!(said_unreadable(&run), 0, "gone");
    Ok(())
}

#[test]
fn a_text_put_back_before_the_notice_is_made_is_not_told_as_unreadable() -> Test {
    let run = opened()?;
    // Nothing is told while she types, so she has it put back before the notice is made.
    run.engine.still_typing();
    fs::write(at(&run, NORA), "---\ntype: chara")?;
    until("the watcher seeing the change", || {
        run.engine.still_typing();
        Ok(seen(&run.engine.state(), NORA))
    })?;
    while_typing(&run.engine, || run.engine.take_back_outside(WORK, NORA))?;
    nothing_told(&run);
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
fn what_she_saved_before_the_app_was_killed_is_in_a_version_once_it_opens_again() -> Test {
    let run = opened()?;
    she_writes(&run.engine)?;
    let note = (run.engine).create_notebook_entry(WORK, "note", "La marea", None)?;

    opens_again_after_a_kill(&run)?;

    assert_eq!(versions_of(&run, PART_2)?, "Automática\nPrimera\n");
    assert_eq!(versions_of(&run, &note.id)?, "Automática\n");
    Ok(())
}

/// The app was killed after it saved, and she opens the work again: nothing is told, and she closes it.
fn opens_again_after_a_kill(run: &Run) -> Test {
    // What waits for a version is only in memory. Vivarium was still there after it saved, as its index says.
    run.engine.state().store = Store::default();
    let index = at(run, ".vivarium/index.sqlite");
    fs::File::options()
        .write(true)
        .open(index)?
        .set_modified(SystemTime::now())?;
    run.engine.open_work(WORK)?;
    nothing_told(run);
    run.engine.close_work();
    Ok(())
}

fn versions_of(run: &Run, path: &str) -> Result<String, Box<dyn std::error::Error>> {
    git(
        run,
        &["log", "--format=%s", "--", &format!("{WORK}/{path}")],
    )
}

/// The version of its close is the one that will have it.
#[test]
fn a_part_whose_close_is_not_finished_is_in_no_version_when_the_work_opens_again() -> Test {
    let run = opened()?;
    let shown = run.engine.open_branch(WORK, PART_2)?;
    (run.engine).publish_branch(WORK, PART_2, None, &shown.revision, None)?;
    let published = fs::read_to_string(at(&run, PART_2))?;
    assert!(published.contains("2026-12-09"), "{published}");

    opens_again_after_a_kill(&run)?;

    assert_eq!(versions_of(&run, PART_2)?, "Primera\n");
    assert_eq!(fs::read_to_string(at(&run, PART_2))?, published);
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

/// Another program changes part 2 and she is told: what it said before.
fn part_2_changed_outside(run: &Run) -> Result<String, Box<dyn std::error::Error>> {
    let before = fs::read_to_string(at(run, PART_2))?;
    fs::write(at(run, PART_2), before.replace("Me quedo.", "Me voy."))?;
    told(run)?;
    Ok(before)
}

/// She takes part 2 back to what it said `before`: what it holds now is in a version.
fn taken_back_and_kept(run: &Run, before: &str) -> Test {
    let held = fs::read_to_string(at(run, PART_2))?;
    assert_ne!(held, before);

    run.engine.take_back_outside(WORK, PART_2)?;

    assert_eq!(fs::read_to_string(at(run, PART_2))?, before);
    let kept = git(run, &["show", &format!("HEAD~1:{WORK}/{PART_2}")])?;
    assert_eq!(kept, held);
    Ok(())
}

#[test]
fn what_a_text_held_when_it_is_taken_back_is_in_a_version() -> Test {
    let run = opened()?;
    let before = part_2_changed_outside(&run)?;
    // She goes on writing there before she takes it back, or the other program does.
    she_writes(&run.engine)?;
    taken_back_and_kept(&run, &before)?;
    fs::write(at(&run, PART_2), before.replace("Me quedo.", "Me marcho."))?;
    taken_back_and_kept(&run, &before)
}

#[test]
fn a_text_whose_words_cannot_be_kept_is_not_taken_back() -> Test {
    let run = opened()?;
    part_2_changed_outside(&run)?;
    she_writes(&run.engine)?;
    let hers = fs::read_to_string(at(&run, PART_2))?;
    // Another program is at work in the repository.
    fs::write(run.space.path().join(".git/index.lock"), "")?;

    assert!(run.engine.take_back_outside(WORK, PART_2).is_err());

    assert_eq!(fs::read_to_string(at(&run, PART_2))?, hers);
    Ok(())
}

/// What publishing it wrote goes into no version but that of its close.
#[test]
fn a_part_published_since_she_was_told_is_not_taken_back_unkept() -> Test {
    let run = opened()?;
    part_2_changed_outside(&run)?;
    let shown = run.engine.open_branch(WORK, PART_2)?;
    (run.engine).publish_branch(WORK, PART_2, None, &shown.revision, None)?;
    let published = fs::read_to_string(at(&run, PART_2))?;

    assert!(run.engine.take_back_outside(WORK, PART_2).is_err());

    assert_eq!(fs::read_to_string(at(&run, PART_2))?, published);
    Ok(())
}

/// What the editor sends when the first paragraph says `text`.
fn first_says(view: BranchView, text: &str) -> Vec<BlockEdit> {
    let said = BlockEdit::Paragraph {
        id: view.blocks.first().map(|block| block.id().to_owned()),
        runs: vec![Run_ {
            text: text.to_owned(),
            bold: false,
            italic: false,
            strike: false,
            code: false,
            link: None,
        }],
    };
    let mut edits = vec![said];
    edits.extend(view.blocks.into_iter().skip(1).map(Block::unchanged_edit));
    edits
}

/// The author changes the first paragraph of part 2 and it is saved.
pub(crate) fn she_writes(engine: &Engine) -> Test {
    let view = engine.open_branch(WORK, PART_2)?;
    let revision = view.revision.clone();
    let edits = first_says(view, "La marea no espera.");
    engine.save_branch(WORK, PART_2, edits, &revision, false, None)?;
    Ok(())
}

/// What each version of a text of the work says, the newest first.
pub(crate) fn history(run: &Run, path: &str) -> Result<Vec<String>, Box<dyn std::error::Error>> {
    let file = format!("{WORK}/{path}");
    git(run, &["log", "--format=%H", "--", &file])?
        .lines()
        .map(|id| git(run, &["show", &format!("{id}:{file}")]))
        .collect()
}

/// She saves part 2, which is open, and another program writes over it: the two texts.
fn saved_then_written_over(run: &Run) -> Result<[String; 2], Box<dyn std::error::Error>> {
    she_writes(&run.engine)?;
    let hers = fs::read_to_string(at(run, PART_2))?;
    let theirs = hers.replace("La marea no espera.", "La marea ya pasó.");
    fs::write(at(run, PART_2), &theirs)?;
    Ok([theirs, hers])
}

#[test]
fn what_she_saved_goes_into_the_history_before_what_is_left_in_the_open_part() -> Test {
    let run = opened()?;
    let both = saved_then_written_over(&run)?;
    let part_told = || {
        let event = run.events.recv_timeout(TOLD)?;
        Ok(matches!(
            event,
            EngineEvent::Writing(WritingEvent::PartChangedOutside(_))
        ))
    };
    until("the open part being told", part_told)?;
    run.engine.close_work();
    assert_eq!(history(&run, PART_2)?[..2], both);
    Ok(())
}

#[test]
fn the_history_of_an_open_part_written_over_has_each_text_once() -> Test {
    let run = opened()?;
    let first = fs::read_to_string(at(&run, PART_2))?;
    let [theirs, hers] = saved_then_written_over(&run)?;
    told(&run)?;
    run.engine.close_work();
    assert_eq!(history(&run, PART_2)?, [theirs, hers, first]);
    Ok(())
}

#[test]
fn what_she_saved_goes_into_the_history_before_what_she_typed_after_it() -> Test {
    let run = opened()?;
    she_writes(&run.engine)?;
    let saved = fs::read_to_string(at(&run, PART_2))?;
    let view = run.engine.open_branch(WORK, PART_2)?;
    let typed = first_says(view, "La marea vuelve.");
    assert!(run.engine.keep_unsaved_text(WORK, PART_2, typed)?);
    run.engine.close_work();
    let mine = saved.replace("La marea no espera.", "La marea vuelve.");
    assert_eq!(history(&run, PART_2)?[..2], [mine, saved]);
    Ok(())
}

#[test]
fn what_vivarium_does_to_the_work_is_never_told() -> Test {
    let run = opened()?;
    let engine = &run.engine;
    she_writes(engine)?;
    let faro = engine.create_root(WORK, "Place", "Faro", None)?;
    engine.create_root_group(WORK, "Place", "La costa")?;
    let group = "roots/places/la-costa";
    let id = faro.summary.id.clone();
    let faro = engine.move_root_to_group(WORK, "Place", &id, group, &faro.summary.revision)?;
    engine.delete_root(WORK, &faro.summary.id, &faro.summary.revision)?;
    engine.rename_branch(WORK, PART_2, Some("La vuelta"))?;
    engine.archive_branch(WORK, PART_2)?;
    nothing_told(&run);
    engine.close_work();
    engine.open_work(WORK)?;
    nothing_told(&run);
    Ok(())
}

#[test]
fn a_text_she_restores_from_a_version_is_never_told() -> Test {
    let run = opened()?;
    let first = fs::read_to_string(at(&run, PART_2))?;
    she_writes(&run.engine)?;

    let versions = run.engine.branch_versions(WORK, PART_2)?.versions;
    let oldest = &versions.last().ok_or("no version")?.id;
    run.engine.restore_version(WORK, PART_2, oldest)?;

    assert_eq!(fs::read_to_string(at(&run, PART_2))?, first);
    nothing_told(&run);
    Ok(())
}

#[test]
fn a_document_of_the_canon_she_restores_is_never_told() -> Test {
    let run = opened()?;
    let canon = at(&run, "canon/faro.md");
    fs::create_dir_all(at(&run, "canon"))?;
    for text in ["El faro se apaga.\n", "El faro sigue encendido.\n"] {
        fs::write(&canon, text)?;
        told(&run)?;
    }

    let versions = run.engine.canon_versions(WORK, "faro.md")?.versions;
    let oldest = &versions.last().ok_or("no version")?.id;
    run.engine.restore_canon_version(WORK, "faro.md", oldest)?;

    assert_eq!(fs::read_to_string(&canon)?, "El faro se apaga.\n");
    nothing_told(&run);
    Ok(())
}

#[test]
fn a_root_deleted_right_after_another_program_changed_it_stays_deleted_in_the_history() -> Test {
    let run = opened()?;
    let gray = NORA_TEXT.replace("azul", "gris");
    // Nothing is told while she types, so the change is still to be told however long this takes.
    run.engine.still_typing();
    fs::write(at(&run, NORA), &gray)?;
    // The change is seen, and not told yet: she deletes the root meanwhile.
    until("the watcher seeing the change", || {
        run.engine.still_typing();
        Ok(seen(&run.engine.state(), NORA))
    })?;
    // Deleting keeps a copy in a version first, and git takes its time.
    while_typing(&run.engine, || {
        let revision = run.engine.open_root(WORK, NORA)?.summary.revision;
        run.engine.delete_root(WORK, NORA, &revision)
    })?;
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
    // Nothing is told while she types, so the change is still to be told however long this takes.
    run.engine.still_typing();
    fs::write(at(&run, NORA), &gray)?;
    let green = gray.replace("gris", "verde");
    save_once_seen(&run, &gray, &green)?;
    let subjects = || git(&run, &["log", "--format=%s", "--", "tidewater/roots"]);
    until("her words as the last version, after theirs", || {
        let last = git(&run, &["show", &format!("HEAD:{WORK}/{NORA}")])?;
        Ok(last == green && subjects()?.contains("Cambio hecho fuera de Vivarium"))
    })
}

/// Another program writes `theirs` over Nora while git is busy, so the change the watcher has taken out to tell waits its turn:
/// she does `act` with the store meanwhile. It changes part 2 as well, which she does not touch and is told of whatever she does.
fn while_theirs_waits(
    run: &Run,
    theirs: &str,
    act: impl FnOnce(&mut Store, &Directory) -> Test,
) -> Test {
    let work = Directory::open(&run.engine.work(WORK)?)?;
    let part = fs::read_to_string(at(run, PART_2))?;
    let _git_at_work = lock(&run.engine.recording);
    // Nothing is taken out while she types, so both are seen before either is.
    run.engine.still_typing();
    fs::write(at(run, NORA), theirs)?;
    fs::write(at(run, PART_2), part.replace("Me quedo.", "Me voy."))?;
    until("the watcher seeing both changes", || {
        run.engine.still_typing();
        let state = run.engine.state();
        Ok(seen(&state, NORA) && seen(&state, PART_2))
    })?;
    until("the watcher taking them out to tell them", || {
        Ok(!seen(&run.engine.state(), NORA))
    })?;
    act(&mut run.engine.state().store, &work)
}

/// The places the notice names.
fn named(notice: &OutsideNotice) -> Vec<&str> {
    notice.files.iter().map(|file| file.id.as_str()).collect()
}

fn roots_in_the_last_version(run: &Run) -> Result<String, Box<dyn std::error::Error>> {
    git(
        run,
        &["ls-tree", "-r", "--name-only", "HEAD", "tidewater/roots"],
    )
}

#[test]
fn what_she_saves_while_another_programs_change_waits_is_the_last_version() -> Test {
    let run = opened()?;
    let gray = NORA_TEXT.replace("azul", "gris");
    let green = gray.replace("gris", "verde");
    while_theirs_waits(&run, &gray, |store, work| {
        let base = store::hash(gray.as_bytes());
        store
            .write_inside(work, Path::new(NORA), green.as_bytes(), &base)
            .map_err(EngineError::from)?;
        Ok(())
    })?;
    told(&run)?;
    let held = |version: &str| git(&run, &["show", &format!("{version}:{WORK}/{NORA}")]);
    assert_eq!(held("HEAD")?, green);
    assert_eq!(held("HEAD~1")?, gray, "what they wrote is in one before it");
    Ok(())
}

#[test]
fn a_root_deleted_while_another_programs_change_waits_stays_deleted_and_is_not_named() -> Test {
    let run = opened()?;
    let gray = NORA_TEXT.replace("azul", "gris");
    while_theirs_waits(&run, &gray, |store, work| {
        roots::delete(store, work, NORA, &store::hash(gray.as_bytes()))?;
        Ok(())
    })?;
    let notice = told(&run)?;
    assert_eq!(roots_in_the_last_version(&run)?, "");
    assert_eq!(named(&notice), [PART_2]);
    let deleted = run.engine.deleted_files(WORK)?;
    assert_eq!(deleted.len(), 1, "{deleted:?}");
    run.engine.restore_deleted(WORK, NORA)?;
    assert_eq!(fs::read_to_string(at(&run, NORA))?, gray);
    Ok(())
}

#[test]
fn a_text_moved_while_another_programs_change_waits_is_kept_and_told_at_its_new_place() -> Test {
    let run = opened()?;
    let gray = NORA_TEXT.replace("azul", "gris");
    let moved = "roots/places/nora.md";
    while_theirs_waits(&run, &gray, |store, work| {
        store.move_inside(work, Path::new(NORA), Path::new(moved))?;
        Ok(())
    })?;
    let notice = told(&run)?;
    assert_eq!(
        roots_in_the_last_version(&run)?,
        format!("{WORK}/{moved}\n")
    );
    assert_eq!(named(&notice), [PART_2, moved]);
    let deleted = run.engine.deleted_files(WORK)?;
    assert!(deleted.is_empty(), "{deleted:?}");
    nothing_told(&run);
    Ok(())
}

/// The app reads the tree again after it adds a part, moves one or edits the outline: it opens the work that is open.
#[test]
fn what_she_was_told_can_still_be_looked_at_and_taken_back_once_the_tree_is_read_again() -> Test {
    let run = opened()?;
    fs::write(at(&run, NORA), NORA_TEXT.replace("azul", "gris"))?;
    fs::write(at(&run, PART_2), [0xff, 0xfe])?;
    assert_eq!(told(&run)?.files.len(), 2);
    let health_says_so = || {
        let findings = run.engine.with_unreadable(WORK, Vec::new());
        matches!(&findings[..], [HealthFinding::Unreadable { id, .. }] if id == PART_2)
    };
    assert!(health_says_so());

    run.engine.open_work(WORK)?;
    assert!(health_says_so());
    assert_eq!(run.engine.outside_passages(WORK, NORA)?.len(), 1);
    run.engine.take_back_outside(WORK, NORA)?;
    assert_eq!(fs::read_to_string(at(&run, NORA))?, NORA_TEXT);
    nothing_told(&run);
    Ok(())
}

#[test]
fn what_vivarium_does_once_the_space_is_opened_again_is_never_told() -> Test {
    let run = opened()?;
    run.engine.open_space(run.space.path());
    run.engine.open_work(WORK)?;
    she_writes(&run.engine)?;
    nothing_told(&run);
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

/// Git records what another program left with the work's files free: her save is taken meanwhile.
#[test]
fn a_save_is_taken_while_git_records_what_another_program_left() -> Test {
    let run = opened()?;
    let changed = fs::read_to_string(at(&run, PART_1))?.replace('\n', "\n\nDe fuera.\n");
    let (file, engine) = (at(&run, PART_1), run.engine.clone());

    let (written, saved) = while_git_waits(
        (run.space.path(), "commit-tree"),
        move || fs::write(file, changed),
        move || she_writes(&engine).map_err(|error| error.to_string()),
    )?;

    written?;
    saved?;
    assert!(told(&run)?.kept);
    Ok(())
}
