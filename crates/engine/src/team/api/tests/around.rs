//! What reaches an assistant of what a work says only once: the roots around a part, the author's
//! working notes, the tone and the notebook, on the Tidewater fixture.

use serde_json::{Value, json};

use crate::roots::api::tests::relation_scenes::{NORA, PART_1, PART_2, RELATION, Test};
use crate::team::api::tests::graph_search::{Tidewater, ask, ids, said};

const ARC: &str = "roots/objects/campana.md";
const NOTES: &str = "branches/ep3-harvest-festival/notes.md";
const EPISODE: &str = "branches/ep3-harvest-festival/branch.md";
const PLAIN: &str = "notebook/notes/faro.md";

/// Tidewater with a second part that is called by its number, an arc told part by part, the working
/// notes of the episode, a tone, and three decisions of which the oldest is about that part.
fn told() -> Result<Tidewater, Box<dyn std::error::Error>> {
    let work = Tidewater::new()?;
    work.write(
        PART_2,
        "---\ntype: Branch\nx-vivarium-level: part\nstatus: draft\nx-vivarium-order: 2\n---\n\nIris Calloway y Nora Vance miraron el faro apagado.\n",
    )?;
    work.write(
        ARC,
        "---\ntype: Object\ntitle: La campana\n---\n\n![La campana](media/campana.png)\n\n# Dónde suena\n\nSuena a las diez. En la [parte I](../../branches/ep3-harvest-festival/ch-05-iris/part-1.md) nadie se mueve. En la [parte II](../../branches/ep3-harvest-festival/ch-05-iris/part-2.md) la toca Iris. Nora no lo sabe.\n",
    )?;
    work.write(
        NOTES,
        "---\ntype: Notes\n---\n\n## Capítulo 5\n\nGuía del capítulo.\n\n## Capítulo 5 · Parte (I)\n\nInventado: el gasóleo.\n\n## Capítulo 5 · Parte (II)\n\nDecidido sin preguntar: que la toque ella.\n",
    )?;
    work.write("tone.md", "---\ntype: Tone\n---\n\nHumor seco.\n")?;
    work.write(
        PLAIN,
        &format!(
            "---\ntype: Note\ntitle: El faro\nx-vivarium-about: \"{EPISODE}\"\n---\n\n{}El final de la nota larga.\n",
            "La linterna no gira. ".repeat(60)
        ),
    )?;
    for (file, title, day, text) in [
        ("a", "Anclas", "2026-12-20", "Las anclas son dos."),
        ("b", "Boyas", "2026-12-21", "Las boyas son rojas."),
        ("z", "5 (II): la campana", "2026-12-01", "La toca Iris."),
    ] {
        work.write(
            &format!("notebook/decisions/{file}.md"),
            &format!(
                "---\ntype: Decision\ntitle: \"{title}\"\nx-vivarium-decided-on: {day}\nx-vivarium-retired-phrases:\n  - vieja {file}\n---\n\n{text}\n"
            ),
        )?;
    }
    Ok(work)
}

fn pack(work: &Tidewater, task: &str) -> Result<Value, Box<dyn std::error::Error>> {
    let chat = work.chat(PART_2)?;
    ask(
        &chat,
        "read_task_context",
        &json!({ "task": task, "branch": PART_2 }),
    )
}

fn names(list: &Value) -> Vec<&str> {
    list.as_array()
        .into_iter()
        .flatten()
        .filter_map(|item| item["name"].as_str())
        .collect()
}

#[test]
fn a_task_is_given_who_the_part_names_how_they_stand_and_what_the_roots_tell_of_it() -> Test {
    let work = told()?;
    let roots = &pack(&work, "write")?["roots"];
    assert!(ids(roots, "named").contains(&NORA), "{roots}");
    assert_eq!(ids(roots, "between"), [RELATION], "{roots}");
    let told = &roots["tellOfThisPart"][0];
    assert_eq!(told["root"], ARC, "{roots}");
    assert_eq!(
        told["text"],
        "En la parte II la toca Iris. Nora no lo sabe."
    );
    assert!(!roots.to_string().contains("diario"), "{roots}");
    Ok(())
}

