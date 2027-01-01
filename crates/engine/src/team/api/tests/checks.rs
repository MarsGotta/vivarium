//! What is checked before the author sees a proposal or an answer, on a real work: each proposal tool
//! holds once what she ruled out and then lets it through with a warning, a reply's quotes are found
//! where they are, and an acceptance she took back is not told as standing.

use std::error::Error;
use std::fs;
use std::sync::{Arc, Mutex};

use rmcp::model::CallToolResult;
use serde_json::{Value, json};
use vivarium_core::{Document, split};

use crate::base::locks::lock;
use crate::notebook::api::tests::decisions::{DECISION, decision, write};
use crate::store::Directory;
use crate::team::api::tests::tool_server::{PART_1, PART_2, Run, Test, WORK, opened, text};
use crate::team::chat::{self, ChatCitation, ChatPlaceKind, Conversation, settle_citations};
use crate::team::closing::CloseWriter as Writer;
use crate::team::tools::Vivarium;
use crate::writing::comments::CommentAction;
use crate::writing::open_part::editor_edits;

const RETIRED: &str = "Iris esperaba con Nora";
const OUTLINE: &str =
    "---\ntype: Outline\ntitle: Escaleta\n---\n\nEl faro se apaga en el tercer acto.\n";
const NORA: &str = "roots/characters/nora.md";

/// Tidewater with a decision in force, caps of the author's, an Outline and a root.
fn ruled() -> Result<Run, Box<dyn Error>> {
    let run = opened()?;
    write(&run, DECISION, &decision(&[RETIRED], "decidida"))?;
    write(&run, "outline.md", OUTLINE)?;
    write(
        &run,
        NORA,
        "---\ntype: Character\ntitle: Nora\n---\n\nNora guarda las cartas en el abrigo desde el otoño.\n",
    )?;
    fs::create_dir_all(run.space.path().join("voice"))?;
    fs::write(
        run.space.path().join("voice/caps.md"),
        "# Topes\n\n## Todas mis obras\n\n- Prohibido: de repente\n- Límite: faro = 1\n- Dialecto: neutro\n",
    )?;
    Ok(run)
}

fn serving(run: &Run) -> Result<Vivarium, Box<dyn Error>> {
    Ok(run.tools().ok_or("no serving work")?)
}

fn ask(server: &Vivarium, name: &str, arguments: Value) -> CallToolResult {
    server.try_tool(name, arguments.as_object().cloned().unwrap_or_default())
}

/// The first call is held with `faults` named, and the same call again goes through.
fn held_once(server: &Vivarium, name: &str, arguments: &Value, faults: &[&str]) -> Test {
    let first = ask(server, name, arguments.clone());
    assert_eq!(first.is_error, Some(true), "{}", text(&first));
    let said = text(&first);
    assert!(said.starts_with("Check before proposing: "), "{said}");
    for fault in faults {
        assert!(said.contains(fault), "{fault} is not in {said}");
    }
    let second = ask(server, name, arguments.clone());
    assert_ne!(second.is_error, Some(true), "{}", text(&second));
    Ok(())
}

#[test]
fn a_prose_proposal_is_held_once_and_then_carries_the_warning() -> Test {
    let run = ruled()?;
    let server = serving(&run)?.chatting(PART_2, "turn").ok_or("no chat")?;
    let arguments = json!({
        "quote": "Durante un rato solo se oyó el agua contra los pilotes.",
        "replacement": "De repente Iris esperaba con Nora bajo el faro.",
        "rationale": "Más tensión.",
    });
    held_once(
        &server,
        "propose_prose",
        &arguments,
        &["«de repente»", "decision «Nora espera sola»", "«faro»"],
    )?;
    let kept = server.held_prose();
    assert_eq!(kept.len(), 1);
    assert!(kept[0].starts_with("Más tensión.\n\nOjo: "), "{}", kept[0]);
    assert!(kept[0].contains("«de repente» está entre las formas que prohíbes"));
    Ok(())
}

#[test]
fn a_document_proposal_is_held_only_for_a_retired_version() -> Test {
    let run = ruled()?;
    let server = serving(&run)?.chatting(PART_2, "turn").ok_or("no chat")?;
    let arguments = json!({
        "target": "outline.md",
        "quote": "El faro se apaga en el tercer acto.",
        "replacement": "De repente Iris esperaba con Nora en el faro.",
        "rationale": "Orden.",
    });
    held_once(
        &server,
        "propose_document",
        &arguments,
        &["«Iris esperaba con Nora»"],
    )?;
    let card = server.held_cards().pop().ok_or("no card")?;
    assert_eq!(
        card.rationale,
        "Orden.\n\nOjo: «Iris esperaba con Nora» cuenta la versión que la decisión «Nora espera sola» sustituyó."
    );
    Ok(())
}

