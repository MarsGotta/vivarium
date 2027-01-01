//! What she keeps from the team is neither told nor written over.

use super::*;

#[tokio::test]
async fn nothing_of_a_root_kept_from_the_team_is_confirmed_to_the_model() -> Test {
    let room = room().await?;
    directly(&room.engine, IRIS, &add("Oficio", "text"))?;
    kept_from_team(&room, IRIS)?;
    let absent = "there is no root";
    for (tool, change) in [
        (
            "property",
            json!({ "root": IRIS, "action": "put", "name": "Oficio", "words": ["x"] }),
        ),
        (
            "property",
            json!({ "root": IRIS, "action": "put", "name": "Nada", "words": ["x"] }),
        ),
        (
            "property",
            json!({ "root": IRIS, "action": "add", "name": "Oficio", "holds": "text" }),
        ),
        (
            "root",
            json!({ "action": "line", "root": IRIS, "line": "x" }),
        ),
    ] {
        refused(&room, tool, json!([change]), absent).await?;
    }
    // Its name is free for the model; the author is told of the clash when she accepts.
    let card = room
        .card(
            "root",
            json!([{ "action": "new", "template": "Character", "name": "Iris Calloway" }]),
        )
        .await?;
    let first = room.files()?;
    let conversation = room.accept(&card)?;
    let item = &conversation.turns[0].changes[0].items[0];
    assert_eq!(item.blocked, Some(ChangeBlock::Taken));
    assert_eq!(room.files()?, first);
    Ok(())
}

/// Marks the file `id` as one that never goes to the team.
fn never_goes(room: &Room, id: &str) -> Test {
    let source = room.read(id)?;
    let marked = match source.strip_prefix("---\n") {
        Some(rest) => format!("---\nx-vivarium-context: never\n{rest}"),
        None => format!("---\nx-vivarium-context: never\n---\n{source}"),
    };
    fs::write(room.work.join(id), marked)?;
    Ok(())
}

/// What is answered about `asked` with `id` in it, and about the same with an id nobody has.
async fn answered_as_absent(
    room: &Room,
    tool: &str,
    asked: &Value,
    (id, absent): (&str, &str),
) -> Test {
    let first = room.files()?;
    let held = room.asks(tool, json!([asked])).await?;
    let other = asked.to_string().replace(id, absent);
    let nobody = room.asks(tool, json!([serde_json::from_str::<Value>(&other)?]));
    let nobody = nobody.await?;
    assert!(held.0, "{asked}: {}", held.1);
    assert_eq!(held.1.replace(id, absent), nobody.1, "{asked}");
    assert_eq!(room.files()?, first);
    Ok(())
}

#[tokio::test]
async fn a_note_kept_from_the_team_is_answered_as_one_that_is_not_there() -> Test {
    let room = room().await?;
    decided(&room.engine)?;
    let id = entry(&room.engine, "carta")?.id;
    let absent = "notebook/decisions/nadie.md";
    never_goes(&room, &id)?;
    reads_notebook(&room).await?;
    for asked in [
        json!({ "action": "mark", "note": id, "mark": "retired" }),
        json!({ "action": "change", "note": id, "text": "Otra cosa." }),
        json!({ "action": "change", "note": id, "title": "Otra" }),
    ] {
        answered_as_absent(&room, "note", &asked, (&id, absent)).await?;
    }
    Ok(())
}

/// A note whose header says `key` of Iris, who is kept from the team.
async fn not_there_when_it_says_iris(key: &str) -> Test {
    let room = room().await?;
    noted(&room.engine)?;
    let id = entry(&room.engine, NOTED)?.id;
    let source = room.read(&id)?;
    let line = format!("---\n{key}: Iris Calloway\n");
    fs::write(room.work.join(&id), source.replacen("---\n", &line, 1))?;
    kept_from_team(&room, IRIS)?;
    reads_notebook(&room).await?;
    let asked = json!({ "action": "change", "note": id, "text": "Otra cosa." });
    answered_as_absent(&room, "note", &asked, (&id, "notebook/notes/nadie.md")).await
}

#[tokio::test]
async fn a_note_about_someone_kept_from_the_team_is_not_there_either() -> Test {
    not_there_when_it_says_iris("x-vivarium-who").await
}

