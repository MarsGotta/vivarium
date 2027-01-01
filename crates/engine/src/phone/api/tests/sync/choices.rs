//! The sheet of a text both sides changed: it shows the passages both changed, her choice settles those, and everything else both
//! wrote stays, whichever she chooses.

use super::lossy::{P1, assert_quiet, save, shown, swap};
use super::*;
use crate::base::error::EngineError;
use crate::base::locks::lock;
use crate::phone::rounds::told::{SyncProgress, SyncStage};

/// The second paragraph changed on both sides, the first only on the Mac and the third only on the phone.
async fn a_passage_waits_among_others() -> Result<World, Box<dyn Error>> {
    let world = world_synced().await?;
    world.type_in_phone(1, "Segunda, del móvil.")?;
    world.type_in_phone(2, "Tercera, reescrita en el móvil.")?;
    swap(
        &world.mac,
        "Segunda frase, la del medio.",
        "Segunda, del Mac.",
    )?;
    swap(
        &world.mac,
        "Primera frase, con tilde: así.",
        "Primera, reescrita en el Mac.",
    )?;
    assert_eq!(world.sync().await?.conflicts, 1);
    let passage = (
        "Segunda, del móvil.\n".to_owned(),
        "Segunda, del Mac.\n".to_owned(),
    );
    assert_eq!(shown(&world)?, [passage]);
    Ok(world)
}

/// Both sides hold the part with these three paragraphs, and nothing waits.
async fn assert_both_say(world: &World, paragraphs: [&str; 3]) -> Test {
    world.sync().await?;
    let (front, _) = TEXT.split_once("Primera").ok_or("no text")?;
    let expected = format!("{front}{}\n", paragraphs.join("\n\n"));
    assert_eq!(world.phone.text(P1)?, expected);
    assert_eq!(world.mac.text(P1)?, expected);
    assert_quiet(world).await
}

#[tokio::test(flavor = "multi_thread")]
async fn keeping_hers_settles_the_passage_and_keeps_what_only_the_mac_changed() -> Test {
    let world = a_passage_waits_among_others().await?;
    world.choose(P1, SyncChoice::Mine)?;
    let kept = [
        "Primera, reescrita en el Mac.",
        "Segunda, del móvil.",
        "Tercera, reescrita en el móvil.",
    ];
    assert!(
        world
            .phone
            .text(P1)?
            .ends_with(&format!("{}\n", kept.join("\n\n")))
    );
    assert_both_say(&world, kept).await
}

#[tokio::test(flavor = "multi_thread")]
async fn keeping_the_macs_settles_the_passage_and_keeps_what_only_the_phone_changed() -> Test {
    let world = a_passage_waits_among_others().await?;
    world.choose(P1, SyncChoice::Mac)?;
    let kept = [
        "Primera, reescrita en el Mac.",
        "Segunda, del Mac.",
        "Tercera, reescrita en el móvil.",
    ];
    assert_both_say(&world, kept).await
}

/// Syncs, and has her answer the sheet once the Mac has answered and the phone is putting it away. Says how her answer went.
async fn chosen_during_a_sync(
    world: &World,
    choose: impl Fn() -> Result<(), EngineError> + Sync,
) -> Result<Result<(), EngineError>, Box<dyn Error>> {
    let went = std::sync::Mutex::new(None);
    let progress = |progress: SyncProgress| {
        if progress.stage == SyncStage::Merging {
            *lock(&went) = Some(choose());
        }
    };
    let engine = &world.phone.engine;
    engine
        .sync_with_mac(&world.me, &world.target, "iPhone de prueba", &progress)
        .await?;
    let went = lock(&went).take();
    went.ok_or_else(|| "the sync never put anything away".into())
}

/// The app syncs by itself while the sheet is open, and what it knew before her choice would be written over it: she would be asked
/// again. The phone says that it is busy, and her choice counts when it is made after the sync.
#[tokio::test(flavor = "multi_thread")]
async fn a_choice_made_while_a_sync_runs_waits_for_its_end_and_counts() -> Test {
    let world = a_passage_waits_among_others().await?;
    let engine = &world.phone.engine;
    let stamp = engine.sync_state()?.conflicts[0].stamp.clone();
    let choose = || engine.resolve_sync_conflict(P1, SyncChoice::Mine, &stamp);
    let went = chosen_during_a_sync(&world, choose).await?;
    assert!(matches!(went, Err(EngineError::Busy)), "{went:?}");
    choose()?;
    assert!(engine.sync_state()?.conflicts.is_empty());
    let kept = [
        "Primera, reescrita en el Mac.",
        "Segunda, del móvil.",
        "Tercera, reescrita en el móvil.",
    ];
    assert_both_say(&world, kept).await
}

#[tokio::test(flavor = "multi_thread")]
async fn a_text_changed_after_the_sheet_was_shown_is_shown_again_and_not_settled() -> Test {
    let world = a_passage_waits_among_others().await?;
    let stamp = world.phone.engine.sync_state()?.conflicts[0].stamp.clone();
    let choose = |stamp: &str| {
        let engine = &world.phone.engine;
        engine.resolve_sync_conflict(P1, SyncChoice::Mac, stamp)
    };
    // She goes on writing in the same passage: what she was shown is not what the choice would throw away.
    world.type_in_phone(1, "Segunda, del móvil y más larga.")?;
    let mine = world.phone.text(P1)?;
    assert!(choose(&stamp).is_err());
    assert_eq!(world.phone.text(P1)?, mine);
    let state = world.phone.engine.sync_state()?;
    assert_eq!(shown(&world)?[0].0, "Segunda, del móvil y más larga.\n");
    // A change anywhere else does not touch what she was shown, and stays.
    world.type_in_phone(2, "Tercera, otra vez.")?;
    choose(&state.conflicts[0].stamp)?;
    let kept = [
        "Primera, reescrita en el Mac.",
        "Segunda, del Mac.",
        "Tercera, otra vez.",
    ];
    assert_both_say(&world, kept).await
}

