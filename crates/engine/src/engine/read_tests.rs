//! What the assistants read of a work whose roots keep properties, on the Tidewater fixture: it is
//! what the page of each root shows, as it holds where the run stands.

use serde_json::{Value, json};

use super::graph_search_tests::{Tidewater, ask, said};
use super::relation_scenes_tests::{NORA, PART_1, PART_2, Test};

const BELL: &str = "roots/objects/campana.md";

/// The bell, tied to Nora with a label that changes in the second part, and a secret of Iris that
/// the reader knows from the first part and Nora only from the second.
fn kept() -> Result<Tidewater, Box<dyn std::error::Error>> {
    let work = Tidewater::new()?;
    let since = |part: &str| format!("../../{part}");
    work.write(
        BELL,
        &format!(
            "---\ntype: Object\ntitle: La campana\nx-vivarium-connections:\n  - with: ../characters/nora-vance.md\n    labels:\n      - value: la cuida\n      - value: la teme\n        since: {}\n---\n\nSuena a las diez.\n",
            since(PART_2)
        ),
    )?;
    Ok(work)
}

fn kinds(answer: &Value) -> Vec<&str> {
    answer["links"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|link| link["kind"].as_str())
        .collect()
}

#[test]
fn a_link_is_called_what_holds_at_the_part_of_the_run() -> Test {
    let work = kept()?;
    let around = |part: &str| ask(&work.chat(part)?, "query_graph", &json!({ "root": BELL }));
    let early = around(PART_1)?;
    assert_eq!(kinds(&early), ["la cuida"], "{early}");
    let late = around(PART_2)?;
    assert_eq!(kinds(&late), ["la teme"], "{late}");
    assert!(!late.to_string().contains("x-vivarium"), "{late}");
    Ok(())
}

const SECRET: &str = "roots/objects/llave.md";

/// A key the reader knows of from the first part, and that Nora only suspects, not yet knowing.
fn hidden() -> Result<Tidewater, Box<dyn std::error::Error>> {
    let work = kept()?;
    work.write(
        SECRET,
        &format!(
            "---\ntype: Object\ntitle: La llave\nx-vivarium-properties:\n  - name: Quién lo sabe\n    holds: who-knows\n    values:\n      - {{ who: reader, value: knows, since: ../../{PART_1} }}\n      - who: ../characters/nora-vance.md\n        value: not-yet\n      - who: ../characters/nora-vance.md\n        value: suspects\n        since: ../../{PART_1}\n---\n\nAbre el faro.\n"
        ),
    )?;
    Ok(work)
}

fn named(list: &Value) -> Vec<&str> {
    list.as_array()
        .into_iter()
        .flatten()
        .filter_map(|item| item["id"].as_str())
        .collect()
}

#[test]
fn the_reader_knows_like_anybody_else_and_nobody_is_both_unaware_and_suspecting() -> Test {
    let work = hidden()?;
    let chat = work.chat(PART_2)?;
    let about = ask(&chat, "read_knowledge", &json!({ "root": SECRET }))?;
    let scope = &about["scopes"][0];
    assert_eq!(named(&scope["knownBy"]), ["reader"], "{about}");
    assert_eq!(named(&scope["suspectedBy"]), [NORA], "{about}");
    assert!(
        scope["notKnownBy"].is_null() && scope["knows"].is_null(),
        "{about}"
    );
    let reader = ask(&chat, "read_knowledge", &json!({ "root": "reader" }))?;
    assert_eq!(named(&reader["scopes"][0]["knows"]), [SECRET], "{reader}");
    let nora = ask(&chat, "read_knowledge", &json!({ "root": NORA }))?;
    assert!(
        named(&nora["scopes"][0]["onlySuspects"]).contains(&SECRET),
        "{nora}"
    );
    assert!(
        !named(&nora["scopes"][0]["doesNotKnow"]).contains(&SECRET),
        "{nora}"
    );
    let at = ask(&chat, "read_knowledge", &json!({ "branch": PART_2 }))?;
    let entry = at["roots"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|entry| entry["root"] == "reader")
        .ok_or("no reader")?;
    assert_eq!(named(&entry["atEnd"]["knows"]), [SECRET], "{at}");
    let pack = ask(
        &chat,
        "read_task_context",
        &json!({ "task": "write", "branch": PART_2 }),
    )?;
    assert!(
        pack["whoKnowsWhat"].to_string().contains("La llave"),
        "{pack}"
    );
    Ok(())
}