#[test]
fn no_kind_of_root_takes_all_the_room_of_what_the_roots_tell() -> Test {
    let work = told()?;
    let tells = |kind: &str, title: &str| {
        format!(
            "---\ntype: {kind}\ntitle: {title}\n---\n\nEn la [parte II](../../branches/ep3-harvest-festival/ch-05-iris/part-2.md) la oye Nora.\n"
        )
    };
    for number in 10..50 {
        work.write(
            &format!("roots/characters/vecina-{number}.md"),
            &tells("Character", &format!("Vecina {number}")),
        )?;
    }
    let thread = "roots/threads/quien-la-toca.md";
    work.write(thread, &tells("Thread", "Quién la toca"))?;
    let roots = &pack(&work, "write")?["roots"];
    let told = ids_of(&roots["tellOfThisPart"]);
    assert_eq!(roots["tellOfThisPartTotal"], 42, "{roots}");
    assert!(told.contains(&ARC) && told.contains(&thread), "{told:?}");
    assert!(told.len() < 42, "{told:?}");
    assert!(told.is_sorted(), "in the order of the roots: {told:?}");
    Ok(())
}

fn ids_of(list: &Value) -> Vec<&str> {
    list.as_array()
        .into_iter()
        .flatten()
        .filter_map(|item| item["root"].as_str())
        .collect()
}

#[test]
fn a_root_is_told_by_its_text_and_not_by_its_picture_or_its_headings() -> Test {
    let work = told()?;
    let answer = ask(&work.chat(PART_2)?, "query_graph", &json!({ "root": ARC }))?;
    let bell = answer["roots"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|root| root["id"] == ARC)
        .ok_or("no bell")?;
    assert!(
        bell["summary"]
            .as_str()
            .is_some_and(|summary| summary.starts_with("Suena a las diez.")),
        "{bell}"
    );
    Ok(())
}

#[test]
fn a_root_with_a_picture_in_its_header_is_told_by_its_text() -> Test {
    let work = told()?;
    work.change(
        ARC,
        "title: La campana\n",
        "title: La campana\nx-vivarium-picture: \"campana.assets/campana.png\"\n",
    )?;
    let answer = ask(&work.chat(PART_2)?, "query_graph", &json!({ "root": ARC }))?;
    let summary = answer["roots"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|root| root["id"] == ARC)
        .and_then(|root| root["summary"].as_str())
        .ok_or("no bell")?;
    assert!(summary.starts_with("Suena a las diez."), "{summary}");
    Ok(())
}

#[test]
fn a_task_is_given_the_notes_on_its_part_and_the_tone() -> Test {
    let work = told()?;
    let write = pack(&work, "write")?;
    let notes = write["partNotes"]["text"].as_str().unwrap_or_default();
    assert!(notes.contains("que la toque ella"), "{notes}");
    assert!(!notes.contains("gasóleo"), "{notes}");
    let linked = &write["partNotes"]["inTheNotebook"];
    assert_eq!(linked[0]["id"], PLAIN, "{linked}");
    assert_eq!(write["tone"]["text"], "Humor seco.");
    Ok(())
}

#[test]
fn the_working_notes_on_a_part_come_with_the_sections_inside_them() -> Test {
    let work = told()?;
    work.write(
        NOTES,
        "## Capítulo 5 · Parte (I)\n\nInventado: el gasóleo.\n\n### Continuidad\n\nHuele a frío.\n\n## Capítulo 5 · Parte (II)\n\nQue la toque ella.\n\n### Continuidad\n\nLa cuerda está rota.\n\n#### La cuerda\n\nEs de cáñamo.\n\n## Otras\n\nNada de esto.\n",
    )?;
    let notes = &pack(&work, "write")?["partNotes"];
    let text = notes["text"].as_str().unwrap_or_default();
    for said in [
        "Que la toque ella.",
        "La cuerda está rota.",
        "Es de cáñamo.",
    ] {
        assert!(text.contains(said), "{said}: {notes}");
    }
    for other in ["gasóleo", "Huele a frío", "Nada de esto"] {
        assert!(!text.contains(other), "{other}: {notes}");
    }
    Ok(())
}

#[test]
fn a_part_with_a_number_and_a_title_is_still_named_by_its_number() -> Test {
    let work = told()?;
    work.change(
        PART_2,
        "status: draft",
        "status: draft\nx-vivarium-name: La cuerda",
    )?;
    let write = pack(&work, "write")?;
    let text = write["partNotes"]["text"].as_str().unwrap_or_default();
    assert!(text.contains("que la toque ella"), "{}", write["partNotes"]);
    assert!(!text.contains("gasóleo"), "{text}");
    let first = &write["decisions"]["inForce"][0]["name"];
    assert_eq!(first, "5 (II): la campana", "{}", write["decisions"]);
    Ok(())
}

