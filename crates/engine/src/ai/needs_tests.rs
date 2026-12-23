//! The steps a proposal cannot skip and the material a run starts with, asked through the same door an
//! agent's calls come in by, on a real author space.

use std::error::Error;
use std::fs;
use std::path::PathBuf;
use std::sync::Arc;

use serde_json::{Value, json};
use tokio_util::sync::CancellationToken;

use super::chat;
use super::server::Vivarium;
use super::{close, context};
use crate::engine::tool_server_tests::{Run, opened};
use crate::payload::ReviewStage;

type Test = Result<(), Box<dyn Error>>;

const PART_2: &str = "branches/ep3-harvest-festival/ch-05-iris/part-2.md";
const NORA: &str = "roots/characters/nora.md";
const LINE: &str = "Cuando la campana dio las diez";

fn file(server: &Vivarium, id: &str) -> PathBuf {
    server.directory().path().join(id)
}

fn write(server: &Vivarium, id: &str, text: &str) -> Test {
    let file = file(server, id);
    fs::create_dir_all(file.parent().ok_or("no folder")?)?;
    fs::write(file, text)?;
    Ok(())
}

fn append(server: &Vivarium, id: &str, text: &str) -> Test {
    let before = fs::read_to_string(file(server, id))?;
    write(server, id, &format!("{before}\n{text}\n"))
}

fn work() -> Result<(Run, Vivarium), Box<dyn Error>> {
    let run = opened()?;
    let server = run.tools().ok_or("no server")?;
    write(
        &server,
        NORA,
        "---\ntype: Character\ntitle: Nora\n---\n\nNora guarda la llave del faro.\n",
    )?;
    Ok((run, server))
}

/// What the server answers an agent's call, and whether it was refused.
fn call(server: &Vivarium, name: &str, arguments: &Value) -> (bool, String) {
    let (answer, _) =
        server.call_as_agent(name, arguments.as_object().cloned().unwrap_or_default());
    let text = answer
        .content
        .first()
        .and_then(|content| content.as_text())
        .map(|text| text.text.clone())
        .unwrap_or_default();
    (answer.is_error == Some(true), text)
}

fn refused_for(server: &Vivarium, name: &str, arguments: &Value, step: &str) {
    let (refused, said) = call(server, name, arguments);
    assert!(refused, "{name} went through without {step}");
    assert!(said.contains(step), "{name} does not say {step}: {said}");
}

fn prose() -> Value {
    json!({ "quote": LINE, "replacement": "Cuando dieron las diez", "rationale": "Más corto." })
}

/// What the message of the reply puts in front of the model, as a chat gives it.
fn briefed(server: &Vivarium, task: &str) -> Result<String, Box<dyn Error>> {
    let briefing = context::gather(server, PART_2, Some(task));
    server.chat().ok_or("not a chat")?.give(briefing.receipts());
    Ok(briefing.whole())
}

#[test]
fn a_prose_proposal_needs_the_part_and_the_decisions_and_says_what_is_missing() -> Test {
    let (_run, server) = work()?;
    let chat = server.chatting(PART_2, "turn").ok_or("no chat")?;
    refused_for(&chat, "propose_prose", &prose(), "call read_branch");
    refused_for(&chat, "propose_prose", &prose(), "call read_decisions");
    call(&chat, "read_branch", &json!({ "branch": PART_2 }));
    refused_for(&chat, "propose_prose", &prose(), "call read_decisions");
    call(&chat, "read_decisions", &json!({}));
    let (refused, said) = call(&chat, "propose_prose", &prose());
    assert!(!refused, "{said}");
    Ok(())
}

#[test]
fn what_the_message_carries_counts_as_read_until_the_author_changes_it() -> Test {
    let (_run, server) = work()?;
    let chat = server.chatting(PART_2, "turn").ok_or("no chat")?;
    let material = briefed(&chat, "chat")?;
    assert!(material.contains(LINE), "the part goes in the message");
    assert!(material.contains("Who knows what at this point"));
    assert!(material.contains("The author's plot decisions in force"));
    let (refused, said) = call(&chat, "propose_prose", &prose());
    assert!(!refused, "{said}");

    append(&chat, PART_2, "Nora cerró la puerta.")?;
    refused_for(
        &chat,
        "propose_prose",
        &prose(),
        "its text has changed since you read it",
    );
    Ok(())
}