#[test]
fn a_comments_suggestion_is_held_once_and_a_dialect_form_is_named() -> Test {
    let run = ruled()?;
    let server = serving(&run)?;
    let arguments = json!({
        "branch": PART_2,
        "quote": "No hace falta que te quedes",
        "label": "voz",
        "rationale": "Más directa.",
        "proposal": "No tenés que quedarte",
    });
    held_once(&server, "propose_comment", &arguments, &["«tenés»"])?;
    let leaves = fs::read_to_string(
        run.space
            .path()
            .join(WORK)
            .join(".vivarium/leaves/branches/ep3-harvest-festival/ch-05-iris/part-2.md.json"),
    )?;
    assert!(
        leaves.contains("Más directa.\\n\\nOjo: «tenés»"),
        "{leaves}"
    );
    Ok(())
}

#[test]
fn a_draft_is_held_once_and_says_so_in_its_note() -> Test {
    let run = ruled()?;
    let server = serving(&run)?.drafting(PART_2).ok_or("no draft")?;
    let arguments = json!({
        "prose": "De repente sonó la sirena.",
        "advances": "La salida.",
        "invented": "La sirena.",
        "decided": "Nada.",
    });
    held_once(&server, "propose_draft", &arguments, &["«de repente»"])
}

#[test]
fn a_close_holds_a_retired_version_and_a_propagation_leaves_it_to_its_writer() -> Test {
    let run = ruled()?;
    let notes: Arc<Mutex<Vec<Option<String>>>> = Arc::default();
    let writer = |notes: Arc<Mutex<Vec<Option<String>>>>| -> Writer {
        Box::new(move |_, change| {
            lock(&notes).push(change.note);
            Ok("id".to_owned())
        })
    };
    let arguments = json!({
        "path": NORA,
        "quote": "Nora guarda las cartas",
        "replacement": "Iris esperaba con Nora y guarda las cartas",
    });
    let close = serving(&run)?
        .closing_of(PART_1, writer(notes.clone()), false)
        .ok_or("no close")?;
    held_once(
        &close,
        "propose_change",
        &arguments,
        &["«Nora espera sola»"],
    )?;
    let propagation = serving(&run)?
        .closing_of(PART_1, writer(notes.clone()), true)
        .ok_or("no propagation")?;
    let through = ask(&propagation, "propose_change", arguments);
    assert_ne!(through.is_error, Some(true), "{}", text(&through));
    let notes = lock(&notes);
    assert!(
        notes[0]
            .as_deref()
            .is_some_and(|note| note.starts_with("Ojo: "))
    );
    assert_eq!(notes[1], None);
    Ok(())
}

/// The citations of an answer to a question about `PART_2`.
fn cited(
    run: &Run,
    question: &str,
    answer: &str,
) -> Result<(Vec<ChatCitation>, String), Box<dyn Error>> {
    let mut conversation: Conversation = serde_json::from_value(json!({
        "version": 1, "id": "chat", "title": "Chat", "updatedAt": "2026-12-19T10:00:00Z",
        "turns": [{
            "id": "turn", "branch": { "id": PART_2, "label": "Parte 2" }, "quote": null,
            "question": question, "model": null, "reading": [], "answer": answer,
            "stage": "done", "resetAt": null, "proposals": [], "branchProposals": []
        }]
    }))?;
    let work = Directory::open(&run.space.path().join(WORK))?;
    let server = serving(run)?;
    settle_citations(
        &work,
        server.kit(),
        &mut conversation,
        &["la barca se hunde sin aviso"],
    );
    let turn = conversation.turns.pop().ok_or("no turn")?;
    Ok((turn.citations, turn.answer))
}

/// Where a quote was found: the kind of place and its id, and the words as saved.
type Found<'a> = (Option<(ChatPlaceKind, &'a str)>, Option<&'a str>);

/// Where each quote of an answer was found, with the words as saved.
fn places(citations: &[ChatCitation]) -> Vec<Found<'_>> {
    citations
        .iter()
        .map(|cited| {
            let place = cited.place.as_ref();
            (
                place.map(|place| (place.kind, place.id.as_str())),
                place.and_then(|place| place.quote.as_deref()),
            )
        })
        .collect()
}

#[test]
fn each_quote_is_found_where_it_is_and_one_that_is_nowhere_has_no_place() -> Test {
    let run = ruled()?;
    write(
        &run,
        "canon/episodio-1.md",
        "---\ntype: Canon\ntitle: Episodio 1\n---\n\n**Theo**: La marea no espera a nadie esta noche.\n",
    )?;
    let answer = "En esta parte «cuando la campana dio las diez». La publicada dice «la parte publicada está aquí», la ficha «guarda las cartas en el abrigo», la escaleta “el faro se apaga en el tercer acto”, el canon «La marea no espera a nadie» y en ningún sitio «el barco zarpó al amanecer».";
    write(
        &run,
        PART_1,
        "---\ntype: Branch\nx-vivarium-level: part\nstatus: stable\nx-vivarium-order: 1\n---\n\nLa parte publicada está aquí.\n",
    )?;
    let (citations, _) = cited(&run, "¿Qué pasa?", answer)?;
    assert_eq!(
        places(&citations),
        [
            (
                Some((ChatPlaceKind::Branch, PART_2)),
                Some("Cuando la campana dio las diez")
            ),
            (
                Some((ChatPlaceKind::Branch, PART_1)),
                Some("La parte publicada está aquí")
            ),
            (
                Some((ChatPlaceKind::Root, NORA)),
                Some("guarda las cartas en el abrigo")
            ),
            (
                Some((ChatPlaceKind::Document, "outline.md")),
                Some("El faro se apaga en el tercer acto")
            ),
            (
                Some((ChatPlaceKind::Document, "canon/episodio-1.md")),
                Some("La marea no espera a nadie")
            ),
            (None, None),
        ]
    );
    Ok(())
}

