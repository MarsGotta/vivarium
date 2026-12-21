//! The bridge reviews a part from the invented fixture space: its comments are read, noted, resolved and accepted through the engine's
//! store; the norm check and its fixes, the names that look like roots, the mentions, publishing and the close of a cycle all run
//! as the desktop's commands do, and none of them asks a model.

use std::fs;
use std::path::Path;

use serde_json::{Value, json};
use vivarium_mobile::{PartView, Reviewed, SaveOutcome, Space};

type Tested = Result<(), Box<dyn std::error::Error>>;

const WORK: &str = "tidewater";
const PART: &str = "branches/ep4-the-storm/ch-08-nora/part-1.md";
const SECOND: &str = "branches/ep4-the-storm/ch-08-nora/part-2.md";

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

fn done(reviewed: Reviewed) -> Result<Value, String> {
    match reviewed {
        Reviewed::Done { json } => serde_json::from_str(&json).map_err(|error| error.to_string()),
        Reviewed::Stale => Err("stale".to_owned()),
        Reviewed::Failed { detail } => Err(detail),
    }
}

fn file(dir: &tempfile::TempDir, part: &str) -> std::io::Result<String> {
    fs::read_to_string(dir.path().join(WORK).join(part))
}

fn open(space: &Space, part: &str) -> Result<PartView, Box<dyn std::error::Error>> {
    Ok(space.open_part(WORK.to_owned(), part.to_owned())?)
}

fn cards(space: &Space, view: &PartView) -> Result<Value, String> {
    done(space.part_comments(WORK.to_owned(), PART.to_owned(), view.revision.clone()))
}

fn card_with<'a>(cards: &'a Value, text: &str) -> Option<&'a Value> {
    cards
        .as_array()?
        .iter()
        .find(|card| card["comment"]["quote"].as_str() == Some(text))
}

fn act(space: &Space, revision: &str, action: &Value) -> Result<Value, String> {
    let reviewed = space
        .comment_action(
            WORK.to_owned(),
            PART.to_owned(),
            revision.to_owned(),
            action.to_string(),
            "2026-12-15".to_owned(),
            "2026-12-15T09:41:00+01:00".to_owned(),
        )
        .map_err(|error| error.to_string())?;
    done(reviewed)
}

#[test]
fn it_reads_the_comments_where_their_words_are() -> Tested {
    let (_dir, space) = opened()?;
    let view = open(&space, PART)?;
    let read = cards(&space, &view)?;
    let all = read.as_array().ok_or("cards")?;
    assert_eq!(all.len(), 3);
    for card in all {
        assert_eq!(card["comment"]["status"], "open");
        assert_eq!(card["ranges"].as_array().map(Vec::len), Some(1));
    }
    let own = card_with(&read, "contó los escalones para no pensar").ok_or("own")?;
    assert_eq!(own["comment"]["author"], "author");
    let ai = card_with(&read, "Se fue el día dos.").ok_or("ai")?;
    assert_eq!(ai["comment"]["label"], "continuidad");
    assert_eq!(ai["comment"]["proposal"], Value::Null);
    Ok(())
}

#[test]
fn it_keeps_a_note_resolves_it_and_never_touches_the_prose() -> Tested {
    let (dir, space) = opened()?;
    let view = open(&space, PART)?;
    let before = file(&dir, PART)?;
    let read = cards(&space, &view)?;
    let target = card_with(&read, "Se fue el día dos.").ok_or("card")?;
    let note = json!({
        "kind": "note",
        "id": "a3f1c2d4-0000-4000-8000-000000000001",
        "ranges": target["ranges"],
        "text": "Revisar con la escaleta."
    });
    let receipt = act(&space, &view.revision, &note)?;
    assert_eq!(receipt["cards"].as_array().map(Vec::len), Some(4));
    assert_eq!(receipt["blocks"], Value::Null);
    let revision = receipt["revision"].as_str().ok_or("revision")?.to_owned();
    let resolved = act(
        &space,
        &revision,
        &json!({"kind": "resolve", "id": "a3f1c2d4-0000-4000-8000-000000000001"}),
    )?;
    let kept = card_with(&resolved["cards"], "Se fue el día dos.");
    assert!(kept.is_some());
    assert_eq!(file(&dir, PART)?, before);
    Ok(())
}