#[tokio::test]
async fn a_note_she_decided_or_that_holds_until_her_is_not_there_either() -> Test {
    not_there_when_it_says_iris("x-vivarium-decided-by").await
}

#[tokio::test]
async fn a_card_for_a_note_she_then_keeps_writes_nothing() -> Test {
    let room = room().await?;
    decided(&room.engine)?;
    let id = entry(&room.engine, "carta")?.id;
    reads_notebook(&room).await?;
    let asked = json!([{ "action": "mark", "note": id, "mark": "retired" }]);
    let card = room.card("note", asked).await?;
    never_goes(&room, &id)?;
    let first = room.files()?;
    let conversation = room.accept(&card)?;
    let item = &conversation.turns[0].changes[0].items[0];
    assert_eq!(item.blocked, Some(ChangeBlock::Gone));
    assert_eq!(room.files()?, first);
    Ok(())
}

#[tokio::test]
async fn a_connection_to_someone_kept_from_the_team_is_answered_as_no_connection() -> Test {
    let room = room().await?;
    room.reads(&[NORA]).await?;
    let connect = json!([{ "root": NORA, "action": "connect", "with": IRIS, "label": "hermana" }]);
    let card = room.card("property", connect).await?;
    room.accept(&card)?;
    kept_from_team(&room, IRIS)?;
    room.reads(&[NORA]).await?;
    let asked = json!({ "root": NORA, "action": "disconnect", "with": IRIS });
    let absent = "roots/characters/nobody.md";
    answered_as_absent(&room, "property", &asked, (IRIS, absent)).await
}

/// Proposes and accepts `first`, keeps Iris from the team, and asks `then` over what names her.
async fn never_shown(tool: &str, roots: &[&str], first: Value, then: Value) -> Test {
    let room = room().await?;
    reads_all(&room, roots).await?;
    let card = room.card(tool, first).await?;
    accepted(&room, &card, tool)?;
    kept_from_team(&room, IRIS)?;
    reads_all(&room, roots).await?;
    let before = room.files()?;
    let (refused, said) = room.asks(tool, then.clone()).await?;
    assert!(refused, "{then}: {said}");
    assert!(!said.to_lowercase().contains("iris"), "{then}: {said}");
    assert_eq!(room.files()?, before);
    Ok(())
}

#[tokio::test]
async fn what_a_card_would_replace_never_names_someone_kept_from_the_team() -> Test {
    let who = json!([
        { "root": NORA, "action": "add", "name": "Cuida de", "holds": "root" },
        { "root": NORA, "action": "put", "name": "Cuida de", "words": [IRIS] },
    ]);
    let gone = json!([{ "root": NORA, "action": "remove", "name": "Cuida de" }]);
    never_shown("property", &[NORA], who, gone).await?;
    never_shown(
        "scene",
        &[],
        json!([{ "action": "set", "part": PART_2, "scene": 0, "place": "Iris Calloway" }]),
        json!([{ "action": "set", "part": PART_2, "scene": 0, "place": "El faro" }]),
    )
    .await?;
    never_shown(
        "outline",
        &[],
        json!([{ "action": "narrator", "part": PART_2, "name": "Iris Calloway" }]),
        json!([{ "action": "narrator", "part": PART_2, "name": "Theo" }]),
    )
    .await?;
    never_shown(
        "part",
        &[],
        json!([{ "action": "point_of_view", "part": PART_2, "root": IRIS }]),
        json!([{ "action": "point_of_view", "part": PART_2, "root": NORA }]),
    )
    .await
}

/// An entry of each kind with the phrase «marea», one of them a decision that retires a phrase.
fn entries_to_keep(room: &Room) -> Result<[String; 2], Box<dyn Error>> {
    let engine = &room.engine;
    let note = engine.create_notebook_entry(WORK, "note", "La marea del faro", Some(PART_2))?;
    engine.write_down_decision(WORK, "La marea no vuelve.")?;
    let made = entry(engine, "no vuelve")?;
    let edit = NotebookEdit {
        phrases: Some(vec!["la marea volvía".to_owned()]),
        ..NotebookEdit::default()
    };
    engine.edit_notebook_entry(WORK, &made.id, &made.revision, &edit)?;
    Ok([note.id, made.id])
}

