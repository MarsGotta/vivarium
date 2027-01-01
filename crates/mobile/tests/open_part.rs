//! The part the writing screen holds stays the one it can save, whatever the other screens read or change meanwhile.

use std::fs;
use std::path::Path;

use serde_json::{Value, json};
use vivarium_mobile::{Reviewed, SaveOutcome, Space, ViewChange};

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

fn opened() -> Result<(tempfile::TempDir, Space, String), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    copy(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/mobile-space"),
        dir.path(),
    )?;
    let space = Space::open(dir.path().to_string_lossy().into_owned())?;
    let part = space
        .documents(WORK.to_owned())?
        .into_iter()
        .rev()
        .find(|document| document.id.contains("/part-"))
        .ok_or("no part")?
        .id;
    Ok((dir, space, part))
}

/// Saves the blocks the screen was shown, as they are, over the revision it read.
fn saves(
    space: &Space,
    work: &str,
    part: &str,
    blocks: String,
    revision: String,
) -> Result<SaveOutcome, Box<dyn std::error::Error>> {
    Ok(space.save_part(
        work.to_owned(),
        part.to_owned(),
        blocks,
        revision,
        false,
        None,
    )?)
}

#[test]
fn a_part_still_saves_after_the_documents_of_the_work_were_looked_at() -> Tested {
    let (_dir, space, part) = opened()?;
    let view = space.open_part(WORK.to_owned(), part.clone())?;
    for document in ["outline.md", "zeed.md", "tone.md"] {
        space.document_view(WORK.to_owned(), document.to_owned())?;
    }
    let saved = saves(&space, WORK, &part, view.blocks_json, view.revision)?;
    assert!(matches!(saved, SaveOutcome::Saved { .. }), "{saved:?}");
    Ok(())
}

#[test]
fn a_part_still_saves_after_another_part_was_added_to_the_tree() -> Tested {
    let (_dir, space, part) = opened()?;
    let view = space.open_part(WORK.to_owned(), part.clone())?;
    let tree: Value = serde_json::from_str(&space.work_tree(WORK.to_owned())?)?;
    let node = tree["nodes"]
        .as_array()
        .and_then(|nodes| nodes.iter().find(|node| node["id"] == part.as_str()))
        .ok_or("the part is in the tree")?;
    let parent = node["parentId"].as_str().map(str::to_owned);
    let kind = node["level"]["id"].as_str().map(str::to_owned);
    space.add_branch(WORK.to_owned(), parent, kind)?;
    let saved = saves(&space, WORK, &part, view.blocks_json, view.revision)?;
    assert!(matches!(saved, SaveOutcome::Saved { .. }), "{saved:?}");
    Ok(())
}

/// The station of the outline a part is in goes, with all it holds: what «Quitar» does on the phone.
fn remove_the_station_of(space: &Space, part: &str) -> Tested {
    let station = Path::new(part).with_file_name("branch.md");
    let change = json!({ "kind": "remove", "station": station });
    space.outline_change(WORK.to_owned(), change.to_string())?;
    Ok(())
}

/// A part deleted on this device comes back as it was last saved, and a file that is there is left as it is.
#[test]
fn a_part_deleted_here_comes_back_as_it_was_last_saved() -> Tested {
    let (dir, space, part) = opened()?;
    let file = dir.path().join(WORK).join(&part);
    let view = space.open_part(WORK.to_owned(), part.clone())?;
    let edits = view
        .blocks_json
        .replacen("\"text\":\"", "\"text\":\"Suyo. ", 1);
    saves(&space, WORK, &part, edits, view.revision)?;
    let saved = fs::read(&file)?;
    remove_the_station_of(&space, &part)?;
    assert!(!file.exists());

    let back = || space.recover_part(WORK.to_owned(), part.clone());
    assert!(matches!(back(), Reviewed::Done { .. }));
    assert_eq!(fs::read(&file)?, saved);
    fs::write(&file, "Otra mano.\n")?;
    assert!(matches!(back(), Reviewed::Done { .. }));
    assert_eq!(fs::read_to_string(&file)?, "Otra mano.\n");
    Ok(())
}