#[test]
fn it_accepts_a_proposal_over_its_own_words_only() -> Tested {
    let (dir, space) = opened()?;
    let view = open(&space, PART)?;
    let read = cards(&space, &view)?;
    let card = card_with(&read, "Nora asintió como si lo supiera.").ok_or("card")?;
    let accept = json!({
        "kind": "accept",
        "id": card["comment"]["id"],
        "ranges": card["ranges"],
        "quote": card["comment"]["quote"],
        "proposal": card["comment"]["proposal"],
    });
    let receipt = act(&space, &view.revision, &accept)?;
    let text = file(&dir, PART)?;
    assert!(text.contains("\n\nNora asintió. Nora sabía que Marta"));
    assert!(text.contains("Eran ciento doce."));
    assert!(receipt["blocks"].is_array());
    let accepted =
        card_with(&receipt["cards"], "Nora asintió como si lo supiera.").ok_or("kept")?;
    assert_eq!(accepted["comment"]["status"], "accepted");
    Ok(())
}

/// Rejects the proposal with a reason, and says what the comments are after.
fn reject_the_proposal(
    space: &Space,
    revision: &str,
    read: &Value,
) -> Result<Value, Box<dyn std::error::Error>> {
    let proposal = card_with(read, "Nora asintió como si lo supiera.").ok_or("card")?;
    let rejected = act(
        space,
        revision,
        &json!({"kind": "reject", "id": proposal["comment"]["id"], "proposal": proposal["comment"]["proposal"], "reason": "estilo"}),
    )?;
    let declined =
        card_with(&rejected["cards"], "Nora asintió como si lo supiera.").ok_or("kept")?;
    assert_eq!(declined["comment"]["status"], "rejected");
    assert_eq!(declined["comment"]["reason"], "estilo");
    Ok(rejected)
}

/// Deletes her own note, over the revision the rejection left.
fn delete_the_own_note(space: &Space, rejected: &Value, read: &Value) -> Tested {
    let revision = rejected["revision"].as_str().ok_or("revision")?;
    let own = card_with(read, "contó los escalones para no pensar").ok_or("own")?;
    let deleted = act(
        space,
        revision,
        &json!({"kind": "delete", "id": own["comment"]["id"]}),
    )?;
    assert!(card_with(&deleted["cards"], "contó los escalones para no pensar").is_none());
    Ok(())
}

#[test]
fn it_rejects_a_proposal_and_deletes_a_note_without_a_word_changing() -> Tested {
    let (dir, space) = opened()?;
    let view = open(&space, PART)?;
    let before = file(&dir, PART)?;
    let read = cards(&space, &view)?;
    let rejected = reject_the_proposal(&space, &view.revision, &read)?;
    delete_the_own_note(&space, &rejected, &read)?;
    assert_eq!(file(&dir, PART)?, before);
    Ok(())
}

#[test]
fn it_says_stale_when_the_text_moved_on() -> Tested {
    let (_dir, space) = opened()?;
    let view = open(&space, PART)?;
    let outcome = space.comment_action(
        WORK.to_owned(),
        PART.to_owned(),
        "an-older-revision".to_owned(),
        json!({"kind": "resolve", "id": "nothing"}).to_string(),
        "2026-12-15".to_owned(),
        "2026-12-15T09:41:00+01:00".to_owned(),
    )?;
    assert!(matches!(outcome, Reviewed::Stale));
    assert!(matches!(
        space.part_comments(
            WORK.to_owned(),
            PART.to_owned(),
            "an-older-revision".to_owned()
        ),
        Reviewed::Stale
    ));
    assert!(cards(&space, &view).is_ok());
    Ok(())
}

/// The places of the comments, as the editor sends them with a save.
fn placements_of(read: &Value) -> Result<String, Box<dyn std::error::Error>> {
    let placements: Vec<Value> = read
        .as_array()
        .ok_or("cards")?
        .iter()
        .map(|card| json!({"id": card["comment"]["id"], "ranges": card["ranges"]}))
        .collect();
    Ok(json!({"placements": placements, "checkpoint": null}).to_string())
}

/// The editor sends every block back as it holds it: here the same words.
fn the_blocks_as_they_are(blocks: &Value) -> Result<String, Box<dyn std::error::Error>> {
    let edits = blocks
        .as_array()
        .ok_or("blocks")?
        .iter()
        .map(|block| json!({"kind": "paragraph", "id": block["id"], "runs": block["runs"]}))
        .collect::<Vec<_>>();
    Ok(Value::Array(edits).to_string())
}