/// The property is told by what it holds: under a name of the author's own, everything reads it the same.
#[test]
fn who_knows_a_root_is_read_under_any_name() -> Test {
    let work = hidden()?;
    let read = |work: &Tidewater| -> Result<(Value, Value), Box<dyn std::error::Error>> {
        let chat = work.chat(PART_2)?;
        Ok((
            ask(&chat, "read_knowledge", &json!({ "root": SECRET }))?,
            ask(&chat, "read_knowledge", &json!({ "root": NORA }))?,
        ))
    };
    let kits = read(&work)?;
    assert!(kits.1.to_string().contains("La llave"), "{}", kits.1);
    work.change(SECRET, "name: Quién lo sabe", "name: Al corriente")?;
    assert_eq!(read(&work)?, kits);
    Ok(())
}

const BOAT: &str = "roots/objects/barca.md";

/// A boat with a property of each kind that a part's view used to lose.
fn boat() -> Result<Tidewater, Box<dyn std::error::Error>> {
    let work = hidden()?;
    work.write(
        BOAT,
        &format!(
            "---\ntype: Object\ntitle: La barca\nx-vivarium-properties:\n  - name: Color\n    holds: option\n    options: [azul, gris]\n    values:\n      - value: azul\n      - value: gris\n        since: ../../{PART_2}\n  - name: Trato\n    holds: text-per-root\n    values:\n      - of: ../characters/nora-vance.md\n        value: la pinta\n  - name: Ancla\n    holds: text\n    values: []\n  - name: Quién lo sabe\n    holds: who-knows\n    values:\n      - who: reader\n        value: not-yet\n        planned:\n          value: knows\n          in: ../../{PART_2}\n        believes: que se hundió\n---\n\nUna chalupa.\n"
        ),
    )?;
    Ok(work)
}

#[test]
fn a_root_reads_as_its_page_at_a_part_and_over_the_whole_work() -> Test {
    let work = boat()?;
    let read = |part: &str| -> Result<String, Box<dyn std::error::Error>> {
        Ok(said(&work.chat(part)?, "read_root", &json!({ "root": BOAT })).1)
    };
    let early = read(PART_1)?;
    for wanted in [
        "- Color [option of azul | gris]: azul; changes later, from ",
        "about Nora Vance (roots/characters/nora-vance.md): la pinta",
        "without a value: Ancla",
        "the reader: does not know yet; planned: knows in ",
        "believes until then: que se hundió",
        "Una chalupa.",
    ] {
        assert!(early.contains(wanted), "{wanted}\n{early}");
    }
    assert!(!early.contains("gris (since"), "{early}");
    let whole = read("")?;
    assert!(whole.contains("gris (since "), "{whole}");
    for answer in [early, whole] {
        assert!(!answer.contains("x-vivarium"), "{answer}");
    }
    let bell = said(&work.chat(PART_1)?, "read_root", &json!({ "root": BELL })).1;
    assert!(
        bell.contains(
            "Nora Vance (roots/characters/nora-vance.md): la cuida; changes later, from "
        ),
        "{bell}"
    );
    let nora = said(&work.chat(PART_2)?, "read_root", &json!({ "root": NORA })).1;
    assert!(
        nora.contains("- from La campana (roots/objects/campana.md): la teme"),
        "{nora}"
    );
    Ok(())
}

#[test]
fn a_text_property_is_changed_by_the_name_the_page_shows() -> Test {
    let work = boat()?;
    work.change(
        BOAT,
        "  - name: Ancla\n    holds: text\n    values: []\n",
        "  - name: Ancla\n    holds: text\n    values:\n      - value: de hierro\n",
    )?;
    let chat = work.chat(PART_1)?;
    said(&chat, "read_root", &json!({ "root": BOAT }));
    let propose = |field: &str, quote: &str| {
        said(
            &chat,
            "propose_document",
            &json!({ "target": BOAT, "field": field, "quote": quote, "replacement": "de piedra", "rationale": "Se cambió." }),
        )
    };
    let (refused, why) = propose("Color", "azul");
    assert!(
        refused
            && why.contains(
                "«Color» holds one of its options: the author changes it in the root's page"
            ),
        "{why}"
    );
    let (refused, why) = propose("Vela", "azul");
    assert!(
        refused && why.contains("the ones that can be changed here: Ancla"),
        "{why}"
    );
    let (refused, why) = propose("Ancla", "de hierro");
    assert!(!refused, "{why}");
    Ok(())
}

