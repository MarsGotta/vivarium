//! The bridge reads the work's documents and the practice guide as views from the invented fixture space, and makes the few changes a
//! view makes to one paragraph through the engine's store, over the bytes the view was read from.

use std::fs;
use std::path::Path;

use serde_json::{Value, json};
use vivarium_mobile::{PartView, SaveOutcome, Space, ViewChange};

type Tested = Result<(), Box<dyn std::error::Error>>;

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

fn view(space: &Space, document: &str) -> Result<Value, Box<dyn std::error::Error>> {
    Ok(serde_json::from_str(&space.document_view(
        "tidewater".to_owned(),
        document.to_owned(),
        "2026-12-15".to_owned(),
    )?)?)
}

fn done(change: ViewChange) -> Result<String, String> {
    match change {
        ViewChange::Done { revision } => Ok(revision),
        ViewChange::Conflict => Err("conflict".to_owned()),
        ViewChange::Failed { detail } => Err(detail),
    }
}

#[test]
fn it_reads_the_views_of_the_works_documents() -> Tested {
    let (_dir, space) = opened()?;
    let zeed = view(&space, "zeed.md")?;
    assert_eq!(zeed["view"]["kind"], "zeed");
    assert_eq!(zeed["view"]["zeed"]["title"], "Tidewater");
    let tone = view(&space, "tone.md")?;
    assert_eq!(
        tone["view"]["tone"]["dials"].as_array().map(Vec::len),
        Some(4)
    );
    let outline = view(&space, "outline.md")?;
    assert_eq!(
        outline["view"]["outline"]["stations"]
            .as_array()
            .map(Vec::len),
        Some(4)
    );
    let guide: Value = serde_json::from_str(&space.guide_view()?)?;
    assert_eq!(
        guide["view"]["guide"]["now"][0]["title"],
        "Subtexto en el diálogo"
    );
    Ok(())
}

#[test]
fn it_decides_a_proposal_and_keeps_every_other_byte() -> Tested {
    let (dir, space) = opened()?;
    let before = fs::read_to_string(dir.path().join("tidewater/zeed.md"))?;
    let data = view(&space, "zeed.md")?;
    let proposal = data["view"]["zeed"]["decisions"]
        .as_array()
        .and_then(|cards| {
            cards
                .iter()
                .find(|card| card["state"]["kind"] == "proposed")
        })
        .ok_or("no proposal")?;
    let block = proposal["blockId"].as_str().ok_or("no block")?.to_owned();
    let revision = data["revision"].as_str().ok_or("no revision")?.to_owned();
    done(space.document_view_action(
        "tidewater".to_owned(),
        "zeed.md".to_owned(),
        revision,
        json!({ "kind": "decide", "blockId": block }).to_string(),
        "2026-12-15".to_owned(),
    )?)?;
    let after = fs::read_to_string(dir.path().join("tidewater/zeed.md"))?;
    assert!(after.contains("(decidido"), "{after}");
    assert!(!after.contains("Iris (propuesta)"), "{after}");
    // Only the paragraph of the proposal changed.
    let (old, new): (Vec<_>, Vec<_>) = (before.lines().collect(), after.lines().collect());
    assert_eq!(old.len(), new.len());
    assert_eq!(old.iter().zip(&new).filter(|(a, b)| a != b).count(), 1);
    Ok(())
}

