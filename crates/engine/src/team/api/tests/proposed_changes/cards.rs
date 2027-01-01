//! What a card does whatever it changes: refused, out of date, rejected, taken back.

use std::thread;
use std::time::{Duration, Instant};

use super::*;

#[tokio::test]
async fn what_cannot_be_done_is_said_at_once_and_nothing_is_proposed() -> Test {
    let room = room().await?;
    let line = json!([{ "action": "line", "root": NORA, "line": "La que vigila." }]);
    refused(&room, "root", line.clone(), "read_root").await?;
    room.reads(&[NORA]).await?;
    let invented =
        json!([{ "action": "rename", "root": "roots/characters/nobody.md", "name": "X" }]);
    refused(&room, "root", invented, "there is no root").await?;
    let taken = json!([{ "action": "new", "template": "Character", "name": "iris calloway" }]);
    refused(&room, "root", taken, "already called").await?;
    let template = json!([{ "action": "new", "template": "Ghost", "name": "Lena" }]);
    refused(&room, "root", template, "no template").await?;
    let absent = json!([{ "root": NORA, "action": "put", "name": "Oficio", "words": ["farera"] }]);
    refused(&room, "property", absent, "add it first").await?;
    let nobody = json!([{ "root": NORA, "action": "connect", "with": "Nadie", "label": "x" }]);
    refused(&room, "property", nobody, "Nadie").await?;
    room.card("root", line.clone()).await?;
    refused(&room, "root", line, "already waits").await
}

#[tokio::test]
async fn a_change_that_follows_the_retiring_of_its_root_is_looked_at_over_a_retired_one() -> Test {
    let room = room().await?;
    room.reads(&[NORA]).await?;
    let asked = json!([
        { "action": "retire", "root": NORA },
        { "action": "line", "root": NORA, "line": "La que vigila." },
    ]);
    refused(&room, "root", asked, "that root is retired").await
}

/// A chapter beside the first with a part of its own: the chapter and the part.
fn second_chapter(room: &Room) -> Result<[String; 2], Box<dyn Error>> {
    let engine = &room.engine;
    let file = engine.add_branch(WORK, Some(EPISODE), Some("chapter"))?;
    let part = engine.add_branch(WORK, Some(&file.id), Some("part"))?.id;
    let (folder, _) = part.rsplit_once('/').ok_or("the chapter is a folder")?;
    Ok([format!("{folder}/branch.md"), part])
}

fn moved(part: &str, into: &str) -> Value {
    json!({ "kind": "part.move", "part": part, "how": "into", "target": into })
}

#[tokio::test]
async fn a_card_never_names_what_an_earlier_change_of_it_takes_elsewhere() -> Test {
    let room = room().await?;
    third(&room.engine)?;
    let [chapter, held] = second_chapter(&room)?;
    room.engine
        .create_root_group(WORK, "Character", "Familia")?;
    reads_first(&room).await?;
    room.reads(&[NORA]).await?;
    let grouped = json!({ "kind": "root.move", "root": NORA, "group": "roots/characters/familia" });
    let leaf = json!({ "kind": "part.new", "parent": PART_3, "type": "part" });
    let lined = json!({ "kind": "root.line", "root": NORA, "line": "La que vigila." });
    for changes in [
        [moved(PART_2, &chapter), named(PART_2)],
        [moved(PART_2, PART_3), named(PART_3)],
        [moved(&chapter, CHAPTER), named(&held)],
        [leaf, named(PART_3)],
        [grouped.clone(), lined.clone()],
    ] {
        refused(&room, "part", json!(changes), "another id").await?;
    }
    // The other way round, nothing has moved yet when it is named.
    named_before(
        &room,
        [[named(PART_2), moved(PART_2, &chapter)], [lined, grouped]],
    )
    .await
}

async fn named_before(room: &Room, cards: [[Value; 2]; 2]) -> Test {
    for changes in cards {
        let card = room.card("part", json!(changes)).await?;
        accepted(room, &card, "named before it moves")?;
    }
    Ok(())
}

