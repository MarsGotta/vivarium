//! Scenes through the engine on a real author space: the ids that appear when the author first refers
//! to a scene, the split, the join, the data in the marker, the reads the agents have, and that
//! nothing the author wrote moves.

use std::fs;

use serde_json::{Value, json};

use super::lock;
use super::tool_server_tests::{PART_1, PART_2, Run, Test, WORK, opened, text};
use crate::error::EngineError;
use crate::payload::{Block, BlockEdit, BranchView};
use crate::scenes::{SceneAction, SceneData, SceneReceipt};

fn path(run: &Run, part: &str) -> std::path::PathBuf {
    run.space.path().join(WORK).join(part)
}

fn source(run: &Run, part: &str) -> Result<String, Box<dyn std::error::Error>> {
    Ok(fs::read_to_string(path(run, part))?)
}

fn ask(run: &Run, name: &str, arguments: Value) -> Result<Value, Box<dyn std::error::Error>> {
    let vivarium = lock(&run.engine.server)
        .vivarium
        .clone()
        .ok_or("no serving work")?;
    let object = arguments.as_object().cloned().unwrap_or_default();
    let answer = vivarium.try_tool(name, object);
    let said = text(&answer);
    assert_ne!(answer.is_error, Some(true), "{name}: {said}");
    Ok(serde_json::from_str(&said)?)
}

fn block_id(block: &Block) -> String {
    match block {
        Block::Paragraph { id, .. } | Block::Fixed { id, .. } => id.clone(),
    }
}

/// The part opened, split after its first paragraph: the scenes it has now.
fn split_first(run: &Run) -> Result<BranchView, Box<dyn std::error::Error>> {
    let view = run.engine.open_branch(WORK, PART_2)?;
    let first = block_id(view.blocks.first().ok_or("no block")?);
    run.engine.scene_action(
        WORK,
        PART_2,
        &view.revision,
        SceneAction::SplitAfter { block: first },
    )?;
    Ok(run.engine.open_branch(WORK, PART_2)?)
}

/// The same blocks as the editor would send them back, with `word` put in the first paragraph.
fn edits_with(view: &BranchView, from: &str, to: &str) -> Vec<BlockEdit> {
    view.blocks
        .iter()
        .map(|block| match block {
            Block::Paragraph { id, runs } => {
                let mut runs = runs.clone();
                if let Some(first) = runs.first_mut() {
                    first.text = first.text.replacen(from, to, 1);
                }
                BlockEdit::Paragraph {
                    id: Some(id.clone()),
                    runs,
                }
            }
            Block::Fixed { id, text, .. } => BlockEdit::Fixed {
                id: id.clone(),
                text: text.clone(),
            },
        })
        .collect()
}

/// The text with no marker, no scene break and no blank line: what the author wrote, line by line.
fn prose_lines(text: &str) -> Vec<&str> {
    text.lines()
        .filter(|line| {
            !line.trim().is_empty() && !line.starts_with("<!-- scene:") && *line != "* * *"
        })
        .collect()
}

#[test]
fn a_part_with_two_unmarked_breaks_is_three_scenes_and_nothing_is_written_to_list_them() -> Test {
    let run = opened()?;
    let before = source(&run, PART_2)?;
    fs::write(
        path(&run, PART_2),
        before
            .replace("—Me quedo.\n", "—Me quedo.\n\n* * *\n")
            .replace("El faro seguía", "* * *\n\nEl faro seguía"),
    )?;
    run.open_work()?;
    let marked = source(&run, PART_2)?;
    let listed = run.engine.work_scenes("tidewater")?;
    let part = listed
        .parts
        .iter()
        .find(|p| p.branch_id == PART_2)
        .ok_or("no part")?;
    assert_eq!(part.scenes.len(), 3);
    assert!(part.scenes.iter().all(|scene| scene.id.is_none()));
    assert_eq!(source(&run, PART_2)?, marked, "listing writes nothing");
    assert_eq!(
        listed
            .kinds
            .iter()
            .map(|k| k.id.as_str())
            .collect::<Vec<_>>(),
        ["conversation", "intimacy", "fight", "eve", "memory"]
    );
    Ok(())
}

