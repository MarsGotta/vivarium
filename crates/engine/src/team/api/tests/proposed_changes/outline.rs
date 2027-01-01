//! Changes to the parts and to the outline.

use super::*;

#[tokio::test]
async fn a_name_too_long_for_a_part_is_said_when_it_is_proposed() -> Test {
    let room = room().await?;
    reads_first(&room).await?;
    let name = "La marea ".repeat(10);
    for (area, change) in [
        (
            "part",
            json!({ "action": "new", "parent": CHAPTER, "type": "part", "name": name }),
        ),
        (
            "part",
            json!({ "action": "rename", "part": PART_2, "name": name }),
        ),
        (
            "outline",
            json!({ "action": "group", "part": EPISODE, "name": name }),
        ),
        (
            "outline",
            json!({ "action": "scheme", "stations": [{ "name": name, "units": [] }] }),
        ),
    ] {
        refused(&room, area, json!([change]), "80 letters").await?;
    }
    Ok(())
}

#[tokio::test]
async fn a_new_part_and_its_place_are_made_as_the_navigator_makes_them() -> Test {
    planned(
        "part",
        nothing,
        json!({ "action": "new", "parent": CHAPTER, "type": "part", "name": "La marea" }),
        |engine| {
            let added = engine.add_branch(WORK, Some(CHAPTER), Some("part"))?;
            engine.rename_branch(WORK, &added.id, Some("La marea"))?;
            Ok(())
        },
        false,
    )
    .await?;
    planned(
        "part",
        third,
        json!({ "action": "move", "part": PART_3, "how": "up" }),
        |engine| {
            engine.move_branch(WORK, PART_3, &BranchMove::Up)?;
            Ok(())
        },
        false,
    )
    .await
}

#[tokio::test]
async fn a_parts_name_date_and_point_of_view_are_written_and_taken_back() -> Test {
    planned(
        "part",
        nothing,
        json!({ "action": "rename", "part": PART_2, "name": "La marea" }),
        |engine| {
            engine.rename_branch(WORK, PART_2, Some("La marea"))?;
            Ok(())
        },
        true,
    )
    .await?;
    planned(
        "part",
        nothing,
        json!({ "action": "date", "part": PART_2, "day": "2026-12-18" }),
        dated,
        true,
    )
    .await?;
    planned(
        "part",
        nothing,
        json!({ "action": "point_of_view", "part": PART_2, "root": "Iris Calloway" }),
        |engine| {
            let view = engine.open_branch(WORK, PART_2)?;
            engine.set_branch_point_of_view(WORK, PART_2, Some(IRIS), &view.revision)?;
            Ok(())
        },
        true,
    )
    .await
}

fn outlined(change: Value) -> impl Fn(&Engine) -> Test {
    move |engine| {
        let change = serde_json::from_value(change.clone())?;
        engine.outline_change(WORK, &change)?;
        Ok(())
    }
}

#[tokio::test]
async fn the_outlines_changes_are_proposed_as_its_views_make_them() -> Test {
    let episode = "branches/ep3-harvest-festival/branch.md";
    planned(
        "outline",
        with_outline,
        json!({ "action": "summary", "part": PART_2, "text": "Nora cuenta las llaves." }),
        outlined(json!({ "kind": "summary", "branch": PART_2, "text": "Nora cuenta las llaves." })),
        true,
    )
    .await?;
    planned(
        "outline",
        with_outline,
        json!({ "action": "narrator", "part": PART_2, "name": "Iris" }),
        outlined(json!({ "kind": "narrator", "branch": PART_2, "name": "Iris" })),
        true,
    )
    .await?;
    planned(
        "outline",
        nothing,
        json!({ "action": "group", "part": episode, "name": "La cosecha" }),
        outlined(json!({ "kind": "station", "station": episode, "name": "La cosecha" })),
        false,
    )
    .await?;
    planned(
        "outline",
        nothing,
        json!({ "action": "add_group" }),
        outlined(json!({ "kind": "addStation" })),
        false,
    )
    .await
}

#[tokio::test]
async fn a_summary_taken_from_a_card_keeps_its_italics_and_is_given_back_byte_for_byte() -> Test {
    let room = room().await?;
    let hers = "---\ntype: Outline\n---\n\n## Episodio 3\n\nLlega la *feria* al puerto.\n";
    fs::write(room.work.join("outline.md"), hers)?;
    reads_first(&room).await?;
    let asked =
        json!({ "action": "group", "part": EPISODE, "text": "Llega tarde la feria al puerto." });
    let card = room.card("outline", json!([asked])).await?;
    accepted(&room, &card, "a summary")?;
    let taken = hers.replace("Llega la", "Llega tarde la");
    assert_eq!(room.read("outline.md")?, taken);
    room.undo(&card)?;
    assert_eq!(room.read("outline.md")?, hers);
    Ok(())
}