#[test]
fn a_root_is_proposed_on_only_once_it_has_been_read() -> Test {
    let (_run, server) = work()?;
    let chat = server.chatting(PART_2, "turn").ok_or("no chat")?;
    let change = json!({
        "target": NORA, "quote": "Nora guarda la llave del faro.",
        "replacement": "Nora perdió la llave del faro.", "rationale": "Lo dice la parte 2.",
    });
    refused_for(&chat, "propose_document", &change, "call read_root");
    call(&chat, "read_root", &json!({ "root": NORA }));
    let (_, said) = call(&chat, "propose_document", &change);
    assert!(!said.contains("was not taken yet"), "{said}");
    // An id that is no file of the work is the tool's to refuse, not a step to take first.
    let lost =
        json!({ "target": "roots/nada.md", "quote": "a", "replacement": "b", "rationale": "c" });
    let (refused, said) = call(&chat, "propose_document", &lost);
    assert!(refused && !said.contains("was not taken yet"), "{said}");
    Ok(())
}

#[test]
fn a_contradiction_needs_its_root_read_and_the_review_goes_on_after_the_refusal() -> Test {
    let (_run, server) = work()?;
    let review = server.reviewing(PART_2).ok_or("no review")?;
    let comment = json!({
        "branch": PART_2, "quote": LINE, "label": "continuidad",
        "rationale": "Nora aún no ha llegado.", "root": NORA,
    });
    let arguments = comment.as_object().cloned().unwrap_or_default();
    let (answer, stage) = review.call_as_agent("propose_comment", arguments);
    assert_eq!(answer.is_error, Some(true));
    assert_eq!(stage, Some(ReviewStage::Error), "no failure of the run");
    refused_for(&review, "propose_comment", &comment, "call read_root");
    call(&review, "read_root", &json!({ "root": NORA }));
    let (_, said) = call(&review, "propose_comment", &comment);
    assert!(!said.contains("was not taken yet"), "{said}");
    Ok(())
}

fn closing(server: Vivarium) -> Result<Vivarium, Box<dyn Error>> {
    server
        .for_close(Arc::new(close::Scope::for_test(
            PART_2,
            CancellationToken::new(),
        )))
        .ok_or_else(|| "no close".into())
}

#[test]
fn each_proposal_of_a_close_needs_the_read_it_comes_from() -> Test {
    let (_run, server) = work()?;
    let close = closing(server)?;
    let change = json!({ "path": NORA, "quote": "Nora", "replacement": "Nora", "rationale": "r" });
    refused_for(&close, "propose_change", &change, "call read_root");
    for (tool, read) in [
        ("propose_function", "read_character_functions"),
        ("propose_voice", "read_voice"),
        ("propose_decision", "read_decisions"),
    ] {
        refused_for(&close, tool, &json!({}), &format!("call {read}"));
    }
    call(&close, "read_character_functions", &json!({}));
    let (_, said) = call(
        &close,
        "propose_function",
        &json!({ "character": "Nora", "moves": "Encuentra la llave." }),
    );
    assert!(!said.contains("was not taken yet"), "{said}");
    Ok(())
}

/// What one run has read is not read by the next: every run is a model that starts with nothing.
#[test]
fn a_run_does_not_inherit_what_another_one_read() -> Test {
    let (_run, server) = work()?;
    let first = closing(server.clone())?;
    call(&first, "read_voice", &json!({}));
    refused_for(&closing(server)?, "propose_voice", &json!({}), "read_voice");
    Ok(())
}

#[test]
fn a_part_too_long_for_the_message_comes_with_its_beginning_and_is_not_taken_for_read() -> Test {
    let (_run, server) = work()?;
    append(&server, PART_2, &"Nora miró el faro. ".repeat(2_000))?;
    let chat = server.chatting(PART_2, "turn").ok_or("no chat")?;
    let material = briefed(&chat, "chat")?;
    assert!(material.contains("Only the beginning of the open part"));
    assert!(material.contains(LINE));
    refused_for(&chat, "propose_prose", &prose(), "call read_branch");
    Ok(())
}