#[test]
fn it_moves_a_dial_and_refuses_a_view_read_from_other_bytes() -> Tested {
    let (dir, space) = opened()?;
    let data = view(&space, "tone.md")?;
    let block = data["view"]["tone"]["dials"][0]["blockId"]
        .as_str()
        .ok_or("no dial")?
        .to_owned();
    let revision = data["revision"].as_str().ok_or("no revision")?.to_owned();
    let stale = space.document_view_action(
        "tidewater".to_owned(),
        "tone.md".to_owned(),
        "not-the-revision".to_owned(),
        json!({ "kind": "dial", "blockId": block, "value": 7 }).to_string(),
        "2026-12-15".to_owned(),
    )?;
    assert!(matches!(stale, ViewChange::Conflict));
    assert!(
        fs::read_to_string(dir.path().join("tidewater/tone.md"))?
            .contains("**Distancia (2 de 10).**")
    );
    done(space.document_view_action(
        "tidewater".to_owned(),
        "tone.md".to_owned(),
        revision,
        json!({ "kind": "dial", "blockId": block, "value": 7 }).to_string(),
        "2026-12-15".to_owned(),
    )?)?;
    assert!(
        fs::read_to_string(dir.path().join("tidewater/tone.md"))?
            .contains("**Distancia (7 de 10).**")
    );
    Ok(())
}

/// Ticks the first item of the guide's checklist, and says the revision the guide has after.
fn tick_the_first_item(space: &Space, guide: &Path) -> Result<String, Box<dyn std::error::Error>> {
    let data: Value = serde_json::from_str(&space.guide_view()?)?;
    let list = data["view"]["guide"]["checklist"]["blockId"]
        .as_str()
        .ok_or("no list")?
        .to_owned();
    let revision = data["revision"].as_str().ok_or("no revision")?.to_owned();
    let after = done(space.guide_view_action(
        revision,
        json!({ "kind": "check", "blockId": list, "item": 1, "checked": true }).to_string(),
        "2026-12-15".to_owned(),
    )?)?;
    assert!(
        fs::read_to_string(guide)?
            .contains("- [x] ¿La parte acaba en lo que cambia o sigue después?")
    );
    Ok(after)
}

/// Settles the practice she is on, over the revision the guide has.
fn settle_the_practice(space: &Space, after: String) -> Tested {
    let data: Value = serde_json::from_str(&space.guide_view()?)?;
    assert_eq!(data["revision"], after.as_str());
    let now = data["view"]["guide"]["now"][0]["blockId"]
        .as_str()
        .ok_or("no practice")?
        .to_owned();
    done(space.guide_view_action(
        after,
        json!({ "kind": "settle", "blockId": now }).to_string(),
        "2026-12-15".to_owned(),
    )?)?;
    let settled: Value = serde_json::from_str(&space.guide_view()?)?;
    assert_eq!(
        settled["view"]["guide"]["settled"][0]["title"],
        "Subtexto en el diálogo"
    );
    Ok(())
}

#[test]
fn it_ticks_an_item_of_the_guide_and_settles_what_she_has_made_hers() -> Tested {
    let (dir, space) = opened()?;
    let after = tick_the_first_item(&space, &dir.path().join("practice/narrative-guide.md"))?;
    settle_the_practice(&space, after)
}

/// The blocks the screen was shown with the first paragraph's text changed, as the edits the editor sends.
fn typed(blocks_json: &str, addition: &str) -> Result<String, Box<dyn std::error::Error>> {
    let mut blocks: Value = serde_json::from_str(blocks_json)?;
    let index = blocks
        .as_array()
        .ok_or("blocks are a list")?
        .iter()
        .position(|block| block.pointer("/runs/0/text").is_some())
        .ok_or("no paragraph")?;
    let run = blocks
        .pointer_mut(&format!("/{index}/runs/0/text"))
        .ok_or("no run")?;
    let before = run.as_str().unwrap_or_default().to_owned();
    *run = Value::String(format!("{before}{addition}"));
    Ok(blocks.to_string())
}

#[test]
fn it_opens_a_document_as_plain_text_in_the_writing_screen() -> Tested {
    let (_dir, space) = opened()?;
    let part: PartView = space.open_part("tidewater".to_owned(), "zeed.md".to_owned())?;
    assert_eq!(part.id, "zeed.md");
    assert!(!part.locked);
    Ok(())
}