#[tokio::test]
async fn a_card_taken_after_the_tree_changed_writes_nothing_over_it() -> Test {
    let room = room().await?;
    let card = room
        .card(
            "part",
            json!([{ "action": "rename", "part": PART_2, "name": "La marea" }]),
        )
        .await?;
    room.engine.rename_branch(WORK, PART_2, Some("El muelle"))?;
    let first = room.files()?;
    let conversation = room.accept(&card)?;
    let item = &conversation.turns[0].changes[0].items[0];
    assert_eq!(item.blocked, Some(ChangeBlock::Changed));
    assert_eq!(room.files()?, first);
    let absent = json!([{ "action": "rename", "part": "branches/nada.md", "name": "X" }]);
    refused(&room, "part", absent, "there is no branch").await?;
    let unknown = json!([{ "action": "explode", "part": PART_2 }]);
    refused(&room, "part", unknown, "unknown variant").await
}

/// The card is proposed, she changes what it would replace, and accepting it leaves hers.
async fn overtaken(setup: Value, asked: Value, replaced: &str, hers: Value) -> Test {
    let room = room().await?;
    by_hand(&room.engine, &setup)?;
    reads_first(&room).await?;
    let card = room.card("outline", json!([asked.clone()])).await?;
    assert_eq!(
        card.items[0].before.as_deref(),
        Some(replaced),
        "{asked}: the card shows what she loses"
    );
    by_hand(&room.engine, &hers)?;
    let first = room.files()?;
    let conversation = room.accept(&card)?;
    let item = &conversation.turns[0].changes[0].items[0];
    assert_eq!(item.blocked, Some(ChangeBlock::Changed), "{asked}");
    assert_eq!(room.files()?, first, "{asked}: hers stays");
    Ok(())
}

/// Her own change from the screen: one of the outline's, or the new name of a branch.
fn by_hand(engine: &Engine, change: &Value) -> Test {
    if let Some(name) = change["rename"].as_str() {
        let branch = change["branch"].as_str().ok_or("no branch")?;
        engine.rename_branch(WORK, branch, Some(name))?;
        return Ok(());
    }
    engine.outline_change(WORK, &serde_json::from_value(change.clone())?)?;
    Ok(())
}

#[tokio::test]
async fn an_outline_card_never_writes_over_what_she_changed_meanwhile() -> Test {
    let said =
        |kind: &str, key: &str, value: &str| json!({ "kind": kind, "branch": PART_2, key: value });
    overtaken(
        said("day", "day", "2026-09-01"),
        json!({ "action": "story_day", "part": PART_2, "day": "2026-09-04" }),
        "2026-09-01",
        said("day", "day", "2026-09-10"),
    )
    .await?;
    overtaken(
        said("summary", "text", "Las llaves."),
        json!({ "action": "summary", "part": PART_2, "text": "Nora cuenta las llaves." }),
        "Las llaves.",
        said("summary", "text", "Iris esconde las llaves."),
    )
    .await?;
    overtaken(
        said("narrator", "name", "Iris"),
        json!({ "action": "narrator", "part": PART_2, "name": "Nora" }),
        "Iris",
        said("narrator", "name", "Theo"),
    )
    .await?;
    overtaken(
        json!({ "branch": EPISODE, "rename": "La feria" }),
        json!({ "action": "group", "part": EPISODE, "name": "La cosecha" }),
        "La feria",
        json!({ "branch": EPISODE, "rename": "La marea" }),
    )
    .await?;
    let station =
        |summary: &str| json!({ "kind": "station", "station": EPISODE, "summary": summary });
    overtaken(
        station("Llega la feria."),
        json!({ "action": "group", "part": EPISODE, "text": "Se cierra el puerto." }),
        "Llega la feria.",
        station("No llega nadie."),
    )
    .await
}

#[tokio::test]
async fn an_outline_that_cannot_be_read_is_not_taken_for_an_empty_one() -> Test {
    let room = room().await?;
    let outline = room.work.join("outline.md");
    if outline.exists() {
        fs::remove_file(&outline)?;
    }
    fs::create_dir(&outline)?;
    let asked = json!([{ "action": "add_group" }]);
    refused(&room, "outline", asked, "the outline cannot be read").await
}

#[tokio::test]
async fn a_pasted_scheme_is_added_after_what_the_outline_already_says() -> Test {
    let room = room().await?;
    with_outline(&room.engine)?;
    reads_first(&room).await?;
    let hers = room.read("outline.md")?;
    let scheme =
        json!([{ "action": "scheme", "stations": [{ "name": "Invierno", "units": ["Nieva."] }] }]);
    let card = room.card("outline", scheme).await?;
    accepted(&room, &card, "a scheme")?;
    let after = room.read("outline.md")?;
    for line in hers.lines() {
        assert!(after.contains(line), "{line}: {after}");
    }
    assert!(
        after.contains("Invierno") && after.contains("Nieva."),
        "{after}"
    );
    Ok(())
}
