//! What the author does with a whole tree from the library, on a real author space: it changes only what she asked,
//! it goes whole or it does not go, and it can be taken back.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use crate::base::error::EngineError;
use crate::base::locks::lock;
use crate::engine::{Engine, Services, Trash};
use crate::library::add_tree::{ComeIn, FolderUse};
use crate::library::payload::{SpaceStatus, WorkSummary};
use crate::phone::api::tests::sync;
use crate::store::whole_tree;
use crate::team::api::room::Lane;
use crate::team::api::tests::tool_server::{PART_2, Run, Test, WORK, opened, started};
use crate::team::runs::MonitoredRun;
use crate::text::payload::Block;
use crate::tree::payload::TreeState;
use crate::writing::api::tests::support::answered;

type Files = Vec<(PathBuf, Vec<u8>)>;

fn works(status: SpaceStatus) -> Vec<WorkSummary> {
    match status {
        SpaceStatus::Space { works, .. } => works,
        _ => Vec::new(),
    }
}

fn listed(run: &Run) -> Vec<WorkSummary> {
    works(run.engine.space_status())
}

fn index(run: &Run) -> io::Result<String> {
    fs::read_to_string(run.space.path().join(WORK).join("index.md"))
}

fn files(folder: &Path) -> io::Result<Files> {
    let mut found = Vec::new();
    for entry in fs::read_dir(folder)? {
        let path = entry?.path();
        if path.is_dir() {
            found.extend(files(&path)?);
        } else {
            found.push((path.clone(), fs::read(&path)?));
        }
    }
    found.sort();
    Ok(found)
}

/// A tree that is not Vivarium's yet: the files of one, put there by hand.
fn a_tree_by_hand(at: &Path) -> io::Result<()> {
    fs::create_dir_all(at.join("branches"))?;
    fs::create_dir_all(at.join("roots/places"))?;
    fs::write(
        at.join("index.md"),
        "---\nokf_version: \"0.3\"\ntitle: Faro\n---\n",
    )?;
    fs::write(at.join("zeed.md"), "Una noche en el faro.\n")?;
    fs::write(
        at.join("branches/uno.md"),
        "---\ntype: Branch\nx-vivarium-level: part\nx-vivarium-order: 1\n---\n\nNora sube.\n",
    )
}

#[test]
fn a_tree_says_its_state_and_everything_else_stays() -> Test {
    let run = started()?;
    let before = index(&run)?;
    let first = &listed(&run)[0];
    assert_eq!((first.state, first.begun), (None, true));

    let now = works(
        run.engine
            .set_tree_state(WORK, Some(TreeState::Reviewing))?,
    );
    assert_eq!(
        (now[0].state, now[0].begun),
        (Some(TreeState::Reviewing), false)
    );
    assert_eq!(
        index(&run)?.replace("x-vivarium-state: \"en-revision\"\n", ""),
        before
    );

    // One write after another, and the parts still open: nothing was left half done.
    run.engine.set_tree_state(WORK, Some(TreeState::Paused))?;
    run.engine.open_branch(WORK, PART_2)?;
    run.engine.set_tree_state(WORK, None)?;
    assert_eq!(index(&run)?, before);
    Ok(())
}

#[test]
fn a_tree_put_away_keeps_its_state_its_folder_and_its_day() -> Test {
    let run = started()?;
    run.engine.set_tree_state(WORK, Some(TreeState::Paused))?;

    let away = &works(run.engine.archive_tree(WORK, true, None)?)[0];
    assert!(away.archived);
    assert_eq!(away.archived_on.as_deref(), Some("2026-12-09"));
    assert_eq!(away.state, Some(TreeState::Paused));

    assert!(!works(run.engine.archive_tree(WORK, false, None)?)[0].archived);
    let again = &works(run.engine.archive_tree(WORK, true, Some("2026-12-02"))?)[0];
    assert_eq!(again.archived_on.as_deref(), Some("2026-12-02"));
    Ok(())
}

#[test]
fn a_tree_changes_its_name_and_not_its_folder() -> Test {
    let run = started()?;
    let named = &works(run.engine.rename_tree(WORK, "  Mareas: dos  ")?)[0];
    assert_eq!(
        (named.id.as_str(), named.title.as_str()),
        (WORK, "Mareas: dos")
    );
    for wrong in ["", "  ", "Ma\nreas"] {
        assert!(run.engine.rename_tree(WORK, wrong).is_err());
    }
    assert_eq!(listed(&run)[0].title, "Mareas: dos");
    Ok(())
}

