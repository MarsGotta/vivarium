//! Changes inside the text of a part, and the part she has open.

use super::*;

/// The screen's action on the scenes of the second part.
fn scened(engine: &Engine, action: impl Fn(&Document) -> SceneAction) -> Test {
    let view = engine.open_branch(WORK, PART_2)?;
    let file = engine.work(WORK)?.join(PART_2);
    let document = Document::parse(fs::read_to_string(file)?);
    engine.scene_action(WORK, PART_2, &view.revision, action(&document))?;
    Ok(())
}

fn split_after_staying(document: &Document) -> SceneAction {
    let block = document
        .blocks()
        .iter()
        .find(|block| document.text_of(block).contains("Me quedo."));
    SceneAction::SplitAfter {
        block: block.map_or_else(String::new, |block| block.id.clone()),
    }
}

fn two_scenes(engine: &Engine) -> Test {
    scened(engine, split_after_staying)
}

#[tokio::test]
async fn the_scenes_of_a_part_are_cut_and_told_as_its_page_does_them() -> Test {
    planned(
        "scene",
        nothing,
        json!({ "action": "split", "part": PART_2, "after": "Me quedo." }),
        two_scenes,
        true,
    )
    .await?;
    planned(
        "scene",
        two_scenes,
        json!({ "action": "join", "part": PART_2, "scene": 1 }),
        |engine| scened(engine, |_| SceneAction::Join { scene: 1 }),
        true,
    )
    .await?;
    planned(
        "scene",
        nothing,
        json!({ "action": "set", "part": PART_2, "scene": 0, "when": "Al amanecer" }),
        |engine| {
            scened(engine, |_| SceneAction::Set {
                scene: 0,
                data: SceneData {
                    when: Some("Al amanecer".to_owned()),
                    place: None,
                    present: Vec::new(),
                    kind: None,
                },
            })
        },
        true,
    )
    .await?;
    planned(
        "scene",
        nothing,
        json!({ "action": "who", "part": PART_2, "scene": 0, "root": "Iris Calloway", "there": false }),
        |engine| Ok(engine.set_scene_presence(WORK, PART_2, 0, IRIS, Some(false))?),
        true,
    )
    .await
}

fn cut() -> Value {
    json!([{ "action": "split", "part": PART_2, "after": "Me quedo." }])
}

#[tokio::test]
async fn the_part_on_the_screen_stays_open_after_a_card_on_it_and_its_undo() -> Test {
    let room = room().await?;
    reads_first(&room).await?;
    room.engine.open_branch(WORK, PART_2)?;
    let card = room.card("scene", cut()).await?;
    accepted(&room, &card, "split")?;
    held_at(&room.engine, PART_2);
    room.undo(&card)?;
    held_at(&room.engine, PART_2);
    Ok(())
}

/// She unlocked it to write in it: a card changes it as its page would.
#[tokio::test]
async fn a_card_changes_the_approved_part_she_has_unlocked() -> Test {
    let room = room().await?;
    let shown = room.engine.open_branch(WORK, PART_2)?;
    room.engine
        .set_branch_state(WORK, PART_2, &PublicationChange::Approved, &shown.revision)?;
    room.engine.unlock_branch(WORK, PART_2)?;
    reads_first(&room).await?;
    let card = room.card("scene", cut()).await?;
    accepted(&room, &card, "split")
}

#[tokio::test]
async fn a_scene_card_over_a_part_she_cut_meanwhile_writes_nothing() -> Test {
    let room = room().await?;
    reads_first(&room).await?;
    let asked = json!([{ "action": "set", "part": PART_2, "scene": 0, "when": "Al amanecer" }]);
    let card = room.card("scene", asked).await?;
    two_scenes(&room.engine)?;
    reads_first(&room).await?;
    let first = room.files()?;
    let conversation = room.accept(&card)?;
    let item = &conversation.turns[0].changes[0].items[0];
    assert_eq!(item.blocked, Some(ChangeBlock::Changed));
    assert_eq!(room.files()?, first);
    let absent = json!([{ "action": "split", "part": PART_2, "after": "Nada de esto." }]);
    refused(&room, "scene", absent, "one paragraph").await
}

/// One card that renames the second part and writes, on Nora, a value that holds since it.
async fn renamed_and_since(room: &Room) -> Result<ChangeCard, Box<dyn Error>> {
    room.reads(&[NORA]).await?;
    let rename = json!([{ "action": "rename", "part": PART_2, "name": "La marea" }]);
    let renamed = room.card("part", rename).await?;
    let property = json!([
        { "root": NORA, "action": "add", "name": "Oficio", "holds": "text" },
        { "root": NORA, "action": "put", "name": "Oficio", "words": ["farera"], "since": PART_2 },
    ]);
    let mut card = room.card("property", property).await?;
    card.items.splice(0..0, renamed.items);
    Ok(card)
}

fn moved_to_a_new_chapter(room: &Room, id: &str) -> Result<String, Box<dyn Error>> {
    let episode = "branches/ep3-harvest-festival/branch.md";
    let chapter = room
        .engine
        .add_branch(WORK, Some(episode), Some("chapter"))?;
    let into = BranchMove::Into { target: chapter.id };
    Ok(room.engine.move_branch(WORK, id, &into)?.id)
}

/// A card waits while she reorders the tree: what it says of a part is made where that part is now.
#[tokio::test]
async fn a_card_about_a_part_that_moved_is_made_where_the_part_is_now() -> Test {
    let room = room().await?;
    let card = renamed_and_since(&room).await?;
    keep(&room.work, &card)?;
    let now = moved_to_a_new_chapter(&room, PART_2)?;
    let conversation = room.accept(&card)?;
    assert_eq!(statuses(&conversation), [ChatDecision::Accepted; 3]);
    assert!(room.read(&now)?.contains("La marea"));
    assert!(room.read(NORA)?.contains(&now));
    assert_eq!(conversation.turns[0].part(), Some(now.as_str()));
    let kept = room.read(&format!(".vivarium/conversations/{CONVERSATION}.json"))?;
    assert!(kept.contains(PART_2), "the card is kept as it was proposed");
    Ok(())
}