#[test]
fn the_first_split_gives_every_scene_an_id_and_changes_only_the_markers() -> Test {
    let run = opened()?;
    let before = source(&run, PART_2)?;
    let view = run.engine.open_branch(WORK, PART_2)?;
    assert_eq!(view.scenes.len(), 1);
    let third = block_id(view.blocks.get(2).ok_or("no third block")?);
    let receipt = run.engine.scene_action(
        WORK,
        PART_2,
        &view.revision,
        SceneAction::SplitAfter { block: third },
    )?;
    let after = source(&run, PART_2)?;
    assert_ne!(after, before);
    assert_eq!(
        prose_lines(&after),
        prose_lines(&before),
        "only markers and the break were added"
    );
    let reopened = run.engine.open_branch(WORK, PART_2)?;
    assert_eq!(reopened.scenes.len(), 2);
    assert!(reopened.scenes.iter().all(|scene| scene.id.is_some()));
    assert_eq!(reopened.scenes[1].id, receipt.started);
    assert_eq!(reopened.revision, receipt.revision);
    // The editor keeps every scene marker and break as read-only blocks.
    let fixed = reopened
        .blocks
        .iter()
        .filter(|b| matches!(b, Block::Fixed { .. }))
        .count();
    assert_eq!(fixed, 2);
    Ok(())
}

#[test]
fn the_data_of_a_scene_is_written_in_its_marker_and_the_ids_do_not_move() -> Test {
    let run = opened()?;
    let view = split_first(&run)?;
    let ids: Vec<_> = view.scenes.iter().map(|s| s.id.clone()).collect();
    let data = SceneData {
        when: Some("2026-11-15 20:30".to_owned()),
        place: Some("El muelle".to_owned()),
        present: vec!["Iris".to_owned(), "Nora".to_owned()],
        kind: Some("conversation".to_owned()),
    };
    run.engine.scene_action(
        WORK,
        PART_2,
        &view.revision,
        SceneAction::Set { scene: 1, data },
    )?;
    let view = run.engine.open_branch(WORK, PART_2)?;
    assert_eq!(
        view.scenes.iter().map(|s| s.id.clone()).collect::<Vec<_>>(),
        ids
    );
    assert_eq!(view.scenes[1].place.as_deref(), Some("El muelle"));
    assert_eq!(view.scenes[1].present, ["Iris", "Nora"]);
    assert!(source(&run, PART_2)?.contains("present: Iris, Nora"));
    Ok(())
}

#[test]
fn the_ids_and_the_data_survive_an_edit_of_the_prose_and_a_reopening() -> Test {
    let run = opened()?;
    let view = split_first(&run)?;
    let ids: Vec<_> = view.scenes.iter().map(|s| s.id.clone()).collect();
    let data = SceneData {
        when: Some("la víspera".to_owned()),
        place: None,
        present: Vec::new(),
        kind: None,
    };
    run.engine.scene_action(
        WORK,
        PART_2,
        &view.revision,
        SceneAction::Set { scene: 1, data },
    )?;
    let view = run.engine.open_branch(WORK, PART_2)?;
    let edits = edits_with(&view, "El muelle", "El muelle viejo");
    run.engine
        .save_branch(WORK, PART_2, edits, &view.revision, false, None)?;
    let again = run.engine.open_branch(WORK, PART_2)?;
    assert_eq!(
        again
            .scenes
            .iter()
            .map(|s| s.id.clone())
            .collect::<Vec<_>>(),
        ids
    );
    assert_eq!(again.scenes[1].when.as_deref(), Some("la víspera"));
    assert!(source(&run, PART_2)?.contains("El muelle viejo olía"));
    Ok(())
}

#[test]
fn joining_two_scenes_gives_back_one_scene_with_the_earlier_id() -> Test {
    let run = opened()?;
    let split = split_first(&run)?;
    let kept = split.scenes[0].id.clone();
    run.engine.scene_action(
        WORK,
        PART_2,
        &split.revision,
        SceneAction::Join { scene: 1 },
    )?;
    let joined = run.engine.open_branch(WORK, PART_2)?;
    assert_eq!(joined.scenes.len(), 1);
    assert_eq!(joined.scenes[0].id, kept);
    assert!(!source(&run, PART_2)?.contains("* * *"));
    Ok(())
}

