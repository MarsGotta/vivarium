//! A conversation of the chat kept as a note of the notebook: whole, in the author's own files, and never taken for something
//! the author decided.

use std::fs;

use serde_json::{Value, json};

use crate::base::error::EngineError;
use crate::base::locks::lock;
use crate::notebook::api::marks::MarkedEntry;
use crate::notebook::api::tests::decisions::{told, write};
use crate::team::api::tests::tool_server::{PART_1, PART_2, Run, Test, WORK, text};
use crate::text::payload::Block;

const CONVERSATION: &str = "22222222-3333-4444-5555-666666666666";

fn turn(id: &str, branch: Option<&str>, question: &str, answer: &str) -> Value {
    json!({
        "id": id, "branch": branch.map(|id| json!({ "id": id, "label": "Parte" })), "quote": null,
        "question": question, "model": null, "reading": [], "answer": answer,
        "stage": if answer.is_empty() { "error" } else { "done" }, "resetAt": null, "proposals": [], "branchProposals": []
    })
}

fn talk(run: &Run, turns: &[Value]) -> Test {
    let conversation = json!({
        "version": 1, "id": CONVERSATION, "title": "¿Y si la barca se hunde?",
        "updatedAt": "2026-12-19T10:00:00Z", "turns": turns
    });
    write(
        run,
        &format!(".vivarium/conversations/{CONVERSATION}.json"),
        &conversation.to_string(),
    )
}

fn save(run: &Run) -> Result<MarkedEntry, EngineError> {
    run.engine.save_conversation_as_note(WORK, CONVERSATION)
}

fn file(run: &Run, id: &str) -> std::path::PathBuf {
    run.space.path().join(WORK).join(id)
}

#[test]
fn a_conversation_becomes_a_note_with_what_was_asked_and_answered() -> Test {
    let run = told()?;
    let mut first = turn(
        "1",
        Some(PART_2),
        "¿Y si la barca se hunde?\n\n¿Quién lo cuenta?",
        "Lo cuenta Theo.\n\n- Desde el muelle\n- Al día siguiente\n",
    );
    first["quote"] = json!("la barca de Iris");
    talk(
        &run,
        &[
            first,
            turn("2", None, "¿Sigues ahí?", ""),
            turn("3", Some(PART_2), "¿Y Lena?", "Lena no lo sabe."),
        ],
    )?;
    let saved = save(&run)?;
    assert_eq!(saved.entry.id, "notebook/notes/y-si-la-barca-se-hunde.md");
    assert_eq!(saved.entry.kind, "note");
    assert_eq!(saved.entry.title, "¿Y si la barca se hunde?");
    assert_eq!(saved.entry.about.as_deref(), Some(PART_2));
    assert_eq!(saved.entry.conversation.as_deref(), Some(CONVERSATION));
    let day = run.engine.today();
    assert_eq!(saved.entry.date.as_deref(), day.get(..10));
    assert_eq!(
        vivarium_core::split(&fs::read_to_string(file(&run, &saved.entry.id))?)
            .body
            .trim(),
        "**Tú**\n\n«la barca de Iris»\n\n¿Y si la barca se hunde?\n\n¿Quién lo cuenta?\n\n**La IA**\n\nLo cuenta Theo.\n\n- Desde el muelle\n- Al día siguiente\n\n**Tú**\n\n¿Y Lena?\n\n**La IA**\n\nLena no lo sabe.",
        "a question nobody answered is left out"
    );
    let notes = run.engine.notebook(WORK)?;
    let notes = notes.sections.iter().find(|section| section.kind == "note");
    assert_eq!(notes.map(|section| section.entries.len()), Some(1));
    Ok(())
}