/// A tree takes its folder from its name, and what is in some folders of a space is hers and outside Vivarium: it goes to no copy, and
/// nothing says so. Such a name is taken, whether the folder is there or not.
#[test]
fn a_new_tree_never_takes_a_folder_that_stays_outside_vivarium() -> Test {
    let run = started()?;
    for name in ["Marca", "¡Redes!", "Voice"] {
        let mut draft = sync::a_new_tree();
        draft.details.name = name.to_owned();
        let before = files(run.space.path())?;
        let made = run.engine.create_tree(&draft);
        assert!(matches!(made, Err(EngineError::FolderTaken)), "{name}");
        assert_eq!(files(run.space.path())?, before, "{name}");
    }
    Ok(())
}

#[test]
fn a_tree_goes_to_the_trash_whole_and_comes_back_as_it_was() -> Test {
    let (run, trash) = (started()?, tempfile::tempdir()?);
    run.engine.open_branch(WORK, PART_2)?;
    let folder = run.space.path().join(WORK);
    let before = files(&folder)?;

    let left = works(throw_away(&run, trash.path())?);
    let missing = listed(&run);
    assert_eq!((left.len(), missing.len(), folder.exists()), (0, 0, false));

    let back = works(run.engine.restore_trashed_tree()?);
    assert_eq!(back[0].id, WORK);
    let now = files(&folder)?;
    assert!(before.iter().all(|file| now.contains(file)));
    assert!(run.engine.restore_trashed_tree().is_err());
    Ok(())
}

/// Sends the tree to a folder that stands for the Trash.
fn throw_away(run: &Run, trash: &Path) -> Result<SpaceStatus, EngineError> {
    let at = trash.join(WORK);
    hand_trash(
        &run.engine,
        Box::new(move |tree| {
            fs::rename(tree, &at)?;
            Ok(at.clone())
        }),
    );
    run.engine.trash_tree(WORK)
}

fn hand_trash(engine: &Engine, trash: Trash) {
    engine.hand_services(Services {
        trash: Some(trash),
        ..Services::default()
    });
}

#[test]
fn a_tree_goes_to_the_trash_without_waiting_for_a_preference_run() -> Test {
    let (run, trash) = (opened()?, tempfile::tempdir()?);
    lock(&run.engine.server)
        .runs
        .keep(Lane::Review, MonitoredRun::in_progress_for_test());
    assert!(matches!(
        throw_away(&run, trash.path()),
        Err(EngineError::Busy)
    ));
    drop(lock(&run.engine.server).runs.take(&Lane::Review));
    lock(&run.engine.server)
        .runs
        .keep(Lane::Lessons, MonitoredRun::in_progress_for_test());

    throw_away(&run, trash.path())?;

    assert!(lock(&run.engine.server).runs.of(&Lane::Lessons).is_none());
    Ok(())
}

#[test]
fn without_a_trash_no_tree_goes() -> Test {
    let run = started()?;
    assert!(matches!(
        run.engine.trash_tree(WORK),
        Err(EngineError::Io(_))
    ));
    assert_eq!(listed(&run)[0].id, WORK);
    assert!(run.space.path().join(WORK).join("index.md").exists());
    Ok(())
}

#[test]
fn a_tree_that_cannot_go_stays_whole_and_in_the_library() -> Test {
    let run = started()?;
    let before = files(&run.space.path().join(WORK))?;
    hand_trash(
        &run.engine,
        Box::new(|_| Err(io::Error::other("a file is open"))),
    );

    let refused = run.engine.trash_tree(WORK);

    assert!(refused.is_err());
    assert_eq!(listed(&run)[0].id, WORK);
    let now = files(&run.space.path().join(WORK))?;
    assert!(before.iter().all(|file| now.contains(file)));
    Ok(())
}

#[test]
fn nothing_takes_the_place_of_a_folder_that_is_there() -> Test {
    let (run, trash) = (started()?, tempfile::tempdir()?);
    throw_away(&run, trash.path())?;
    fs::create_dir(run.space.path().join(WORK))?;
    fs::write(run.space.path().join(WORK).join("mine.md"), "Mine.\n")?;

    assert!(matches!(
        run.engine.restore_trashed_tree(),
        Err(EngineError::FolderTaken)
    ));

    assert_eq!(files(&run.space.path().join(WORK))?.len(), 1);
    assert!(trash.path().join(WORK).join("index.md").exists());
    Ok(())
}

#[test]
fn a_folder_that_appears_is_offered_with_what_it_holds_and_not_added() -> Test {
    let run = started()?;
    listed(&run);
    let space = run.space.path();
    a_tree_by_hand(&space.join("faro"))?;
    fs::create_dir_all(space.join("sueltos"))?;
    fs::write(space.join("sueltos/nota.txt"), "Una nota.\n")?;
    fs::create_dir_all(space.join("skills"))?;

    assert_eq!(listed(&run).len(), 1);
    let offers = run.engine.folder_offers()?;
    let said: Vec<_> = offers
        .iter()
        .map(|one| (one.name.as_str(), one.can))
        .collect();
    assert_eq!(
        said,
        [("faro", FolderUse::Tree), ("sueltos", FolderUse::Unknown)]
    );
    assert!(offers[0].holds.zeed && offers[0].holds.texts.is_some());
    assert_eq!(offers[1].holds.files, 1);
    Ok(())
}