/// The first decision of the Semilla that is still a proposal.
fn proposal(data: &Value) -> Result<&Value, &'static str> {
    data["view"]["zeed"]["decisions"]
        .as_array()
        .and_then(|cards| {
            cards
                .iter()
                .find(|card| card["state"]["kind"] == "proposed")
        })
        .ok_or("a proposal to decide")
}

/// «Decidir» on the Semilla's proposal, as its view does it.
fn decide_the_proposal(space: &Space) -> Tested {
    let data: Value =
        serde_json::from_str(&space.document_view(WORK.to_owned(), "zeed.md".to_owned())?)?;
    let card = proposal(&data)?;
    space.document_view_action(
        WORK.to_owned(),
        "zeed.md".to_owned(),
        data["revision"].as_str().ok_or("a revision")?.to_owned(),
        json!({ "kind": "decide", "blockId": card["blockId"] }).to_string(),
    )?;
    Ok(())
}

/// A view's change to the document being written is made, and the writing screen's older text does not go over it.
#[test]
fn a_view_change_to_the_document_being_written_asks_before_it_is_written_over() -> Tested {
    let (dir, space, _part) = opened()?;
    let view = space.open_part(WORK.to_owned(), "zeed.md".to_owned())?;
    decide_the_proposal(&space)?;
    let decided = fs::read(dir.path().join("tidewater/zeed.md"))?;
    let saved = saves(&space, WORK, "zeed.md", view.blocks_json, view.revision)?;
    assert!(matches!(saved, SaveOutcome::Conflict), "{saved:?}");
    assert_eq!(fs::read(dir.path().join("tidewater/zeed.md"))?, decided);
    Ok(())
}

#[test]
fn the_guide_still_saves_after_its_view_changed_it() -> Tested {
    let (_dir, space, _part) = opened()?;
    let view = space.open_part(String::new(), "practice-guide".to_owned())?;
    let data: Value = serde_json::from_str(&space.guide_view()?)?;
    let done = space.guide_view_action(
        data["revision"].as_str().ok_or("a revision")?.to_owned(),
        json!({ "kind": "check", "blockId": data["view"]["guide"]["checklist"]["blockId"], "item": 1, "checked": true })
            .to_string(),
)?;
    assert!(matches!(done, ViewChange::Done { .. }), "{done:?}");
    let saved = saves(
        &space,
        "",
        "practice-guide",
        view.blocks_json,
        view.revision,
    )?;
    assert!(matches!(saved, SaveOutcome::Conflict), "{saved:?}");
    Ok(())
}

/// A poem started on the phone, which its kit reads as verse: the ids of its work and its text.
fn a_poem(space: &Space) -> Result<(String, String), Box<dyn std::error::Error>> {
    let options: Value = serde_json::from_str(&space.new_tree_options()?)?;
    let draft = json!({
        "id": options["newDraftId"], "turns": [], "authored": [], "roots": [],
        "zeed": { "premise": "Lo que se oye en el muelle.", "centralProblem": "", "intention": "" },
        "details": { "name": "Versos de marea", "kitId": "poetry", "form": "poem" },
    });
    space.create_tree(draft.to_string())?;
    let work = "versos-de-marea".to_owned();
    let poem = space.add_branch(work.clone(), None, Some("poema".to_owned()))?;
    let poem: Value = serde_json::from_str(&poem)?;
    let id = poem["id"].as_str().ok_or("the poem has an id")?;
    Ok((work, id.to_owned()))
}

#[test]
fn a_part_opens_saying_whether_its_lines_are_verse() -> Tested {
    let (_dir, space, part) = opened()?;
    assert!(!space.open_part(WORK.to_owned(), part)?.verse);
    let (work, poem) = a_poem(&space)?;
    assert!(space.open_part(work, poem)?.verse);
    Ok(())
}

#[test]
fn a_part_opens_with_who_narrates_it_and_the_day_it_came_out() -> Tested {
    let (_dir, space, _) = opened()?;
    let part = "branches/ep1-first-tide/ch-01-nora/part-2.md";
    let view = space.open_part(WORK.to_owned(), part.to_owned())?;
    assert_eq!(
        view.narrator.as_deref(),
        Some("Nora"),
        "its chapter's narrator"
    );
    assert_eq!(view.published_on.as_deref(), Some("2026-11-22"));
    Ok(())
}
