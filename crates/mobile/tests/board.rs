//! The pages of Métricas, Entregas, Decisiones and Revisiones change the author's folder through the engine's store, and what
//! they change can be taken back to the same bytes.

use std::fs;
use std::path::Path;

use serde_json::{Value, json};
use vivarium_mobile::{Reviewed, Space};

type Tested = Result<(), Box<dyn std::error::Error>>;

const WORK: &str = "tidewater";

fn copy(from: &Path, to: &Path) -> std::io::Result<()> {
    fs::create_dir_all(to)?;
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        let target = to.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            copy(&entry.path(), &target)?;
        } else {
            fs::copy(entry.path(), target)?;
        }
    }
    Ok(())
}

fn opened() -> Result<(tempfile::TempDir, Space), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    copy(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/mobile-space"),
        dir.path(),
    )?;
    let space = Space::open(dir.path().to_string_lossy().into_owned())?;
    Ok((dir, space))
}

fn done(result: Reviewed) -> Result<Value, Box<dyn std::error::Error>> {
    match result {
        Reviewed::Done { json } => Ok(serde_json::from_str(&json)?),
        other => Err(format!("{other:?}").into()),
    }
}

/// The token that takes a change back, wherever the payload holds its `Undoable`.
fn token(undoable: &Value) -> Result<String, Box<dyn std::error::Error>> {
    Ok(undoable["undo"].as_str().ok_or("no token")?.to_owned())
}

fn parts(space: &Space) -> Result<Vec<Value>, Box<dyn std::error::Error>> {
    let read: Value = serde_json::from_str(&space.deliveries(WORK.to_owned())?)?;
    Ok(read["parts"].as_array().cloned().ok_or("no parts")?)
}

fn movable(space: &Space) -> Result<String, Box<dyn std::error::Error>> {
    let part = parts(space)?
        .into_iter()
        .find(|part| part["status"] != "published")
        .ok_or("nothing to move")?;
    Ok(part["branchId"].as_str().ok_or("no id")?.to_owned())
}

/// The one move of a part to 4 March.
fn to_march(id: &str) -> String {
    json!([{ "branchId": id, "change": { "kind": "day", "day": "2027-03-04" } }]).to_string()
}

#[test]
fn e73_a_part_changes_its_day_and_undo_gives_back_the_bytes() -> Tested {
    let (dir, space) = opened()?;
    let id = movable(&space)?;
    let file = dir.path().join(WORK).join(&id);
    let before = fs::read(&file)?;
    let undo = done(space.change_deliveries(WORK.to_owned(), to_march(&id))?)?;
    assert!(fs::read_to_string(&file)?.contains("2027-03-04"));
    done(space.take_back(WORK.to_owned(), token(&undo)?))?;
    assert_eq!(fs::read(&file)?, before);
    Ok(())
}

#[test]
fn e73_a_published_part_does_not_move() -> Tested {
    let (dir, space) = opened()?;
    let part = parts(&space)?
        .into_iter()
        .find(|part| part["status"] == "published")
        .ok_or("nothing published")?;
    let id = part["branchId"].as_str().ok_or("no id")?;
    let file = dir.path().join(WORK).join(id);
    let before = fs::read(&file)?;
    let result = space.change_deliveries(WORK.to_owned(), to_march(id))?;
    assert!(matches!(result, Reviewed::Failed { .. }), "{result:?}");
    assert_eq!(fs::read(&file)?, before);
    Ok(())
}

#[test]
fn a_part_is_copied_to_publish_without_touching_its_text() -> Tested {
    let (dir, space) = opened()?;
    let id = movable(&space)?;
    let file = dir.path().join(WORK).join(&id);
    let before = fs::read(&file)?;
    let copied = done(space.copy_part(WORK.to_owned(), id, "2026-12-15".to_owned()))?;
    assert!(
        copied["plain"]
            .as_str()
            .is_some_and(|text| !text.is_empty())
    );
    assert!(copied["receipt"]["minutes"].is_number());
    assert_eq!(fs::read(&file)?, before);
    Ok(())
}

#[test]
fn e72_a_question_set_aside_is_written_in_the_works_file_that_travels() -> Tested {
    let (dir, space) = opened()?;
    let change = json!({ "kind": "question", "key": "gone:nora", "fact": "3" });
    done(space.set_metrics_aside(WORK.to_owned(), change.to_string())?)?;
    let file = dir
        .path()
        .join(WORK)
        .join(".vivarium/metrics-set-aside.json");
    assert!(fs::read_to_string(file)?.contains("gone:nora"));
    Ok(())
}

/// Writes a decision down, and says its id and the revision it was left at.
fn written(space: &Space) -> Result<(String, String), Box<dyn std::error::Error>> {
    let made = done(space.write_down_decision(WORK.to_owned(), "Iris no sube".to_owned()))?;
    let text = |key: &str| made["entry"][key].as_str().map(str::to_owned);
    Ok((
        text("id").ok_or("no id")?,
        text("revision").ok_or("no revision")?,
    ))
}

#[test]
fn a_decision_is_written_marked_and_edited_in_place() -> Tested {
    let (dir, space) = opened()?;
    let (id, base) = written(&space)?;
    let file = dir.path().join(WORK).join(&id);
    let before = fs::read(&file)?;
    let retired = done(space.mark_decision(
        WORK.to_owned(),
        id.clone(),
        base.clone(),
        "\"retired\"".to_owned(),
    )?)?;
    assert_eq!(retired["entry"]["retired"], true);
    let edit = json!({ "title": "Otra" }).to_string();
    let stale = space.edit_notebook_entry(WORK.to_owned(), id, base, edit)?;
    assert!(matches!(stale, Reviewed::Stale), "{stale:?}");
    done(space.take_back(WORK.to_owned(), token(&retired["undo"])?))?;
    assert_eq!(fs::read(&file)?, before);
    Ok(())
}
