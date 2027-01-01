//! Entries of the notebook and events of the story.

use super::*;

#[tokio::test]
async fn a_note_and_a_decision_are_written_as_the_notebook_writes_them() -> Test {
    planned(
        "note",
        nothing,
        json!({ "action": "new", "title": NOTED, "text": "Sube a las cinco." }),
        |engine| {
            let whole = BlockEdit::NewFixed {
                id: String::new(),
                text: "Sube a las cinco.".to_owned(),
            };
            engine.create_note(WORK, NOTED, vec![whole])?;
            Ok(())
        },
        false,
    )
    .await?;
    planned(
        "note",
        nothing,
        json!({ "action": "decide", "text": "La carta se queda sin abrir." }),
        decided,
        true,
    )
    .await
}

#[tokio::test]
async fn a_note_and_a_decision_are_changed_and_marked_as_their_pages_do() -> Test {
    for (setup, asked, direct) in notebook_changes() {
        changed_in_notebook(setup, asked, direct).await?;
    }
    Ok(())
}

fn notebook_changes() -> Vec<(Setup, Value, Setup)> {
    vec![
        (
            noted,
            json!({ "action": "change", "title": "La marea baja" }),
            |engine| edited(engine, NOTED, Some("La marea baja"), None),
        ),
        (
            decided,
            json!({ "action": "change", "text": "La carta se abre." }),
            |engine| edited(engine, "carta", None, Some("La carta se abre.")),
        ),
        (
            decided,
            json!({ "action": "mark", "mark": "retired" }),
            |engine| {
                let one = entry(engine, "carta")?;
                engine.mark_decision(WORK, &one.id, &one.revision, DecisionMark::Retired)?;
                Ok(())
            },
        ),
    ]
}

async fn changed_in_notebook(setup: Setup, mut asked: Value, direct: Setup) -> Test {
    let room = room().await?;
    setup(&room.engine)?;
    named_note(&room.engine, &mut asked)?;
    let (_other, engine, other) = tidewater()?;
    setup(&engine)?;
    reads_first(&room).await?;
    let (first, card) = proposed(&room, "note", &asked).await?;
    accepted(&room, &card, &asked.to_string())?;
    direct(&engine)?;
    as_left((&room, &card), &other, (&asked, first, true))
}

fn named_note(engine: &Engine, asked: &mut Value) -> Test {
    let title = if asked["title"].is_string() {
        NOTED
    } else {
        "carta"
    };
    asked["note"] = Value::String(entry(engine, title)?.id);
    Ok(())
}

#[tokio::test]
async fn a_notes_new_text_is_saved_as_its_page_saves_it_and_given_back() -> Test {
    let room = room().await?;
    let page = room.engine.create_note(WORK, NOTED, Vec::new())?;
    let id = page.entry.id;
    reads_first(&room).await?;
    let first = room.files()?;
    let asked = json!([{ "action": "change", "note": id, "text": "Baja a las once." }]);
    let card = room.card("note", asked).await?;
    accepted(&room, &card, "a note's text")?;
    assert!(room.read(&id)?.contains("Baja a las once."));
    taken_back(&room, &card, first, true)
}

#[tokio::test]
async fn an_entry_is_added_to_the_notebook_as_the_notebook_adds_it() -> Test {
    planned(
        "note",
        nothing,
        json!({ "action": "entry", "type": "revision", "title": "Revisar el muelle", "about": PART_2 }),
        |engine| {
            engine.create_notebook_entry(WORK, "revision", "Revisar el muelle", Some(PART_2))?;
            Ok(())
        },
        false,
    )
    .await
}

fn two_events(engine: &Engine) -> Test {
    for name in ["La feria", "La marea"] {
        engine.create_root(WORK, "Event", name, None)?;
    }
    Ok(())
}

#[tokio::test]
async fn an_event_is_put_in_the_storys_order_as_the_chronology_puts_it() -> Test {
    let room = room().await?;
    let (_other, engine, other) = tidewater()?;
    both_have_events(&room.engine, &engine)?;
    let [first_event, second] = ["roots/events/la-feria.md", "roots/events/la-marea.md"];
    room.reads(&[second]).await?;
    let asked = json!([{ "action": "order", "root": second, "before": first_event }]);
    let first = room.files()?;
    let card = room.card("root", asked.clone()).await?;
    accepted(&room, &card, "order")?;
    let base = engine.open_root(WORK, second)?.revision;
    engine.arrange_event(WORK, second, &base, Some(first_event))?;
    as_left((&room, &card), &other, (&asked, first, true))
}

fn both_have_events(one: &Engine, other: &Engine) -> Test {
    two_events(one)?;
    two_events(other)
}

/// The card of one change and the work before it, which proposing leaves as it was.
async fn proposed(
    room: &Room,
    area: &str,
    asked: &Value,
) -> Result<(BTreeMap<PathBuf, Vec<u8>>, ChangeCard), Box<dyn Error>> {
    let first = room.files()?;
    let card = room.card(area, json!([asked.clone()])).await?;
    assert_eq!(room.files()?, first, "{asked}: proposing writes nothing");
    Ok((first, card))
}