/// The comments are read again over the revision the save made, and each is still where its words are.
fn assert_each_comment_is_still_placed(space: &Space) -> Tested {
    let stamp = space.part_stamp(WORK.to_owned(), PART.to_owned())?;
    let after = done(space.part_comments(WORK.to_owned(), PART.to_owned(), stamp.revision))?;
    let after = after.as_array().ok_or("cards")?;
    assert_eq!(after.len(), 3, "{after:?}");
    assert!(after.iter().all(|card| {
        card["ranges"]
            .as_array()
            .is_some_and(|ranges| ranges.len() == 1)
    }));
    Ok(())
}

#[test]
fn it_saves_with_the_places_of_the_comments_in_the_text_she_edited() -> Tested {
    let (_dir, space) = opened()?;
    let view = open(&space, PART)?;
    let read = cards(&space, &view)?;
    let blocks: Value = serde_json::from_str(&view.blocks_json)?;
    assert_eq!(blocks[0]["id"], "b0");
    let outcome = space.save_part(
        WORK.to_owned(),
        PART.to_owned(),
        the_blocks_as_they_are(&blocks)?,
        view.revision.clone(),
        false,
        Some(placements_of(&read)?),
    )?;
    assert!(matches!(outcome, SaveOutcome::Saved { .. }));
    assert_each_comment_is_still_placed(&space)
}

/// Checks the second part against the norm.
fn check_the_norm(space: &Space) -> Result<Value, String> {
    done(space.check_norm(WORK.to_owned(), SECOND.to_owned(), "2026-12-15".to_owned()))
}

/// Fixes the first of the five slips, and says what the fix returned.
fn fix_one_slip(
    dir: &tempfile::TempDir,
    space: &Space,
    view: &PartView,
) -> Result<Value, Box<dyn std::error::Error>> {
    let report = check_the_norm(space)?;
    let slips = report["slips"].as_array().ok_or("slips")?;
    assert_eq!(slips.len(), 5);
    assert_eq!(report["revision"], view.revision);
    assert_eq!(report["recorded"], true);
    assert!(report["craft"]["rhythm"].is_array());
    let first = slips[0].to_string();
    let one = done(space.fix_norm(
        WORK.to_owned(),
        SECOND.to_owned(),
        view.revision.clone(),
        None,
        Some(first),
    )?)?;
    let text = file(dir, SECOND)?;
    assert!(text.contains("—¿Vienes al muelle?"));
    assert!(text.contains("\n-Voy a ver la barca"));
    Ok(one)
}

/// Fixes the four slips that were left, over the revision the first fix returned.
fn fix_all_the_slips(
    dir: &tempfile::TempDir,
    space: &Space,
    one: &Value,
) -> Result<(), Box<dyn std::error::Error>> {
    let all = done(space.fix_norm(
        WORK.to_owned(),
        SECOND.to_owned(),
        one["revision"].as_str().ok_or("revision")?.to_owned(),
        None,
        None,
    )?)?;
    assert!(all["revision"].is_string());
    let clean = check_the_norm(space)?;
    assert_eq!(clean["slips"].as_array().map(Vec::len), Some(0));
    let text = file(dir, SECOND)?;
    assert!(text.contains("«Ris no vendrá»"));
    assert!(text.contains("…"));
    Ok(())
}

#[test]
fn it_checks_the_norm_and_fixes_one_slip_or_all_of_them() -> Tested {
    let (dir, space) = opened()?;
    let view = open(&space, SECOND)?;
    let one = fix_one_slip(&dir, &space, &view)?;
    let again = check_the_norm(&space)?;
    assert_eq!(again["slips"].as_array().map(Vec::len), Some(4));
    fix_all_the_slips(&dir, &space, &one)
}

#[test]
fn it_never_fixes_over_bytes_it_did_not_read() -> Tested {
    let (dir, space) = opened()?;
    open(&space, SECOND)?;
    let before = file(&dir, SECOND)?;
    let outcome = space.fix_norm(
        WORK.to_owned(),
        SECOND.to_owned(),
        "not-the-revision".to_owned(),
        None,
        None,
    )?;
    assert!(matches!(outcome, Reviewed::Stale));
    assert_eq!(file(&dir, SECOND)?, before);
    Ok(())
}