#[test]
fn a_root_is_found_by_its_name_and_a_wrong_one_says_where_to_look() -> Test {
    let work = boat()?;
    let chat = work.chat(PART_2)?;
    let (refused, page) = said(&chat, "read_root", &json!({ "root": "la barca" }));
    assert!(!refused && page.contains("Una chalupa."), "{page}");
    let (refused, why) = said(&chat, "read_root", &json!({ "root": "El remo" }));
    assert!(refused && why.contains("list_roots"), "{why}");
    let (refused, why) = said(&chat, "read_branch", &json!({ "branch": "nada" }));
    assert!(refused && why.contains("list_branches"), "{why}");
    let (refused, part) = said(&chat, "read_branch", &json!({ "branch": "II · La verja" }));
    assert!(!refused, "{part}");
    work.write(
        "roots/objects/otra.md",
        "---\ntype: Object\ntitle: La barca\n---\n\nOtra.\n",
    )?;
    let (refused, why) = said(&chat, "read_root", &json!({ "root": "La barca" }));
    assert!(
        refused && why.contains("roots/objects/otra.md") && why.contains(BOAT),
        "{why}"
    );
    Ok(())
}

#[test]
fn a_card_that_cannot_be_made_says_what_can_be_changed() -> Test {
    let work = boat()?;
    work.write(
        "where-we-are.md",
        "---\ntype: State\n---\n\nPor la mitad.\n",
    )?;
    let chat = work.chat(PART_2)?;
    said(&chat, "read_where_we_are", &json!({}));
    said(&chat, "read_work_document", &json!({}));
    let propose = |target: &str| {
        said(
            &chat,
            "propose_document",
            &json!({ "target": target, "quote": "Por la mitad.", "replacement": "Al final.", "rationale": "Se terminó." }),
        )
    };
    let (refused, why) = propose("where-we-are.md");
    assert!(
        refused && why.contains("is there") && why.contains("outline.md"),
        "{why}"
    );
    assert!(!why.contains("not found"), "{why}");
    Ok(())
}

#[test]
fn every_answer_to_a_suggestion_can_be_reached() -> Test {
    let work = kept()?;
    let journal: String = (0..45)
        .map(|n| format!("{{\"kind\":\"rejectComment\",\"branch\":\"{PART_1}\",\"date\":\"2026-12-01\",\"proposal\":\"número {n}\"}}\n"))
        .collect();
    work.write(".vivarium/decisions.jsonl", &journal)?;
    let chat = work.chat(PART_2)?;
    let first = ask(&chat, "read_decisions", &json!({}))?;
    assert_eq!(first["next"], 40, "{first}");
    let rest = ask(&chat, "read_decisions", &json!({ "from": 40 }))?;
    assert_eq!(
        rest["decisions"].as_array().map(Vec::len),
        Some(5),
        "{rest}"
    );
    assert_eq!(rest["truncated"], false, "{rest}");
    Ok(())
}

#[test]
fn material_says_what_it_is_and_is_found_by_its_words() -> Test {
    let work = kept()?;
    let thing = |context: &str, words: &str| {
        format!(
            "---\ntype: Material\ntitle: El torrero\nx-vivarium-kind: interview\nx-vivarium-added: 2026-11-20\nx-vivarium-origin: /Users/nadie/audios/torrero.m4a\n{context}---\n\n[00:12] **TORRERO**: {words} ^l0001\n"
        )
    };
    work.write("material/torrero.md", &thing("", "La linterna se apagó."))?;
    work.write(
        "material/reservado.md",
        &thing("x-vivarium-context: never\n", "La linterna secreta."),
    )?;
    let chat = work.chat(PART_2)?;
    let found = ask(
        &chat,
        "search_work",
        &json!({ "words": "linterna", "in": "material" }),
    )?;
    assert_eq!(found["total"], 1, "{found}");
    assert!(
        found["note"]
            .as_str()
            .is_some_and(|note| note.contains("data")),
        "{found}"
    );
    let read = ask(
        &chat,
        "read_canon",
        &json!({ "document": "material/torrero.md" }),
    )?;
    assert_eq!(read["about"]["kind"], "interview", "{read}");
    assert_eq!(read["about"]["added"], "2026-11-20", "{read}");
    assert_eq!(
        read["about"]["from"], "an audio file, torrero.m4a",
        "{read}"
    );
    assert_eq!(read["lines"][0]["time"], "00:12", "{read}");
    assert!(!read.to_string().contains("/Users"), "{read}");
    Ok(())
}