/// With a passage quoted, the part it is from is the context: reading it gives all of it.
#[test]
fn a_part_with_a_quoted_passage_is_still_read_whole() -> Test {
    let (_run, server) = work()?;
    let mut scope = chat::Scope::for_test(PART_2, "turn");
    scope.quote = Some(LINE.to_owned());
    let chat = server.for_chat(Arc::new(scope)).ok_or("no chat")?;
    let (_, said) = call(&chat, "read_branch", &json!({ "branch": PART_2 }));
    assert!(
        said.contains(LINE) && said.len() > LINE.len() + 20,
        "{said}"
    );
    Ok(())
}

/// A long original of the bring-in read in one reply and finished in the next: the second reply reads the
/// archive too, so what it proposes says so.
#[test]
fn the_last_page_of_an_original_marks_the_reply_that_reads_it() -> Test {
    let (_run, server) = work()?;
    let original = "roots/archive/vieja.md";
    write(
        &server,
        original,
        &format!(
            "---\ntype: Character\ntitle: Vieja\n---\n\n{}\n",
            "Una línea del original.\n".repeat(4_000)
        ),
    )?;
    let slot = chat::Slot::new(Arc::new(chat::Scope::for_test(PART_2, "first")));
    let chat = server.for_chat_slot(slot.clone()).ok_or("no chat")?;
    let (refused, page) = call(&chat, "read_root", &json!({ "root": original }));
    assert!(!refused && page.contains("read_more"), "{page}");
    let answer = page
        .split("answer \"")
        .nth(1)
        .and_then(|rest| rest.split('"').next())
        .ok_or("no answer id")?
        .to_owned();

    let second = Arc::new(chat::Scope::for_test(PART_2, "second"));
    slot.set(second.clone());
    assert!(!second.reads_archive());
    let (refused, said) = call(&chat, "read_more", &json!({ "answer": answer, "page": 2 }));
    assert!(!refused, "{said}");
    assert!(second.reads_archive());
    Ok(())
}

const THREAD: &str = "---\ntype: Thread\ntitle: La carta\nx-vivarium-state: abierto\n";

/// «No se envía nunca» holds for what the engine puts in the message by itself, and for what it derives
/// from the root in every other read.
#[test]
fn a_root_set_to_never_is_not_in_the_message_nor_in_what_is_derived_from_it() -> Test {
    let (_run, server) = work()?;
    let secret = "roots/threads/la-carta.md";
    write(&server, secret, &format!("{THREAD}---\n\nLa abre Iris.\n"))?;
    let chat = server.clone().chatting(PART_2, "turn").ok_or("no chat")?;
    assert!(briefed(&chat, "chat")?.contains("La carta"));

    let kept = format!("{THREAD}x-vivarium-context: never\n---\n\nLa abre Iris.\n");
    write(&server, secret, &kept)?;
    let chat = server.clone().chatting(PART_2, "other").ok_or("no chat")?;
    assert!(!briefed(&chat, "chat")?.contains("La carta"));
    for read in ["read_story_state", "read_timeline", "read_setups"] {
        let (refused, said) = call(&chat, read, &json!({}));
        assert!(!refused && !said.contains("La carta"), "{read}: {said}");
    }
    let (refused, said) = call(&chat, "read_knowledge", &json!({ "root": secret }));
    assert!(refused && said.contains("never"), "{said}");
    Ok(())
}

/// What the engine puts in the message can come from an original of the bring-in: the reply is marked as
/// if it had read it.
#[test]
fn a_message_that_carries_an_original_is_marked_as_one_that_read_it() -> Test {
    let (_run, server) = work()?;
    let plain = context::gather(&server, PART_2, Some("chat"));
    assert!(!plain.archive);
    let original = "roots/archive/la-carta.md";
    write(
        &server,
        original,
        &format!("{THREAD}---\n\nLa abre Iris.\n"),
    )?;
    let chat = server.chatting(PART_2, "turn").ok_or("no chat")?;
    let marked = context::gather(&chat, PART_2, Some("chat"));
    assert_eq!(marked.archive, marked.whole().contains("La carta"));
    assert!(marked.archive);
    Ok(())
}