#[test]
fn saving_it_again_makes_another_note_and_each_can_be_taken_back() -> Test {
    let run = told()?;
    talk(&run, &[turn("1", Some(PART_2), "¿Y Lena?", "No lo sabe.")])?;
    let first = save(&run)?;
    let second = save(&run)?;
    assert_ne!(first.entry.id, second.entry.id);
    let token = second.undo.undo.ok_or("no way back")?;
    run.engine.take_back(WORK, &token)?;
    assert!(file(&run, &first.entry.id).is_file());
    assert!(!file(&run, &second.entry.id).exists());
    Ok(())
}

#[test]
fn a_note_is_about_a_part_only_when_the_whole_conversation_is() -> Test {
    let run = told()?;
    talk(
        &run,
        &[
            turn("1", Some(PART_1), "¿Y Lena?", "No lo sabe."),
            turn("2", Some(PART_2), "¿Y Theo?", "Tampoco."),
        ],
    )?;
    assert_eq!(save(&run)?.entry.about, None);
    talk(
        &run,
        &[turn(
            "1",
            Some("branches/gone/branch.md"),
            "¿Y Lena?",
            "No.",
        )],
    )?;
    assert_eq!(save(&run)?.entry.about, None, "a part that is gone");
    Ok(())
}

#[test]
fn a_conversation_with_no_answer_or_that_is_not_one_leaves_no_note() -> Test {
    let run = told()?;
    talk(&run, &[turn("1", None, "¿Sigues ahí?", "")])?;
    assert!(save(&run).is_err());
    for bad in ["../index", "22222222-3333-4444-5555-666666666667"] {
        assert!(run.engine.save_conversation_as_note(WORK, bad).is_err());
    }
    assert!(!file(&run, "notebook/notes").exists());
    Ok(())
}

#[test]
fn a_note_is_never_told_as_decided_nor_searched_for_old_versions() -> Test {
    let run = told()?;
    talk(
        &run,
        &[turn("1", None, "¿Qué pasaba?", "Iris esperaba con Nora.")],
    )?;
    let saved = save(&run)?;
    let places = run.engine.retired_everywhere(WORK)?;
    assert!(!places.is_empty());
    assert!(places.iter().all(|place| place.id != saved.entry.id));
    let server = lock(&run.engine.server).vivarium.clone();
    let server = server.ok_or("no serving work")?;
    let asked = json!({ "kind": "note" })
        .as_object()
        .cloned()
        .unwrap_or_default();
    let read: Value = serde_json::from_str(&text(&server.try_tool("read_notebook", asked)))?;
    assert_eq!(read["kinds"][0]["entries"][0]["savedFromChat"], true);
    let rule = read["note"].as_str().unwrap_or_default();
    assert!(rule.contains("never something decided"), "{rule}");
    Ok(())
}

#[test]
fn each_answer_is_under_the_name_of_its_ai_and_its_proposals_follow_it() -> Test {
    let run = told()?;
    let mut first = turn("1", Some(PART_2), "¿Y Lena?", "Lo sabe.");
    first["model"] = json!("claude-sonnet");
    first["proposals"] = json!([{
        "id": "p1", "target": "outline.md", "label": "", "quote": "", "replacement": "Lena lo sabe.",
        "rationale": "", "status": "accepted", "revision": "r"
    }]);
    let mut second = turn("2", None, "¿Y Theo?", "No.");
    second["model"] = json!("codex");
    talk(&run, &[first, second])?;
    let saved = save(&run)?;
    let page = run.engine.read_note(WORK, &saved.entry.id)?;
    let who: Vec<&str> = page
        .parts
        .iter()
        .filter_map(|part| part.speaker.as_deref())
        .collect();
    assert_eq!(
        who,
        [
            "Tú",
            "Claude",
            "Propuesta para Parte · la aceptaste",
            "Tú",
            "Codex"
        ]
    );
    let [Block::Paragraph { runs, .. }] = &page.parts[2].blocks[..] else {
        return Err(format!("{:?}", page.parts[2].blocks).into());
    };
    let said: String = runs.iter().map(|run| run.text.as_str()).collect();
    assert_eq!(said, "Lena lo sabe.");
    Ok(())
}