#[tokio::test]
async fn a_card_with_a_change_that_no_longer_holds_writes_nothing_and_says_which() -> Test {
    let room = room().await?;
    directly(&room.engine, NORA, &add("Oficio", "text"))?;
    room.reads(&[NORA, IRIS]).await?;
    let card = room
        .card(
            "property",
            json!([
                { "root": IRIS, "action": "add", "name": "Voz", "holds": "text" },
                { "root": NORA, "action": "put", "name": "Oficio", "words": ["farera"] },
                { "root": IRIS, "action": "put", "name": "Voz", "words": ["ronca"] },
            ]),
        )
        .await?;
    // She says the value herself before she answers the card.
    directly(&room.engine, NORA, &put("Oficio", words(&["patrona"])))?;
    let hers = room.files()?;
    let conversation = room.accept(&card)?;
    assert_eq!(statuses(&conversation), [ChatDecision::Open; 3]);
    let kept = &conversation.turns[0].changes[0];
    let blocked: Vec<_> = kept.items.iter().map(|item| item.blocked).collect();
    assert_eq!(blocked, [None, Some(ChangeBlock::Changed), None]);
    assert_eq!(room.files()?, hers);
    Ok(())
}

#[tokio::test]
async fn a_target_that_went_writes_nothing() -> Test {
    let room = room().await?;
    room.reads(&[NORA]).await?;
    let card = room
        .card(
            "root",
            json!([{ "action": "line", "root": NORA, "line": "Otra." }]),
        )
        .await?;
    fs::remove_file(room.work.join(NORA))?;
    let first = room.files()?;
    let conversation = room.accept(&card)?;
    let item = &conversation.turns[0].changes[0].items[0];
    assert_eq!(item.blocked, Some(ChangeBlock::Gone));
    assert_eq!(room.files()?, first);
    Ok(())
}

#[tokio::test]
async fn rejecting_writes_nothing_outside_vivarium_and_both_answers_are_in_the_log() -> Test {
    let room = room().await?;
    room.reads(&[NORA]).await?;
    let card = room
        .card(
            "root",
            json!([{ "action": "line", "root": NORA, "line": "Otra." }]),
        )
        .await?;
    let first = room.files()?;
    let reason = Some("No es así".to_owned());
    let conversation =
        room.engine
            .decide_chat(WORK, CONVERSATION, &card.id, ChatAction::Reject { reason })?;
    assert_eq!(statuses(&conversation), [ChatDecision::Rejected]);
    assert_eq!(room.files()?, first);
    let log = room.read(".vivarium/decisions.jsonl")?;
    assert!(
        log.contains("No es así") && log.contains(&format!("{}~0", card.id)),
        "{log}"
    );
    Ok(())
}

#[tokio::test]
async fn her_words_are_what_is_written_and_a_card_that_changed_is_not_accepted() -> Test {
    let room = room().await?;
    room.reads(&[NORA]).await?;
    let card = room
        .card(
            "root",
            json!([{ "action": "line", "root": NORA, "line": "Otra." }]),
        )
        .await?;
    let mut shown = card.clone();
    shown.rationale = "otra cosa".to_owned();
    let stale = ChatAction::Apply {
        shown: Box::new(shown),
        words: vec![None],
    };
    let first = room.files()?;
    assert!(
        room.engine
            .decide_chat(WORK, CONVERSATION, &card.id, stale)
            .is_err()
    );
    assert_eq!(room.files()?, first);
    let edited = ChatAction::Apply {
        shown: Box::new(card.clone()),
        words: vec![Some("La que se queda.".to_owned())],
    };
    room.engine
        .decide_chat(WORK, CONVERSATION, &card.id, edited)?;
    assert!(room.read(NORA)?.contains("La que se queda."));
    Ok(())
}

#[tokio::test]
async fn an_undo_over_what_she_wrote_since_leaves_it_as_it_is() -> Test {
    let room = room().await?;
    room.reads(&[NORA]).await?;
    let card = room
        .card(
            "root",
            json!([{ "action": "line", "root": NORA, "line": "Otra." }]),
        )
        .await?;
    room.accept(&card)?;
    directly(&room.engine, NORA, &add("Oficio", "text"))?;
    let hers = room.read(NORA)?;
    assert!(room.undo(&card).is_err());
    assert_eq!(room.read(NORA)?, hers);
    Ok(())
}