#[test]
fn a_quote_of_the_outline_is_told_with_the_name_she_gave_it() -> Test {
    let run = ruled()?;
    run.engine.set_outline_name(WORK, Some("Mapa de mareas"))?;
    let answer = "El mapa dice «el faro se apaga en el tercer acto».";
    let (citations, _) = cited(&run, "¿Qué pasa?", answer)?;
    let label = |place: &chat::ChatPlace| place.label.clone();
    let labels: Vec<_> = citations
        .iter()
        .map(|cited| cited.place.as_ref().map(label))
        .collect();
    assert_eq!(labels, [Some("Mapa de mareas".to_owned())]);
    Ok(())
}

#[test]
fn her_question_and_the_replys_cards_are_no_citations_and_unknown_links_are_words() -> Test {
    let run = ruled()?;
    let answer = "Preguntas por «si el faro debería seguir apagado». Propongo «la barca se hunde sin aviso». Mira [Nora](roots/characters/nora.md), [Lena](roots/characters/lena.md) y [la web](https://example.com/a.md).";
    let (citations, answer) = cited(&run, "¿Ves si el faro debería seguir apagado?", answer)?;
    assert!(citations.is_empty(), "{citations:?}");
    assert!(
        answer.contains("Mira [Nora](roots/characters/nora.md), Lena y [la web]"),
        "{answer}"
    );
    Ok(())
}

/// Accepts a comment that replaces «sal» in the open part, and returns the revision left.
fn accepted(run: &Run, server: &Vivarium) -> Result<String, Box<dyn Error>> {
    let proposed = ask(
        server,
        "propose_comment",
        json!({
            "branch": PART_2, "quote": "sal", "label": "voz",
            "rationale": "Más precisa.", "proposal": "salitre",
        }),
    );
    assert_ne!(proposed.is_error, Some(true), "{}", text(&proposed));
    let shown = run.engine.open_branch(WORK, PART_2)?;
    let card = shown
        .comments
        .as_deref()
        .and_then(<[_]>::first)
        .ok_or("no card")?;
    let accepted = run.engine.comment_action(
        WORK,
        PART_2,
        &shown.revision,
        CommentAction::Accept {
            id: card.comment.id.clone(),
            ranges: card.ranges.clone(),
            quote: "sal".to_owned(),
            proposal: "salitre".to_owned(),
            replacement: None,
        },
    )?;
    Ok(accepted.revision)
}

fn decisions(server: &Vivarium) -> Result<Value, Box<dyn Error>> {
    let answer = ask(server, "read_decisions", json!({}));
    Ok(serde_json::from_str::<Value>(&text(&answer))?["decisions"][0].clone())
}

/// The open part's file and what it said before anything was accepted in it.
fn original(run: &Run) -> Result<(std::path::PathBuf, String), Box<dyn Error>> {
    let part = run.space.path().join(WORK).join(PART_2);
    let source = fs::read_to_string(&part)?;
    Ok((part, source))
}

#[test]
fn an_acceptance_she_took_back_is_told_as_undone() -> Test {
    let run = opened()?;
    let server = serving(&run)?;
    let (part, original) = original(&run)?;
    let revision = accepted(&run, &server)?;
    assert_eq!(decisions(&server)?["decision"], "accepted");

    let undone = editor_edits(&Document::parse(original.clone()));
    run.engine
        .save_branch(WORK, PART_2, undone, &revision, false, None)?;
    assert_eq!(
        split(&fs::read_to_string(&part)?).body,
        split(&original).body
    );
    let told = decisions(&server)?;
    assert_eq!(told["decision"], "accepted and then undone by the author");
    assert!(
        told["today"]
            .as_str()
            .is_some_and(|today| today.contains("olía a sal y"))
    );
    Ok(())
}

#[test]
fn a_run_on_another_part_is_told_of_the_undoing_and_not_what_the_part_says() -> Test {
    let run = opened()?;
    let server = serving(&run)?;
    let (part, original) = original(&run)?;
    accepted(&run, &server)?;
    fs::write(&part, original)?;
    let other = decisions(&server.reviewing(PART_1).ok_or("no review")?)?;
    assert_eq!(other["decision"], "accepted and then undone by the author");
    assert_eq!(other["today"], Value::Null);
    Ok(())
}

#[test]
fn an_acceptance_written_over_is_told_as_changed() -> Test {
    let run = opened()?;
    let server = serving(&run)?;
    let (part, original) = original(&run)?;
    accepted(&run, &server)?;
    fs::write(
        &part,
        original.replace("olía a sal y a gasóleo", "olía a algas y a brea"),
    )?;
    assert_eq!(
        decisions(&server)?["decision"],
        "accepted, and the passage has changed since"
    );
    Ok(())
}