#[test]
fn a_root_is_told_by_its_words_when_a_picture_goes_among_them() -> Test {
    let work = told()?;
    for (text, says) in [
        (
            "Suena a las diez. ![Dibujo](media/b.png)\n",
            "Suena a las diez. [imagen: Dibujo]",
        ),
        (
            "![Una](media/a.png) ![Otra](media/b.png)\n\nEs de bronce.\n",
            "Es de bronce.",
        ),
    ] {
        work.write(
            ARC,
            &format!("---\ntype: Object\ntitle: La campana\n---\n\n{text}"),
        )?;
        let chat = work.chat(PART_2)?;
        let found = ask(&chat, "query_graph", &json!({ "root": ARC }))?;
        assert_eq!(found["roots"][0]["summary"], says, "{found}");
    }
    Ok(())
}

#[test]
fn a_plan_comes_with_all_the_working_notes_kept_beside_it() -> Test {
    let work = told()?;
    let chat = work.chat(EPISODE)?;
    let asked = json!({ "task": "plan", "branch": EPISODE });
    let notes = ask(&chat, "read_task_context", &asked)?["partNotes"].clone();
    assert_eq!(notes["path"], NOTES, "{notes}");
    let text = notes["text"].as_str().unwrap_or_default();
    for said in ["Guía del capítulo.", "gasóleo", "que la toque ella"] {
        assert!(text.contains(said), "{said}: {notes}");
    }
    Ok(())
}

#[test]
fn a_root_tells_of_the_part_when_its_link_has_the_destination_elsewhere() -> Test {
    let work = told()?;
    work.write(
        ARC,
        "---\ntype: Object\ntitle: La campana\n---\n\nSuena a las diez. En [la parte II][p2] la toca Iris.\n\n[p2]: ../../branches/ep3-harvest-festival/ch-05-iris/part-2.md\n",
    )?;
    let told = pack(&work, "write")?["roots"]["tellOfThisPart"].clone();
    let lines = told.as_array().into_iter().flatten();
    let texts: Vec<_> = lines.filter_map(|line| line["text"].as_str()).collect();
    assert!(texts.contains(&"En la parte II la toca Iris."), "{told}");
    Ok(())
}

#[test]
fn a_note_on_the_part_goes_whole_and_before_the_rest_while_there_is_room() -> Test {
    let work = told()?;
    let entry = |kind: &str, title: &str, text: &str| {
        format!(
            "---\ntype: {kind}\ntitle: {title}\nx-vivarium-about: \"{PART_2}\"\n---\n\n{text}\n"
        )
    };
    let guide = format!("{}La campana suena tarde.", "Iris no contesta. ".repeat(40));
    let revision = "notebook/revisions/lectura.md";
    work.write(revision, &entry("Revision", "Lectura", &guide))?;
    work.write("notebook/notes/parte.md", &entry("Note", "Parte", &guide))?;
    let linked = &pack(&work, "write")?["partNotes"]["inTheNotebook"];
    assert_eq!(linked[0]["text"], guide.as_str(), "{linked}");
    assert_eq!(linked[0]["truncated"], false, "{linked}");
    assert_eq!(linked[1]["id"], revision, "{linked}");
    assert!(linked[1]["text"].is_null(), "{linked}");
    assert_eq!(linked[2]["id"], PLAIN, "{linked}");

    let long = format!(
        "{}La campana suena tarde.",
        "Iris no contesta. ".repeat(400)
    );
    work.write("notebook/notes/parte.md", &entry("Note", "Parte", &long))?;
    let linked = &pack(&work, "write")?["partNotes"]["inTheNotebook"];
    assert_eq!(linked[0]["truncated"], true, "{linked}");
    let far = linked[2]["begins"].as_str().unwrap_or_default();
    assert!(far.starts_with("La linterna no gira."), "{linked}");
    assert!(!far.contains("El final de la nota larga."), "{linked}");
    Ok(())
}

#[test]
fn the_decision_about_the_part_comes_first_and_then_the_newest() -> Test {
    let work = told()?;
    let decisions = &pack(&work, "write")?["decisions"];
    assert_eq!(
        names(&decisions["inForce"]),
        ["5 (II): la campana", "Boyas", "Anclas"]
    );
    assert_eq!(decisions["inForce"][0]["decision"], "La toca Iris.");
    assert_eq!(
        decisions["avoidPhrases"],
        json!(["vieja z", "vieja b", "vieja a"])
    );
    let all = ask(&work.chat(PART_2)?, "read_decisions", &json!({}))?;
    assert_eq!(
        names(&all["plotDecisions"]),
        ["5 (II): la campana", "Boyas", "Anclas"]
    );
    Ok(())
}