/// Accepts a card with a change the app takes back by a token, and one to a root.
async fn dated_or_outlined(asked: Value) -> Result<(Room, ChangeCard), Box<dyn Error>> {
    let room = room().await?;
    with_outline(&room.engine)?;
    directly(&room.engine, NORA, &add("Oficio", "text"))?;
    reads_first(&room).await?;
    room.reads(&[NORA]).await?;
    let property =
        json!({ "kind": "property.put", "root": NORA, "name": "Oficio", "words": ["farera"] });
    let card = room.card("part", json!([asked, property])).await?;
    accepted(&room, &card, "a card with two ways back")?;
    let card = card_now(&room)?;
    Ok((room, card))
}

#[tokio::test]
async fn an_undo_that_cannot_take_all_of_a_card_back_takes_none_of_it() -> Test {
    whole_or_not_at_all(json!({ "kind": "part.date", "part": PART_2, "day": "2026-12-18" }))
        .await?;
    let summary =
        json!({ "kind": "outline.summary", "part": PART_2, "text": "Cuenta las llaves." });
    whole_or_not_at_all(summary).await
}

/// She edits the card's root before she asks for «Deshacer», and then puts it back.
async fn whole_or_not_at_all(asked: Value) -> Test {
    let (room, card) = dated_or_outlined(asked.clone()).await?;
    let accepted = room.read(NORA)?;
    directly(&room.engine, NORA, &add("Manías", "list"))?;
    let hers = room.files()?;
    assert!(room.undo(&card).is_err(), "{asked}");
    same(&room.files()?, &hers, &asked.to_string());
    assert_eq!(card_now(&room)?, card, "{asked}");
    // With the root as the card left it, the same card is taken back whole.
    fs::write(room.work.join(NORA), accepted)?;
    room.undo(&card)?;
    nothing_left_of_it(&room, &asked)
}

fn nothing_left_of_it(room: &Room, asked: &Value) -> Test {
    assert!(!room.read(NORA)?.contains("farera"), "{asked}");
    assert!(!room.read(PART_2)?.contains("2026-12-18"), "{asked}");
    let outline = room.read("outline.md")?;
    assert!(!outline.contains("Cuenta las llaves"), "{asked}");
    Ok(())
}

#[tokio::test]
async fn a_card_with_two_changes_to_one_file_is_taken_back_in_the_order_they_were_made() -> Test {
    let renamed = json!({ "kind": "part.rename", "part": PART_2, "name": "La marea" });
    let dated = json!({ "kind": "part.date", "part": PART_2, "day": "2026-12-18" });
    for changes in [[dated.clone(), renamed.clone()], [renamed, dated]] {
        let room = room().await?;
        let first = room.files()?;
        let card = room.card("part", json!(changes)).await?;
        accepted(&room, &card, "two changes to a part")?;
        room.undo(&card)
            .map_err(|error| format!("{changes:?}: {error}"))?;
        same(&room.written()?, &without_templates(first), "taken back");
    }
    Ok(())
}

/// A card of a newer version: a kind this one does not know, beside one it does.
#[tokio::test]
async fn a_change_of_a_newer_version_is_kept_as_written_and_not_applied() -> Test {
    let room = room().await?;
    let newer = json!({ "kind": "somethingNew", "of": PART_2 });
    let card: ChangeCard = serde_json::from_value(json!({
        "id": "33333333-3333-4444-5555-666666666666",
        "rationale": "x",
        "items": [{ "change": newer, "status": "open", "names": {}, "undoable": false }],
    }))?;
    keep(&room.work, &card)?;
    let first = room.files()?;
    let conversation = room.accept(&card)?;
    let item = &conversation.turns[0].changes[0].items[0];
    assert_eq!(item.blocked, Some(ChangeBlock::Refused));
    assert_eq!(serde_json::to_value(&item.change)?, newer);
    assert_eq!(room.files()?, first);
    Ok(())
}