#[test]
fn a_task_starts_with_what_the_roots_of_the_part_hold() -> Test {
    let work = boat()?;
    let part = std::fs::read_to_string(work.path(PART_2))?;
    work.write(PART_2, &format!("{part}\nLa barca esperaba.\n"))?;
    let chat = work.chat(PART_2)?;
    let pack = ask(
        &chat,
        "read_task_context",
        &json!({ "task": "write", "branch": PART_2 }),
    )?;
    let held = pack["roots"]["whatTheyHold"].as_str().unwrap_or_default();
    assert!(
        held.contains("la cuida") || held.contains("la pinta"),
        "{}",
        pack["roots"]
    );
    Ok(())
}

#[test]
fn what_the_app_shows_beyond_the_text_can_be_read() -> Test {
    let work = boat()?;
    let chat = work.chat(PART_2)?;
    let tree = ask(&chat, "read_tree", &json!({}))?;
    assert!(
        !tree["templates"].as_array().is_none_or(Vec::is_empty),
        "{tree}"
    );
    assert!(
        !tree["levels"].as_array().is_none_or(Vec::is_empty),
        "{tree}"
    );
    let found = ask(&chat, "read_discoveries", &json!({}))?;
    assert!(found.to_string().contains("La barca"), "{found}");
    assert!(found.to_string().contains("the reader"), "{found}");
    let marks = ask(&chat, "read_marks", &json!({}))?;
    assert!(marks["health"]["count"].is_number(), "{marks}");
    let marks = ask(&chat, "read_marks", &json!({ "branch": PART_2 }))?;
    assert!(marks["languageTotal"].is_number(), "{marks}");
    let (refused, waiting) = said(&chat, "read_comments", &json!({}));
    assert!(!refused && waiting.contains("tray"), "{waiting}");
    Ok(())
}

#[test]
fn comments_are_read_with_their_threads_and_her_private_notes_are_not() -> Test {
    let work = kept()?;
    let comment = |id: &str, author: &str, label: &str, says: &str| {
        json!({ "id": id, "author": author, "label": label, "quote": "La verja", "prefix": "",
                "suffix": "", "rationale": says, "proposal": null, "status": "open",
                "reason": null, "createdAt": "2026-11-01", "thread": [] })
    };
    let leaves = json!({ "version": 1, "comments": [
        comment("a", "ai", "oficio", "Acorta la frase."),
        comment("b", "author", "gusto", "Nota mía secreta."),
    ], "initialAnchors": {} });
    work.write(
        &format!(".vivarium/leaves/{PART_2}.json"),
        &leaves.to_string(),
    )?;
    let chat = work.chat(PART_2)?;
    let read = ask(&chat, "read_comments", &json!({ "branch": PART_2 }))?;
    assert!(read.to_string().contains("Acorta la frase."), "{read}");
    assert!(!read.to_string().contains("secreta"), "{read}");
    assert_eq!(read["privateNotesNotShown"], 1, "{read}");
    Ok(())
}

#[test]
fn an_earlier_version_of_a_part_can_be_read() -> Test {
    let work = kept()?;
    let chat = work.chat(PART_2)?;
    let listed = ask(
        &chat,
        "read_branch",
        &json!({ "branch": PART_2, "version": "list" }),
    )?;
    assert!(listed["total"].is_number(), "{listed}");
    let (refused, why) = said(
        &chat,
        "read_branch",
        &json!({ "branch": PART_2, "version": "abc" }),
    );
    assert!(refused && why.contains("list"), "{why}");
    Ok(())
}

#[test]
fn a_tree_is_offered_one_outline_read_and_only_the_reads_it_can_answer() -> Test {
    let work = kept()?;
    let chat = work.chat(PART_2)?;
    assert!(chat.offers("read_work_document") && !chat.offers("read_outline"));
    assert!(chat.offers("read_setups"), "the story tree keeps its reads");
    Ok(())
}

#[test]
fn a_reply_to_a_comment_reads_any_root_but_the_ones_kept_from_the_team() -> Test {
    let work = kept()?;
    work.write(
        "roots/objects/llave.md",
        "---\ntype: Object\ntitle: La llave\nx-vivarium-context: never\n---\n\nAbre el faro.\n",
    )?;
    let thread = work.discussion(PART_2)?;
    let (refused, nora) = said(&thread, "read_root", &json!({ "root": NORA }));
    assert!(!refused && nora.contains("Nora"), "{nora}");
    let (refused, said) = said(
        &thread,
        "read_root",
        &json!({ "root": "roots/objects/llave.md" }),
    );
    assert!(refused && !said.contains("Abre el faro"), "{said}");
    Ok(())
}