#[test]
fn a_folder_that_is_a_tree_is_added_as_it_is() -> Test {
    let run = started()?;
    listed(&run);
    let space = run.space.path();
    a_tree_by_hand(&space.join("faro"))?;
    let before = files(&space.join("faro"))?;

    let now = works(run.engine.add_tree("faro")?);

    assert_eq!((now.len(), listed(&run).len()), (2, 2));
    assert_eq!(files(&space.join("faro"))?, before);
    assert!(run.engine.add_tree("skills").is_err());
    Ok(())
}

/// A folder with an index somebody made of it, and the author's bible and manuscript as they were, is not a tree yet.
#[test]
fn a_folder_with_a_bible_and_an_index_is_offered_and_not_listed() -> Test {
    let run = started()?;
    let folder = run.space.path().join("faro");
    a_tree_by_hand(&folder)?;
    fs::create_dir(folder.join("biblia"))?;
    fs::write(folder.join("biblia/01-iris.md"), "# Iris\n")?;

    assert_eq!(listed(&run).len(), 1);

    let offers = run.engine.folder_offers()?;
    assert_eq!(offers.len(), 1);
    assert_eq!((offers[0].can, offers[0].whole), (FolderUse::Import, true));
    Ok(())
}

#[test]
fn a_folder_from_outside_comes_in_copied_and_never_over_another() -> Test {
    let (run, downloads) = (started()?, tempfile::tempdir()?);
    let outside = downloads.path().join("faro");
    a_tree_by_hand(&outside)?;
    let before = files(&outside)?;
    let path = outside.to_string_lossy();

    let seen = run.engine.look_at_folder(&path)?;
    assert_eq!((seen.outside, seen.known), (true, false));
    assert_eq!(seen.offer.can, FolderUse::Tree);

    assert_eq!(run.engine.bring_folder(&path, ComeIn::Copy)?.folder, "faro");
    assert!(run.engine.bring_folder(&path, ComeIn::Move).is_err());
    assert_eq!(files(&outside)?, before);
    Ok(())
}

/// A copy takes as long as the folder is large: a save is taken meanwhile.
#[test]
fn a_save_is_taken_while_a_folder_is_copied_in() -> Test {
    let (run, downloads) = (started()?, tempfile::tempdir()?);
    let outside = downloads.path().join("faro");
    a_tree_by_hand(&outside)?;
    let view = run.engine.open_branch(WORK, PART_2)?;
    let (copied, reached) = mpsc::channel();
    let (go_on, held) = mpsc::channel::<()>();
    let (bringing, path) = (run.engine.clone(), outside.to_string_lossy().into_owned());
    let brought = thread::spawn(move || {
        whole_tree::on_copied(move || {
            let _ = copied.send(());
            let _ = held.recv();
        });
        bringing.bring_folder(&path, ComeIn::Copy)
    });
    reached.recv_timeout(Duration::from_secs(5))?;

    let saving = run.engine.clone();
    let saved = answered(move || {
        let edits = view.blocks.into_iter().map(Block::unchanged_edit).collect();
        saving.save_branch(WORK, PART_2, edits, &view.revision, false, None)
    })?;
    drop(go_on);

    saved?;
    let offer = brought.join().map_err(|_| "the copy ended badly")??;
    assert_eq!(offer.folder, "faro");
    Ok(())
}

#[test]
fn a_folder_from_outside_can_be_moved_whole() -> Test {
    let (run, downloads) = (started()?, tempfile::tempdir()?);
    let outside = downloads.path().join("faro");
    a_tree_by_hand(&outside)?;
    let texts = |folder: &Path| -> io::Result<Vec<Vec<u8>>> {
        Ok(files(folder)?.into_iter().map(|(_, bytes)| bytes).collect())
    };
    let before = texts(&outside)?;

    run.engine
        .bring_folder(&outside.to_string_lossy(), ComeIn::Move)?;

    assert!(!outside.exists());
    assert_eq!(texts(&run.space.path().join("faro"))?, before);
    Ok(())
}

#[test]
fn a_folder_that_is_not_one_to_add_says_so() -> Test {
    let run = started()?;
    listed(&run);
    let space = run.space.path();
    assert!(run.engine.look_at_folder(&space.to_string_lossy()).is_err());
    let inside = space.join(WORK).join("branches");
    assert!(
        run.engine
            .look_at_folder(&inside.to_string_lossy())
            .is_err()
    );
    let known = run
        .engine
        .look_at_folder(&space.join(WORK).to_string_lossy())?;
    assert!(known.known && !known.outside);
    Ok(())
}