#[tokio::test]
async fn what_a_change_touches_is_read_first() -> Test {
    let room = room().await?;
    noted(&room.engine)?;
    with_outline(&room.engine)?;
    let id = entry(&room.engine, NOTED)?.id;
    let note = json!([{ "action": "change", "note": id, "text": "Otra cosa." }]);
    refused(&room, "note", note, "read_notebook").await?;
    let scene = json!([{ "action": "join", "part": PART_2, "scene": 1 }]);
    refused(&room, "scene", scene, "read_branch").await?;
    let outline = json!([{ "action": "narrator", "part": PART_2, "name": "Theo" }]);
    refused(&room, "outline", outline, "read_work_document").await?;
    reads_knowledge(&room).await?;
    room.reads(&[NORA]).await?;
    let reached = json!([{
        "action": "reached", "root": NORA, "who": "reader", "know": "knows",
        "part": PART_2, "quote": "Me quedo.", "property": "Lo que pasa",
    }]);
    refused(&room, "find", reached, "read_branch").await
}

/// A card of three changes accepted with the second one blocked, and the block then lifted.
async fn blocked_then_freed(
    room: &Room,
) -> Result<(ChangeCard, BTreeMap<PathBuf, Vec<u8>>), Box<dyn Error>> {
    directly(&room.engine, NORA, &add("Oficio", "text"))?;
    room.reads(&[NORA, IRIS]).await?;
    let first = room.files()?;
    let changes = json!([
        { "root": IRIS, "action": "add", "name": "Voz", "holds": "text" },
        { "root": NORA, "action": "put", "name": "Oficio", "words": ["farera"] },
        { "root": IRIS, "action": "put", "name": "Voz", "words": ["ronca"] },
    ]);
    let card = room.card("property", changes).await?;
    directly(&room.engine, NORA, &put("Oficio", words(&["patrona"])))?;
    room.accept(&card)?;
    let remove = PropertyChange::RemoveValue {
        name: "Oficio".to_owned(),
        index: 0,
    };
    directly(&room.engine, NORA, &remove)?;
    Ok((card, first))
}

fn holds_once(room: &Room) -> Test {
    assert!(room.read(NORA)?.contains("farera"));
    let iris = room.read(IRIS)?;
    assert!(iris.contains("ronca"), "{iris}");
    assert_eq!(iris.matches("Voz").count(), 1, "{iris}");
    Ok(())
}

#[tokio::test]
async fn a_card_that_was_blocked_is_made_whole_once_what_blocked_it_is_gone() -> Test {
    let room = room().await?;
    let (card, first) = blocked_then_freed(&room).await?;
    let blocked = card_now(&room)?;
    let conversation = room.accept(&blocked)?;
    assert_eq!(statuses(&conversation), [ChatDecision::Accepted; 3]);
    assert!(
        card_now(&room)?
            .items
            .iter()
            .all(|item| item.blocked.is_none())
    );
    holds_once(&room)?;
    room.undo(&card)?;
    assert_eq!(
        room.read(IRIS)?,
        String::from_utf8(first[Path::new(IRIS)].clone())?
    );
    Ok(())
}

#[tokio::test]
async fn what_another_program_writes_right_after_a_card_is_not_undone_with_it() -> Test {
    let room = room().await?;
    room.reads(&[NORA]).await?;
    let line = "La que vigila el puerto.";
    let asked = json!([{ "action": "line", "root": NORA, "line": line }]);
    let card = room.card("root", asked).await?;
    // The change is written and then waits for the mentions to be read again: the other program writes in between.
    let held = lock(&room.engine.mention_work);
    let accepting = room.engine.clone();
    let shown = card.clone();
    let accepted = thread::spawn(move || {
        let action = ChatAction::Apply {
            words: vec![None; shown.items.len()],
            shown: Box::new(shown.clone()),
        };
        accepting
            .decide_chat(WORK, CONVERSATION, &shown.id, action)
            .map(drop)
    });
    let deadline = Instant::now() + Duration::from_secs(30);
    // A write moves the file aside for a moment: a read that finds nothing looks again.
    while !room.read(NORA).is_ok_and(|said| said.contains(line)) {
        assert!(Instant::now() < deadline, "the change was never written");
        thread::sleep(Duration::from_millis(5));
    }
    thread::sleep(Duration::from_millis(100));
    let theirs = room.read(NORA)? + "Lo escribió otro programa.\n";
    fs::write(room.work.join(NORA), &theirs)?;
    drop(held);
    accepted.join().map_err(|_| "the acceptance stopped")??;

    assert!(
        room.undo(&card).is_err(),
        "what it wrote is not there to take back"
    );
    assert_eq!(room.read(NORA)?, theirs);
    Ok(())
}