#[tokio::test(flavor = "multi_thread")]
async fn a_text_left_for_later_keeps_its_passages_and_takes_what_the_mac_writes_since() -> Test {
    let world = world_synced().await?;
    world.type_in_phone(1, "Segunda, del móvil.")?;
    save(&world.mac, 1, "Segunda, del Mac.")?;
    let waits = |macs: &str| ("Segunda, del móvil.\n".to_owned(), format!("{macs}\n"));
    for _ in 0..2 {
        world.sync().await?;
        assert_eq!(shown(&world)?, [waits("Segunda, del Mac.")]);
    }
    save(&world.mac, 1, "Segunda, del Mac, corregida.")?;
    world.sync().await?;
    assert_eq!(shown(&world)?, [waits("Segunda, del Mac, corregida.")]);
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn a_passage_she_makes_the_same_by_hand_waits_no_more() -> Test {
    let world = a_passage_waits_among_others().await?;
    world.type_in_phone(1, "Segunda, del Mac.")?;
    assert!(world.phone.engine.sync_state()?.conflicts.is_empty());
    let kept = [
        "Primera, reescrita en el Mac.",
        "Segunda, del Mac.",
        "Tercera, reescrita en el móvil.",
    ];
    assert_both_say(&world, kept).await
}

#[tokio::test(flavor = "multi_thread")]
async fn an_underlined_heading_inside_a_passage_is_shown_whole() -> Test {
    let world = world_synced().await?;
    let both = |who: &str| format!("La cena {who}\n=======\nTexto {who}.");
    let old = "Segunda frase, la del medio.";
    swap(&world.phone, old, &both("del móvil"))?;
    swap(&world.mac, old, &both("del Mac"))?;
    assert_eq!(world.sync().await?.conflicts, 1);
    let expected = (both("del móvil") + "\n", both("del Mac") + "\n");
    assert_eq!(shown(&world)?, [expected]);
    Ok(())
}

async fn assert_whole_on_both(world: &World, path: &str, bytes: [u8; 3]) -> Test {
    world.sync().await?;
    assert_eq!(world.mac.read(path)?, bytes);
    assert_quiet(world).await
}

#[tokio::test(flavor = "multi_thread")]
async fn a_picture_both_replaced_waits_and_her_choice_keeps_one_whole() -> Test {
    let world = world_synced().await?;
    let cover = "work/media/cover.bin";
    for (choice, chosen) in [(SyncChoice::Mine, 1_u8), (SyncChoice::Mac, 2)] {
        fs::write(world.phone.path(cover), [0, 1, chosen])?;
        fs::write(world.mac.path(cover), [0, 2, chosen])?;
        world.sync().await?;
        let waiting = world.phone.engine.sync_state()?.conflicts;
        assert!(waiting.len() == 1 && waiting[0].binary, "{waiting:?}");
        world.choose(cover, choice)?;
        assert_whole_on_both(&world, cover, [0, chosen, chosen]).await?;
    }
    Ok(())
}

/// What the current version of the app left on a phone that waits for her: no base text, and the passages it worked out itself.
fn as_the_last_version_left_it(world: &World) -> Test {
    let file = world.phone.path(".vivarium/phone/conflicts.json");
    let mut held: serde_json::Value = serde_json::from_slice(&fs::read(&file)?)?;
    let item = held[0].as_object_mut().ok_or("nothing waits")?;
    item.remove("baseHash").ok_or("no base")?;
    let hunk = serde_json::json!({"base": "", "mac": "Segunda, del Mac.\n", "phone": "Segunda, del móvil.\n"});
    item.insert("hunks".to_owned(), serde_json::json!([hunk]));
    fs::write(&file, serde_json::to_vec(&held)?)?;
    for one in ["offer.json", "left-out.json", "landed.jsonl"] {
        drop(fs::remove_file(
            world.phone.path(".vivarium/phone").join(one),
        ));
    }
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn a_text_that_waited_before_the_update_shows_every_difference_until_it_syncs() -> Test {
    let world = a_passage_waits_among_others().await?;
    as_the_last_version_left_it(&world)?;
    // With nothing to tell what only one side changed, she is shown it all, so no choice throws away what she did not see.
    let sheet = format!("{:?}", shown(&world)?);
    for words in [
        "Primera, reescrita",
        "Segunda, del Mac",
        "Tercera, reescrita",
    ] {
        assert!(sheet.contains(words), "{sheet}");
    }
    assert_eq!(world.sync().await?.conflicts, 1);
    assert_eq!(shown(&world)?.len(), 1, "only the passage both changed");
    world.choose(P1, SyncChoice::Mine)?;
    let kept = [
        "Primera, reescrita en el Mac.",
        "Segunda, del móvil.",
        "Tercera, reescrita en el móvil.",
    ];
    assert_both_say(&world, kept).await
}