/// Every way an assistant reads the notebook, as one text.
async fn all_read(room: &Room, ids: &[String]) -> Result<String, Box<dyn Error>> {
    let mut asked = vec![
        ("read_notebook", json!({})),
        ("read_decisions", json!({})),
        ("read_task_context", json!({})),
        ("search_work", json!({ "query": "marea" })),
    ];
    asked.extend(ids.iter().map(|id| ("read_notebook", json!({ "id": id }))));
    let mut read = String::new();
    for (tool, arguments) in asked {
        read.push_str(&text(&call(&room.client, tool, arguments).await?));
    }
    Ok(read)
}

/// Reads before and after `keep`: what was told of the two entries is told no longer, and each of
/// them asked by its id is answered as one that is not there.
async fn no_reader_tells(keep: fn(&Room, &str) -> Test) -> Test {
    let room = room().await?;
    let ids = entries_to_keep(&room)?;
    let before = all_read(&room, &ids).await?;
    for said in ["La marea del faro", "La marea no vuelve", "la marea volvía"] {
        assert!(before.contains(said), "{said}: {before}");
    }
    for id in &ids {
        keep(&room, id)?;
    }
    let after = all_read(&room, &[]).await?;
    holds_none(&after);
    for id in &ids {
        answered_as_no_entry(&room, id).await?;
    }
    told_nowhere(&room, &ids[1])
}

fn holds_none(read: &str) {
    for said in ["La marea del faro", "La marea no vuelve", "la marea volvía"] {
        assert!(!read.contains(said), "{said}: {read}");
    }
}

async fn answered_as_no_entry(room: &Room, id: &str) -> Test {
    let kept = call(&room.client, "read_notebook", json!({ "id": id })).await?;
    let nobody = json!({ "id": "notebook/notes/nadie.md" });
    let nobody = call(&room.client, "read_notebook", nobody).await?;
    assert_eq!(kept.is_error, nobody.is_error);
    assert_eq!(
        text(&kept).replace(id, "notebook/notes/nadie.md"),
        text(&nobody)
    );
    Ok(())
}

/// What a propagation of the kept decision would be asked about.
fn told_nowhere(room: &Room, decision: &str) -> Test {
    let work = room.engine.work(WORK)?;
    let config = room.engine.notebook_config(&work)?;
    let kit = room.engine.work_kit(&work);
    let directory = Directory::open(&work)?;
    let report = crate::team::api::propagation::told(&directory, &kit, &config, decision);
    assert!(report.is_none_or(|report| report.places.is_empty()));
    Ok(())
}

#[tokio::test]
async fn no_reader_tells_an_entry_marked_by_hand_to_stay() -> Test {
    no_reader_tells(never_goes).await
}

fn about_iris(room: &Room, id: &str) -> Test {
    let source = room.read(id)?;
    let about = source.replacen("---\n", "---\nx-vivarium-who: Iris Calloway\n", 1);
    fs::write(room.work.join(id), about)?;
    if room.read(IRIS)?.contains("x-vivarium-context: never") {
        return Ok(());
    }
    kept_from_team(room, IRIS)
}

#[tokio::test]
async fn no_reader_tells_an_entry_about_someone_she_keeps() -> Test {
    no_reader_tells(about_iris).await
}

#[tokio::test]
async fn an_entry_with_a_mark_in_doubt_is_kept_and_one_without_it_is_not() -> Test {
    let room = room().await?;
    noted(&room.engine)?;
    let id = entry(&room.engine, NOTED)?.id;
    let source = room.read(&id)?;
    let body = source.strip_prefix("---\n").ok_or("no header")?;
    for (mark, kept) in [
        ("x-vivarium-context: \"never\"", true),
        ("x-vivarium-context: never # mía", true),
        ("x-vivarium-context: no", true),
        ("x-vivarium-context: [never]", true),
        ("x-vivarium-context: never\nroto: [", true),
        ("x-vivarium-context: always", false),
        ("x-vivarium-context: detected", false),
        ("# x-vivarium-context: never", false),
    ] {
        fs::write(room.work.join(&id), format!("---\n{mark}\n{body}"))?;
        reads_notebook(&room).await?;
        let asked = json!([{ "action": "change", "note": id, "text": "Otra cosa." }]);
        let (refused, said) = room.asks("note", asked).await?;
        assert_eq!(
            said.contains("there is no note"),
            kept,
            "{mark}: {refused} {said}"
        );
        room.server.held_changes();
    }
    Ok(())
}

