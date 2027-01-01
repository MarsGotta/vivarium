//! Another folder becomes the author space, or the space goes to another folder, with a part of a work open and just saved.

use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::mpsc;

use crate::base::locks::lock;
use crate::engine::{Engine, EngineEvent};
use crate::library::event::LibraryEvent;
use crate::library::payload::{SpaceStatus, WorkSummary};
use crate::roots::api::tests::properties::{PART_2, WORK, copy};
use crate::text::payload::{Block, BlockEdit, Run};
use crate::tree::draft::TreeDraft;

type Test = Result<(), Box<dyn Error>>;

const TYPED: &str = "Y Nora sigue contando.";

struct Desk {
    engine: Engine,
    inbox: mpsc::Receiver<EngineEvent>,
    space: PathBuf,
    folder: tempfile::TempDir,
}

/// The app on a space that keeps versions, with a part open where she has just written.
fn writing() -> Result<Desk, Box<dyn Error>> {
    let folder = tempfile::tempdir()?;
    let space = fs::canonicalize(folder.path())?.join("Space");
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/tidewater-space");
    copy(&fixtures, &space)?;
    let (events, inbox) = mpsc::channel();
    let engine = Engine::start(events, || "2026-12-30T10:00:00Z".to_owned())?;
    engine.restore_space(folder.path().join("settings.json"), Some(&space));
    engine.start_versions()?;
    engine.open_work(WORK)?;
    engine.serve_work(WORK);
    let shown = engine.open_branch(WORK, PART_2)?;
    let typed = BlockEdit::Paragraph {
        id: None,
        runs: vec![Run {
            text: TYPED.to_owned(),
            ..Run::default()
        }],
    };
    let blocks = shown.blocks.into_iter().map(Block::unchanged_edit);
    let blocks = blocks.chain([typed]).collect();
    engine.save_branch(WORK, PART_2, blocks, &shown.revision, false, None)?;
    Ok(Desk {
        engine,
        inbox,
        space,
        folder,
    })
}

/// The part as the last version of the space at `space` has it.
fn last_version(space: &Path) -> Result<String, Box<dyn Error>> {
    let shown = Command::new("git")
        .args(["show", &format!("HEAD:{WORK}/{PART_2}")])
        .current_dir(space)
        .output()?;
    Ok(String::from_utf8(shown.stdout)?)
}

/// The windows are told to leave what they had open, and the engine has nothing of it.
fn left(desk: &Desk) {
    assert_eq!(desk.engine.open_place(), None);
    assert!(lock(&desk.engine.state).outside.is_none());
    let told = |event: EngineEvent| matches!(event, EngineEvent::Library(LibraryEvent::Space));
    assert!(desk.inbox.try_iter().any(told), "no window is told");
}

#[test]
fn what_she_saved_is_in_a_version_of_its_space_when_another_one_opens() -> Test {
    let desk = writing()?;
    let other = desk.folder.path().join("Other");
    fs::create_dir_all(&other)?;
    fs::write(
        other.join("vivarium.yml"),
        "vivarium: 1\nkind: author-space\n",
    )?;
    desk.engine.change_space(&other.to_string_lossy())?;
    assert!(last_version(&desk.space)?.contains(TYPED));
    left(&desk);
    Ok(())
}

#[test]
fn the_windows_are_told_when_the_space_leaves_icloud() -> Test {
    let desk = writing()?;
    let moved = desk.space.with_file_name("Moved");
    desk.engine
        .move_space_out_of_icloud(&moved.to_string_lossy())?;
    assert!(last_version(&moved)?.contains(TYPED));
    left(&desk);
    Ok(())
}

#[test]
fn the_library_and_the_trees_left_for_later_go_with_the_space_when_it_moves() -> Test {
    let desk = writing()?;
    let SpaceStatus::Space { works, .. } = desk.engine.space_status() else {
        return Err("no space".into());
    };
    // One that came later is offered, not added.
    copy(&desk.space.join(WORK), &desk.space.join("later"))?;
    let draft: TreeDraft = serde_json::from_value(serde_json::json!({
        "id": "d1f6c02f-46a9-4c55-834c-ea4ba68c6090",
        "details": {"name": "Otra marea", "kitId": "long-form-narrative", "form": "serial"},
        "turns": [], "roots": [], "authored": ["premise"],
        "zeed": {"premise": "Nora vuelve.", "centralProblem": "", "intention": ""}
    }))?;
    desk.engine.save_tree_draft(&draft)?;
    let moved = desk.space.with_file_name("Moved");
    desk.engine
        .move_space_out_of_icloud(&moved.to_string_lossy())?;
    let SpaceStatus::Space { works: now, .. } = desk.engine.space_status() else {
        return Err("no space".into());
    };
    assert_eq!(ids(&now), ids(&works));
    let drafts = desk.engine.new_tree_options()?.drafts;
    assert_eq!(drafts.len(), 1, "the tree left for later is not offered");
    Ok(())
}

#[test]
fn a_tree_left_for_later_keeps_the_day_it_was_left() -> Test {
    let desk = writing()?;
    let draft: TreeDraft = serde_json::from_value(serde_json::json!({
        "id": "d1f6c02f-46a9-4c55-834c-ea4ba68c6090",
        "details": {"name": "Otra marea", "kitId": "long-form-narrative", "form": "serial"},
        "turns": [], "roots": [],
        "zeed": {"premise": "Nora vuelve.", "centralProblem": "", "intention": ""}
    }))?;
    desk.engine.save_tree_draft(&draft)?;
    let kept = desk.engine.new_tree_options()?.drafts;
    assert_eq!(serde_json::to_value(&kept[0])?["saved"], "2026-12-30");
    Ok(())
}

/// The folder is where she asked: that the app cannot write down where it is now is not a move that failed.
#[test]
fn a_move_whose_record_cannot_be_kept_is_still_a_move() -> Test {
    let desk = writing()?;
    let settings = desk.folder.path().join("settings.json");
    fs::remove_file(&settings).ok();
    fs::create_dir(&settings)?;
    let moved = desk.space.with_file_name("Moved");
    desk.engine
        .move_space_out_of_icloud(&moved.to_string_lossy())?;
    left(&desk);
    Ok(())
}

fn ids(works: &[WorkSummary]) -> Vec<&str> {
    works.iter().map(|work| work.id.as_str()).collect()
}