#[test]
fn an_entry_of_the_notebook_is_read_whole_by_its_id() -> Test {
    let work = told()?;
    let chat = work.chat(PART_2)?;
    let listed = ask(&chat, "read_notebook", &json!({ "kind": "note" }))?;
    let entry = &listed["kinds"][0]["entries"][0];
    assert_eq!(entry["id"], PLAIN);
    assert_eq!(entry["textCut"], true);
    let whole = ask(&chat, "read_notebook", &json!({ "id": PLAIN }))?;
    assert_eq!(whole["entry"]["textCut"], false);
    assert!(
        whole["entry"]["text"]
            .as_str()
            .is_some_and(|text| text.ends_with("El final de la nota larga.")),
        "{whole}"
    );
    for refused in [
        json!({ "id": "../../tone.md" }),
        json!({ "id": NORA }),
        json!({ "id": PLAIN, "kind": "note" }),
    ] {
        assert!(said(&chat, "read_notebook", &refused).0, "{refused}");
    }
    Ok(())
}

#[test]
fn the_working_notes_are_read_whole_by_who_may_read_the_plan() -> Test {
    let work = told()?;
    let chat = work.chat(PART_2)?;
    let asked = json!({ "document": "notes", "branch": PART_1 });
    let whole = ask(&chat, "read_work_document", &asked)?;
    assert_eq!(whole["notes"]["path"], NOTES);
    let text = whole["notes"]["text"].as_str().unwrap_or_default();
    assert!(text.contains("gasóleo") && text.contains("que la toque ella"));
    // A review reads no other draft, and the notes tell of all of them.
    let review = work.review(PART_1)?;
    let (_, answer) = said(
        &review,
        "read_work_document",
        &json!({ "document": "notes" }),
    );
    assert!(!answer.contains("que la toque ella"), "{answer}");
    let found = ask(&review, "search_work", &json!({ "words": "decidido" }))?;
    assert_eq!(found["total"], 0, "{found}");
    let (refused, _) = said(
        &chat,
        "read_work_document",
        &json!({ "document": "notes", "branch": "../otra/branch.md" }),
    );
    assert!(refused);
    Ok(())
}

#[test]
fn search_reaches_the_notebook_the_documents_and_the_working_notes() -> Test {
    let work = told()?;
    let chat = work.chat(PART_2)?;
    for (words, within, id) in [
        ("boyas rojas", "notebook", "notebook/decisions/b.md"),
        ("humor", "documents", "tone.md"),
        ("inventado", "text", NOTES),
    ] {
        for place in [within, "all"] {
            let found = ask(
                &chat,
                "search_work",
                &json!({ "words": words, "in": place }),
            )?;
            assert!(
                ids(&found, "hits").contains(&id),
                "{words} in {place}: {found}"
            );
        }
        let elsewhere = ask(
            &chat,
            "search_work",
            &json!({ "words": words, "in": "roots" }),
        )?;
        assert_eq!(elsewhere["total"], 0, "{elsewhere}");
    }
    // A decision that is still a root and never goes to the team is not found in the notebook either.
    work.write(
        "roots/decisions/ancla.md",
        "---\ntype: Decision\ntitle: El ancla\nx-vivarium-context: never\n---\n\nNadie sabe lo del cabrestante.\n",
    )?;
    let kept = ask(&chat, "search_work", &json!({ "words": "cabrestante" }))?;
    assert_eq!(kept["total"], 0, "{kept}");
    Ok(())
}

#[test]
fn a_decision_that_is_still_a_root_is_found_once() -> Test {
    let work = told()?;
    work.write(
        "roots/decisions/boza.md",
        "---\ntype: Decision\ntitle: La boza\n---\n\nLa boza es de esparto.\n",
    )?;
    let chat = work.chat(PART_2)?;
    for place in ["all", "roots", "notebook"] {
        let asked = json!({ "words": "esparto", "in": place });
        let found = ask(&chat, "search_work", &asked)?;
        assert_eq!(found["total"], 1, "{place}: {found}");
    }
    Ok(())
}