/// A who-knows of the letters with a value about Iris, and a text per root of Nora's about her too.
fn secrets_about_iris(engine: &Engine) -> Test {
    directly(engine, LETTERS, &add("Quién", "who-knows"))?;
    let knows = PropertyValueView {
        who: Some("../characters/iris-calloway.md".to_owned()),
        ..words(&["knows"])
    };
    directly(engine, LETTERS, &put("Quién", knows))?;
    directly(engine, NORA, &add("Lo que piensa", "text-per-root"))?;
    let thought = PropertyValueView {
        of: Some("./iris-calloway.md".to_owned()),
        ..words(&["La echa de menos."])
    };
    directly(engine, NORA, &put("Lo que piensa", thought))
}

#[tokio::test]
async fn a_value_that_names_her_in_any_field_is_neither_shown_nor_written_over() -> Test {
    let room = room().await?;
    secrets_about_iris(&room.engine)?;
    kept_from_team(&room, IRIS)?;
    reads_knowledge(&room).await?;
    room.reads(&[NORA, LETTERS]).await?;
    let first = room.files()?;
    for (tool, asked) in [
        (
            "property",
            json!({ "root": LETTERS, "action": "replace", "name": "Quién", "words": ["suspects"], "who": "reader" }),
        ),
        (
            "property",
            json!({ "root": LETTERS, "action": "remove_value", "name": "Quién" }),
        ),
        (
            "property",
            json!({ "root": LETTERS, "action": "remove", "name": "Quién" }),
        ),
        (
            "property",
            json!({ "root": NORA, "action": "replace", "name": "Lo que piensa", "words": ["x"] }),
        ),
        (
            "property",
            json!({ "root": NORA, "action": "remove_value", "name": "Lo que piensa" }),
        ),
        (
            "property",
            json!({ "root": NORA, "action": "remove", "name": "Lo que piensa" }),
        ),
        (
            "find",
            json!({ "action": "remove", "root": LETTERS, "who": IRIS }),
        ),
        (
            "find",
            json!({ "action": "believes", "root": LETTERS, "who": IRIS, "words": "x" }),
        ),
    ] {
        let (refused, said) = room.asks(tool, json!([asked.clone()])).await?;
        assert!(refused, "{asked}: {said}");
        let told = said.to_lowercase().replace(IRIS, "");
        assert!(!told.contains("iris"), "{asked}: {said}");
    }
    assert_eq!(room.files()?, first);
    Ok(())
}

#[tokio::test]
async fn what_someone_believes_about_her_is_not_written_over() -> Test {
    let room = room().await?;
    directly(&room.engine, LETTERS, &add("Quién", "who-knows"))?;
    let knows = PropertyValueView {
        who: Some("../characters/nora-vance.md".to_owned()),
        believes: Some("Iris Calloway".to_owned()),
        ..words(&["suspects"])
    };
    directly(&room.engine, LETTERS, &put("Quién", knows))?;
    kept_from_team(&room, IRIS)?;
    reads_knowledge(&room).await?;
    room.reads(&[LETTERS]).await?;
    let asked = json!({ "action": "believes", "root": LETTERS, "who": NORA, "words": "x" });
    refused(&room, "find", json!([asked]), "herself").await
}

#[tokio::test]
async fn a_decision_that_tells_of_her_in_any_key_of_its_header_is_not_there() -> Test {
    for key in [
        "x-vivarium-decision",
        "x-vivarium-replaces",
        "una-clave-de-otra-herramienta",
    ] {
        not_there_when_it_says_iris(key).await?;
    }
    Ok(())
}

/// An old note says until when it holds in its text, not in its header.
#[tokio::test]
async fn a_note_that_holds_until_her_in_its_text_is_not_there_either() -> Test {
    let room = room().await?;
    noted(&room.engine)?;
    let id = entry(&room.engine, NOTED)?.id;
    let source = room.read(&id)?;
    fs::write(
        room.work.join(&id),
        format!("{source}\n**Hasta.** Iris Calloway\n"),
    )?;
    kept_from_team(&room, IRIS)?;
    reads_notebook(&room).await?;
    let asked = json!({ "action": "change", "note": id, "text": "Otra cosa." });
    answered_as_absent(&room, "note", &asked, (&id, "notebook/notes/nadie.md")).await
}