/// Opens the guide and saves a line typed into it; says the edits sent and the revision it has after.
fn type_into_the_guide(
    space: &Space,
    file: &Path,
) -> Result<(String, String), Box<dyn std::error::Error>> {
    let guide = space.open_part(String::new(), "practice-guide".to_owned())?;
    assert_eq!(guide.label, "Guía de práctica");
    let stamp = space.part_stamp(String::new(), "practice-guide".to_owned())?;
    assert_eq!(stamp.revision, guide.revision);
    let edits = typed(&guide.blocks_json, " Hoy, con calma.")?;
    let SaveOutcome::Saved { revision, .. } = space.save_part(
        String::new(),
        "practice-guide".to_owned(),
        edits.clone(),
        guide.revision.clone(),
        false,
        None,
    )?
    else {
        return Err("the guide was not saved".into());
    };
    assert!(fs::read_to_string(file)?.contains(" Hoy, con calma."));
    Ok((edits, revision))
}

#[test]
fn it_opens_the_guide_saves_it_through_the_store_and_never_over_a_file_that_changed() -> Tested {
    let (dir, space) = opened()?;
    let file = dir.path().join("practice/narrative-guide.md");
    let (edits, revision) = type_into_the_guide(&space, &file)?;
    // Another program wrote the file meanwhile: the save over the old revision writes nothing.
    fs::write(
        &file,
        "---\ntype: Practice\n---\n\n# Guía de práctica\n\nOtra cosa.\n",
    )?;
    let outcome = space.save_part(
        String::new(),
        "practice-guide".to_owned(),
        edits,
        revision,
        false,
        None,
    )?;
    assert!(matches!(outcome, SaveOutcome::Conflict));
    assert!(fs::read_to_string(&file)?.contains("Otra cosa."));
    Ok(())
}

/// The id of the unit that stands last in the outline.
fn last_unit(outline: &Value) -> Option<String> {
    let station = outline["view"]["outline"]["stations"].as_array()?.last()?;
    Some(
        station["units"].as_array()?.last()?["id"]
            .as_str()?
            .to_owned(),
    )
}

/// One change of the Escaleta's views through the bridge, answered with its receipt.
fn changed(space: &Space, change: Value) -> Result<Value, Box<dyn std::error::Error>> {
    let receipt = space.outline_change("tidewater".to_owned(), change.to_string())?;
    Ok(serde_json::from_str(&receipt)?)
}

/// E74: a change made on the Escaleta of the iPhone is kept by the desktop's own `outline_change`, in `outline.md`, and the
/// Text view reads the same.
#[test]
fn it_writes_the_outline_views_changes() -> Tested {
    let (dir, space) = opened()?;
    let before = view(&space, "outline.md")?;
    let unit = before["view"]["outline"]["stations"][0]["units"][0]["id"].clone();
    let receipt = changed(
        &space,
        serde_json::json!({"kind": "summary", "branch": unit, "text": "Nora cuenta las redes."}),
    )?;
    assert!(receipt.get("id").is_some());
    let file = fs::read_to_string(dir.path().join("tidewater/outline.md"))?;
    assert!(file.contains("Nora cuenta las redes."));
    Ok(())
}

/// E74: a part moved on the board and taken back leaves `outline.md` byte for byte as it was.
#[test]
fn it_takes_a_move_of_the_outline_back() -> Tested {
    let (dir, space) = opened()?;
    let file = fs::read(dir.path().join("tidewater/outline.md"))?;
    let last = last_unit(&view(&space, "outline.md")?).ok_or("no last unit")?;
    let work = "tidewater".to_owned();
    let up = serde_json::json!({"kind": "up"});
    space.outline_move_check(work.clone(), last.clone(), up.to_string())?;
    let moved = changed(
        &space,
        serde_json::json!({"kind": "move", "branch": last, "action": up}),
    )?;
    space.outline_undo(work, moved["undo"].as_str().ok_or("no undo")?.to_owned())?;
    assert_eq!(fs::read(dir.path().join("tidewater/outline.md"))?, file);
    Ok(())
}