#[test]
fn an_action_over_a_file_that_changed_outside_writes_nothing() -> Test {
    let run = opened()?;
    let view = run.engine.open_branch(WORK, PART_2)?;
    let outside = format!("{}\nOtra línea.\n", source(&run, PART_2)?);
    fs::write(path(&run, PART_2), &outside)?;
    let refused = run
        .engine
        .scene_action(WORK, PART_2, &view.revision, SceneAction::Ensure);
    assert!(refused.is_err());
    assert_eq!(source(&run, PART_2)?, outside);
    Ok(())
}

#[test]
fn the_agents_list_the_scenes_with_their_data() -> Test {
    let run = opened()?;
    let view = split_first(&run)?;
    let data = SceneData {
        when: Some("la víspera".to_owned()),
        place: None,
        present: vec!["Nora".to_owned()],
        kind: Some("eve".to_owned()),
    };
    run.engine.scene_action(
        WORK,
        PART_2,
        &view.revision,
        SceneAction::Set { scene: 1, data },
    )?;
    run.open_work()?;
    let listed = ask(&run, "list_scenes", json!({ "branch": PART_2 }))?;
    let scenes = &listed["parts"][0]["scenes"];
    assert_eq!(scenes.as_array().map(Vec::len), Some(2));
    assert_eq!(scenes[1]["when"], "la víspera");
    assert_eq!(scenes[1]["kind"], "eve");
    // A part nobody marked is listed with no ids and writes nothing.
    let plain = ask(&run, "list_scenes", json!({ "branch": PART_1 }))?;
    assert_eq!(plain["parts"][0]["scenes"][0]["id"], Value::Null);
    Ok(())
}

#[test]
fn the_agents_read_one_scene_by_id_or_by_its_place_in_the_part() -> Test {
    let run = opened()?;
    split_first(&run)?;
    run.open_work()?;
    let listed = ask(&run, "list_scenes", json!({ "branch": PART_2 }))?;
    let id = listed["parts"][0]["scenes"][1]["id"]
        .as_str()
        .ok_or("no id")?
        .to_owned();
    let read = ask(&run, "read_scene", json!({ "scene": id }))?;
    assert!(
        read["text"]
            .as_str()
            .is_some_and(|t| t.contains("Cuando la campana"))
    );
    assert_eq!(read["previous"]["index"], 0);
    let by_place = ask(&run, "read_scene", json!({ "branch": PART_2, "index": 0 }))?;
    assert!(
        by_place["text"]
            .as_str()
            .is_some_and(|t| t.starts_with("El muelle olía"))
    );
    Ok(())
}

#[test]
fn a_version_of_the_part_gives_back_one_scene_by_its_id() -> Test {
    let run = super::tool_server_tests::started()?;
    let init = std::process::Command::new("git")
        .args(["init", "-q"])
        .current_dir(run.space.path())
        .status()?;
    assert!(init.success());
    run.open_work()?;
    let view = split_first(&run)?;
    run.engine.record_version();
    let id = view.scenes[1].id.clone().ok_or("no id")?;
    let versions = run.engine.branch_versions(WORK, PART_2)?;
    let version = versions.versions.first().ok_or("no version")?;
    let scene = run
        .engine
        .scene_version_text(WORK, PART_2, &version.id, &id)?;
    assert!(!scene.blocks.is_empty());
    assert!(
        run.engine
            .scene_version_text(WORK, PART_2, &version.id, "nope")
            .is_err()
    );
    Ok(())
}

