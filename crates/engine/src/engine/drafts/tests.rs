//! Draft history against a real author space: restoring, and an accept that did not complete.

use std::{error::Error, fs, path::Path, sync::mpsc};

use serde_json::{Value, json};

use super::{DraftAction, DraftState};
use crate::{engine::Engine, store};

type Test = Result<(), Box<dyn Error>>;

const WORK: &str = "tidewater";
const PART: &str = "branches/ch-01/part-1.md";

fn branch(level: &str, status: &str) -> String {
    format!(
        "---\ntype: Branch\nx-vivarium-level: {level}\ntitle: \"{level} 1\"\nstatus: {status}\nx-vivarium-order: 1\n---\n"
    )
}

fn write_space(space: &Path) -> Test {
    let work = space.join(WORK);
    let chapter = work.join("branches/ch-01");
    fs::create_dir_all(&chapter)?;
    fs::write(
        space.join("vivarium.yml"),
        "vivarium: 1\nkind: author-space\n",
    )?;
    fs::write(
        work.join("index.md"),
        "---\nokf_version: \"0.3\"\ntitle: Tidewater\n---\n",
    )?;
    fs::write(work.join("branches/branch.md"), branch("episode", "draft"))?;
    fs::write(chapter.join("branch.md"), branch("chapter", "draft"))?;
    fs::write(
        chapter.join("part-1.md"),
        format!(
            "{}\nEl muelle olía a sal.\n",
            branch("part", "draft").trim_end()
        ),
    )?;
    Ok(())
}

fn started() -> Result<(Engine, tempfile::TempDir), Box<dyn Error>> {
    let space = tempfile::tempdir()?;
    write_space(space.path())?;
    let (events, _inbox) = mpsc::channel();
    let engine = Engine::start(events, || "2026-12-09T12:00:00Z".to_owned())?;
    engine.open_space(space.path());
    engine.open_work(WORK)?;
    engine.serve_work(WORK);
    engine.open_branch(WORK, PART)?;
    Ok((engine, space))
}

fn version(id: &str, discarded: bool) -> Value {
    let run = json!([[{ "text": "Iris dejó el farol.", "bold": false, "italic": false }]]);
    json!({
        "id": id, "created_at": "2026-12-09T12:00:00Z", "direction": "",
        "anchor": { "revision": "", "index": null, "paragraph": "", "offset": 0 },
        "note": { "advances": "a", "invented": "b", "decided": "c" },
        "original": run, "paragraphs": run, "discarded": discarded, "recorded": true,
    })
}

fn seed(space: &Path, history: &Value) -> Test {
    let file = space
        .join(WORK)
        .join(".vivarium/drafts")
        .join(format!("{PART}.json"));
    fs::create_dir_all(file.parent().ok_or("no parent")?)?;
    fs::write(file, serde_json::to_vec(history)?)?;
    Ok(())
}

fn act(engine: &Engine, action: DraftAction) -> Result<DraftState, Box<dyn Error>> {
    Ok(engine.draft_action(WORK, PART, action)?)
}

#[test]
fn restoring_a_discarded_version_makes_it_a_live_draft_again() -> Test {
    let (engine, space) = started()?;
    seed(
        space.path(),
        &json!({ "active": null, "entries": [version("v1", true)], "pending": null }),
    )?;
    let state = act(
        &engine,
        DraftAction::Restore {
            id: "v1".to_owned(),
        },
    )?;
    assert_eq!(state.active.as_deref(), Some("v1"));
    assert!(!state.versions[0].discarded);
    Ok(())
}

fn pending_accept(before: String) -> Value {
    json!({
        "active": "v1",
        "entries": [version("v1", false)],
        "pending": {
            "id": "d1", "version": "v1", "before": before, "after": "not-the-file",
            "date": "2026-12-09T12:00:00Z",
            "paragraphs": [{ "text": "Iris dejó el farol.", "rewritten": false }],
        },
    })
}

fn check_drafts_still_work(engine: &Engine, path: &Path, outside: &str) -> Test {
    let state = engine.draft_state(WORK, PART)?;
    assert_eq!(state.active.as_deref(), Some("v1"));
    assert!(!state.versions[0].discarded);
    let state = act(
        engine,
        DraftAction::Discard {
            id: "v1".to_owned(),
        },
    )?;
    assert!(state.versions[0].discarded);
    act(
        engine,
        DraftAction::Restore {
            id: "v1".to_owned(),
        },
    )?;
    assert_eq!(fs::read_to_string(path)?, outside);
    Ok(())
}

#[test]
fn an_accept_that_never_reached_the_file_does_not_block_the_branch_after_an_outside_edit() -> Test {
    let (engine, space) = started()?;
    let path = space.path().join(WORK).join(PART);
    seed(
        space.path(),
        &pending_accept(store::hash(&fs::read(&path)?)),
    )?;
    let outside = format!("{}\nOtra línea.\n", fs::read_to_string(&path)?.trim_end());
    fs::write(&path, &outside)?;
    engine.open_branch(WORK, PART)?;
    check_drafts_still_work(&engine, &path, &outside)?;
    let log = fs::read_to_string(space.path().join(WORK).join(".vivarium/decisions.jsonl"))?;
    assert!(!log.contains("acceptDraft"));
    Ok(())
}