#[test]
fn it_finds_the_names_that_look_like_roots_and_makes_one_an_alias() -> Tested {
    let (dir, space) = opened()?;
    open(&space, SECOND)?;
    let found = done(space.unknown_names(WORK.to_owned(), SECOND.to_owned(), Vec::new()))?;
    assert_eq!(found[0]["word"], "Ris");
    assert_eq!(found[0]["rootId"], "roots/characters/iris.md");
    done(space.add_root_alias(
        WORK.to_owned(),
        "roots/characters/iris.md".to_owned(),
        "Ris".to_owned(),
    ))?;
    assert!(
        fs::read_to_string(dir.path().join(WORK).join("roots/characters/iris.md"))?.contains("Ris")
    );
    let after = done(space.unknown_names(WORK.to_owned(), SECOND.to_owned(), Vec::new()))?;
    assert_eq!(after.as_array().map(Vec::len), Some(0));
    done(space.ignore_name(
        WORK.to_owned(),
        json!({"kind": "name", "word": "Ris"}).to_string(),
    )?)?;
    Ok(())
}

#[test]
fn it_reads_the_story_warnings_and_where_the_names_of_the_roots_are() -> Tested {
    let (_dir, space) = opened()?;
    open(&space, PART)?;
    assert!(done(space.story_warnings(WORK.to_owned(), PART.to_owned()))?.is_array());
    let paragraphs =
        json!([{"blockId": "b0", "index": 0, "text": "Nora bajó del faro a oscuras con Tomás."}]);
    let marks =
        done(space.part_mentions(WORK.to_owned(), PART.to_owned(), paragraphs.to_string())?)?;
    let roots: Vec<&str> = marks
        .as_array()
        .ok_or("marks")?
        .iter()
        .filter_map(|mark| mark["rootId"].as_str())
        .collect();
    assert!(roots.contains(&"roots/characters/nora.md"));
    assert!(roots.contains(&"roots/characters/tomas.md"));
    Ok(())
}

#[test]
fn it_marks_a_part_published_in_one_write() -> Tested {
    let (dir, space) = opened()?;
    let view = open(&space, SECOND)?;
    let info = done(space.publish_info(WORK.to_owned(), SECOND.to_owned()))?;
    assert_eq!(info["openComments"], 0);
    let receipt = done(space.publish_part(
        WORK.to_owned(),
        SECOND.to_owned(),
        None,
        view.revision,
        "2026-12-15".to_owned(),
        None,
    )?)?;
    assert_eq!(receipt["outcome"], "marked");
    let text = file(&dir, SECOND)?;
    assert!(
        text.contains("x-vivarium-published: \"2026-12-15\"")
            || text.contains("x-vivarium-published: 2026-12-15"),
        "{text}"
    );
    assert!(text.contains("Caminaron por el espigón"));
    Ok(())
}

/// Accepts every proposal of the close but the second, which it rejects.
fn decide_the_proposals(space: &Space, proposals: &[Value]) -> Tested {
    for (index, proposal) in proposals.iter().enumerate() {
        let choice = if index == 1 {
            json!({"kind": "reject", "reason": null})
        } else {
            json!({"kind": "accept", "edited": null})
        };
        done(space.decide_cycle_close(
            WORK.to_owned(),
            PART.to_owned(),
            proposal["id"].as_str().ok_or("id")?.to_owned(),
            choice.to_string(),
        )?)?;
    }
    Ok(())
}

#[test]
fn it_decides_the_proposals_of_a_close_and_keeps_a_snapshot_when_it_ends() -> Tested {
    let (dir, space) = opened()?;
    open(&space, PART)?;
    let close = done(space.cycle_close(WORK.to_owned(), PART.to_owned()))?;
    assert_eq!(close["prepared"], true);
    assert_eq!(close["keepsVersions"], true);
    let proposals = close["proposals"].as_array().ok_or("proposals")?;
    assert_eq!(proposals.len(), 3);
    let blocked = space.finish_cycle_close(WORK.to_owned(), PART.to_owned());
    assert!(matches!(blocked, Reviewed::Failed { .. }));
    decide_the_proposals(&space, proposals)?;
    let marta = fs::read_to_string(dir.path().join(WORK).join("roots/characters/marta.md"))?;
    assert!(marta.contains("Marta barrió el muelle cada mañana hasta el día dos"));
    let faro = fs::read_to_string(dir.path().join(WORK).join("roots/places/el-faro.md"))?;
    assert!(!faro.contains("espigón donde Tomás espera"));
    done(space.finish_cycle_close(WORK.to_owned(), PART.to_owned()))?;
    let versions = space.part_versions(WORK.to_owned(), PART.to_owned())?;
    assert!(
        versions
            .iter()
            .any(|version| version.name.starts_with("Ciclo cerrado"))
    );
    Ok(())
}