#[test]
fn a_branch_or_scene_named_outside_the_work_is_refused_everywhere() -> Test {
    let run = opened()?;
    split_first(&run)?;
    run.open_work()?;
    let vivarium = lock(&run.engine.server)
        .vivarium
        .clone()
        .ok_or("no serving work")?;
    for bad in [
        "../vivarium.yml",
        "/etc/passwd",
        "branches/../../vivarium.yml",
        "branches/ep3-harvest-festival/../../../vivarium.yml",
    ] {
        for (tool, arguments) in [
            ("list_scenes", json!({ "branch": bad })),
            ("read_scene", json!({ "branch": bad, "index": 0 })),
            ("read_scene", json!({ "scene": bad })),
        ] {
            let answer =
                vivarium.try_tool(tool, arguments.as_object().cloned().unwrap_or_default());
            assert_eq!(answer.is_error, Some(true), "{tool} accepted {bad}");
        }
        assert!(
            run.engine.scene_version_text(WORK, bad, "x", "y").is_err(),
            "version of {bad}"
        );
        let view = run.engine.open_branch(WORK, PART_2)?;
        assert!(
            run.engine
                .scene_action(WORK, bad, &view.revision, SceneAction::Ensure)
                .is_err(),
            "action on {bad}"
        );
    }
    Ok(())
}

#[test]
fn a_review_of_one_part_cannot_list_or_read_the_scenes_of_another() -> Test {
    let run = opened()?;
    split_first(&run)?;
    run.open_work()?;
    let whole = lock(&run.engine.server)
        .vivarium
        .clone()
        .ok_or("no serving work")?;
    let reviewing = whole.reviewing(PART_1).ok_or("no review server")?;
    let call = |tool: &str, arguments: Value| {
        reviewing.try_tool(tool, arguments.as_object().cloned().unwrap_or_default())
    };
    let listed: Value = serde_json::from_str(&text(&call("list_scenes", json!({}))))?;
    let branches: Vec<_> = listed["parts"]
        .as_array()
        .ok_or("no parts")?
        .iter()
        .map(|p| p["branch"].clone())
        .collect();
    assert_eq!(
        branches,
        [json!(PART_1)],
        "only the reviewed part is listed"
    );
    assert_eq!(
        call("list_scenes", json!({ "branch": PART_2 })).is_error,
        Some(true)
    );
    assert_eq!(
        call("read_scene", json!({ "branch": PART_2, "index": 0 })).is_error,
        Some(true)
    );
    let other = ask(&run, "list_scenes", json!({ "branch": PART_2 }))?;
    let id = other["parts"][0]["scenes"][1]["id"]
        .as_str()
        .ok_or("no id")?
        .to_owned();
    assert_eq!(
        call("read_scene", json!({ "scene": id })).is_error,
        Some(true),
        "a scene of another part is refused by id too"
    );
    assert_ne!(
        call("read_scene", json!({ "branch": PART_1, "index": 0 })).is_error,
        Some(true)
    );
    Ok(())
}

/// Splits the part after its first paragraph from the revision the author last saw.
fn split_at_first(run: &Run, revision: &str) -> Result<SceneReceipt, EngineError> {
    let view = run.engine.open_branch(WORK, PART_2)?;
    let first = view.blocks.first().map(block_id).unwrap_or_default();
    run.engine.scene_action(
        WORK,
        PART_2,
        revision,
        SceneAction::SplitAfter { block: first },
    )
}

#[test]
fn a_locked_part_keeps_its_scenes_until_it_is_unlocked() -> Test {
    use crate::publication::PublicationChange;
    let run = opened()?;
    let view = run.engine.open_branch(WORK, PART_2)?;
    let approved =
        run.engine
            .set_branch_state(WORK, PART_2, &PublicationChange::Approved, &view.revision)?;
    let before = fs::read(path(&run, PART_2))?;
    let refused = split_at_first(&run, &approved.revision);
    assert!(matches!(refused, Err(EngineError::Locked)), "{refused:?}");
    assert_eq!(fs::read(path(&run, PART_2))?, before, "nothing was written");
    run.engine.unlock_branch(WORK, PART_2, "2026-12-12")?;
    let fresh = run.engine.open_branch(WORK, PART_2)?;
    split_at_first(&run, &fresh.revision)?;
    assert_ne!(fs::read(path(&run, PART_2))?, before);
    Ok(())
}
