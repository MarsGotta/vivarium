//! Draft history against a real author space: restoring, and an accept that did not complete.

use std::error::Error;
use std::fs;
use std::path::Path;
use std::sync::mpsc;

use serde_json::{Value, json};

use crate::engine::Engine;
use crate::store;
use crate::team::drafts::{DraftAction, DraftState};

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

/// The part with the text of `body` and a draft of two paragraphs, «Iris dejó el farol.» and «Nora bajó.», accepted into it.
fn accepted_in(space: &Path, body: &str) -> Test {
    let work = space.join(WORK);
    let head = branch("part", "draft");
    fs::write(work.join(PART), format!("{head}\n{body}"))?;
    let mut draft = version("v1", false);
    draft["paragraphs"] = json!([
        [{ "text": "Iris dejó ", "bold": false, "italic": false }, { "text": "el farol.", "bold": false, "italic": true }],
        [{ "text": "Nora bajó.", "bold": false, "italic": false }],
    ]);
    seed(
        space,
        &json!({ "active": null, "entries": [draft], "pending": null }),
    )?;
    fs::write(
        work.join(".vivarium/decisions.jsonl"),
        format!(
            "{}\n",
            json!({ "date": "2026-12-09", "branch": PART, "kind": "acceptDraft", "decisionId": "d1", "draftId": "v1", "paragraphs": [] })
        ),
    )?;
    Ok(())
}

#[test]
fn e83_what_she_accepted_is_found_where_the_part_holds_it() -> Test {
    let (_engine, space) = started()?;
    let whole = "El muelle olía a sal.\n\nIris dejó *el farol.*\n\nNora bajó.\n\nLlovía.\n";
    accepted_in(space.path(), whole)?;
    let work = store::Directory::open(&space.path().join(WORK))?;
    let read = || -> Result<vivarium_core::Document, Box<dyn Error>> {
        let source = fs::read_to_string(space.path().join(WORK).join(PART))?;
        Ok(vivarium_core::Document::parse_as(source, false))
    };

    let document = read()?;
    let found =
        crate::team::api::drafts::accepted_passage(&work, PART, &document).ok_or("not found")?;
    let blocks: Vec<_> = document.blocks()[1..3]
        .iter()
        .map(|block| block.id.clone())
        .collect();
    let read_in: Vec<_> = found.iter().map(|range| range.block_id.clone()).collect();
    assert_eq!(read_in, blocks);
    assert_eq!((found[0].start, found[0].end), (0, 19));

    accepted_in(space.path(), "Iris dejó el farol.\n\nNora subió.\n")?;
    assert!(
        crate::team::api::drafts::accepted_passage(&work, PART, &read()?).is_none(),
        "she has changed it since"
    );
    Ok(())
}

/// The part holding `body`, with a draft waiting that was asked at the end of `paragraph`, block `index` of this very
/// file by the count of whoever kept it. What comes back is the block the draft would go to, and the part's blocks.
fn waiting_at(
    body: &str,
    index: usize,
    paragraph: &str,
) -> Result<(DraftState, Vec<String>), Box<dyn Error>> {
    let (engine, space) = started()?;
    let path = space.path().join(WORK).join(PART);
    fs::write(&path, format!("{}\n{body}", branch("part", "draft")))?;
    let mut draft = version("v1", false);
    draft["anchor"] = json!({
        "revision": store::hash(&fs::read(&path)?),
        "index": index, "paragraph": paragraph, "offset": paragraph.len(),
    });
    seed(
        space.path(),
        &json!({ "active": "v1", "entries": [draft], "pending": null }),
    )?;
    let view = engine.open_branch(WORK, PART)?;
    let blocks = view
        .blocks
        .iter()
        .map(|block| block.id().to_owned())
        .collect();
    Ok((engine.draft_state(WORK, PART)?, blocks))
}

fn goes_to(state: &DraftState) -> Option<&str> {
    state.cursor.as_ref().map(|cursor| cursor.block_id.as_str())
}

#[test]
fn a_draft_whose_block_number_holds_other_words_goes_after_the_words_it_was_asked_at() -> Test {
    let body = "Nora llega.\n\nIris espera en el muelle.\n\nTheo calla.\n";
    let (state, blocks) = waiting_at(body, 2, "Iris espera en el muelle.")?;
    assert!(!state.stale, "nothing changed in the part");
    assert_eq!(goes_to(&state), Some(blocks[1].as_str()));
    Ok(())
}

#[test]
fn a_draft_asked_at_one_of_two_equal_paragraphs_goes_to_that_one() -> Test {
    let body = "Nora espera.\n\nTheo calla.\n\nNora espera.\n";
    let (state, blocks) = waiting_at(body, 2, "Nora espera.")?;
    assert!(!state.stale);
    assert_eq!(goes_to(&state), Some(blocks[2].as_str()));
    Ok(())
}

#[test]
fn a_draft_never_goes_past_its_number_to_other_words_that_say_the_same() -> Test {
    let body = "1. Nora llama a la puerta.\n\n   —No.\n\n   Theo insiste.\n\n   —No.\n\n2. Nora se va.\n\nLena lo cuenta:\n\n   —No.\n\nFin.\n";
    let (state, _) = waiting_at(body, 1, "   —No.")?;
    assert!(state.stale, "it was asked inside the first item");
    assert_eq!(goes_to(&state), None);
    Ok(())
}

#[test]
fn a_draft_whose_words_are_said_again_further_down_goes_to_its_item() -> Test {
    let body = "1. Theo calla.\n\n    Nora espera.\n\n1. Theo calla.\n";
    let (state, blocks) = waiting_at(body, 0, "1. Theo calla.")?;
    assert!(!state.stale);
    assert_eq!(goes_to(&state), Some(blocks[0].as_str()));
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
