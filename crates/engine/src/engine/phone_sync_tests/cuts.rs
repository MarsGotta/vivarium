//! A sync that ends anywhere: a dropped connection, or an app closed between two writes, on either side. The next one starts from what
//! both hold, and nothing of hers is lost, doubled, brought back or asked about when she changed it on one side only.

use super::lossy::{
    Lossy, P1, Plan, assert_quiet, at_each, lossy, part, paths, reads, save, save_over, says,
    shown, swap, syncs,
};
use super::*;

const P2: &str = "work/branches/part-2.md";

fn nothing_waits(world: &World) -> Test {
    let sheet = shown(world)?;
    assert!(sheet.is_empty(), "she is asked about {sheet:?}");
    Ok(())
}

/// Both sides say `text` in the first part, and a quiet sync does nothing.
async fn assert_both_hold(world: &World, words: &str) -> Test {
    world.sync().await?;
    nothing_waits(world)?;
    assert!(
        world.mac.text(P1)?.contains(words),
        "{}",
        world.mac.text(P1)?
    );
    assert_quiet(world).await
}

#[tokio::test(flavor = "multi_thread")]
async fn a_paragraph_the_mac_took_out_after_the_phone_got_it_stays_out() -> Test {
    let (world, host) = lossy().await?;
    let before = world.mac.text(P1)?;
    swap(
        &world.mac,
        "la del final.\n",
        "la del final.\n\nUna frase de la que me arrepiento.\n",
    )?;
    fs::write(world.mac.path(P2), part("Otra."))?;
    host.cut(&world, (reads, 1, false)).await?;
    assert!(world.phone.text(P1)?.contains("me arrepiento"));
    fs::write(world.mac.path(P1), &before)?;
    world.sync().await?;
    assert_eq!(world.phone.text(P1)?, before);
    assert_quiet(&world).await
}

#[tokio::test(flavor = "multi_thread")]
async fn a_text_the_mac_corrected_again_after_a_drop_is_not_asked_about() -> Test {
    let (world, host) = lossy().await?;
    swap(&world.mac, "la del final.", "primera corrección del Mac.")?;
    fs::write(world.mac.path(P2), part("Otra."))?;
    host.cut(&world, (reads, 1, false)).await?;
    swap(&world.mac, "primera corrección", "segunda corrección")?;
    assert_both_hold(&world, "segunda corrección del Mac.").await
}

#[tokio::test(flavor = "multi_thread")]
async fn a_part_renamed_on_the_mac_after_a_drop_is_there_once() -> Test {
    let (world, host) = lossy().await?;
    fs::write(world.mac.path(P2), part("Una parte nueva."))?;
    fs::write(world.mac.path("work/branches/part-3.md"), part("Otra."))?;
    host.cut(&world, (reads, 1, false)).await?;
    let named = "work/branches/la-cena.md";
    fs::rename(world.mac.path(P2), world.mac.path(named))?;
    world.sync().await?;
    assert_quiet(&world).await?;
    let there = paths(&world.mac)?;
    assert!(!there.contains(&P2.to_owned()) && there.contains(&named.to_owned()));
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn writing_on_after_the_answer_was_lost_is_no_conflict_with_herself() -> Test {
    let (world, host) = lossy().await?;
    world.type_in_phone(1, "Segunda, primera redacción.")?;
    host.cut(&world, (syncs, 1, true)).await?;
    assert!(world.mac.text(P1)?.contains("primera redacción"));
    world.type_in_phone(1, "Segunda, segunda redacción.")?;
    assert_both_hold(&world, "segunda redacción").await
}

#[tokio::test(flavor = "multi_thread")]
async fn a_paragraph_taken_out_on_the_phone_after_the_answer_was_lost_stays_out() -> Test {
    let (world, host) = lossy().await?;
    let before = world.phone.text(P1)?;
    swap(
        &world.phone,
        "la del final.\n",
        "la del final.\n\nMe arrepiento.\n",
    )?;
    host.cut(&world, (syncs, 1, true)).await?;
    fs::write(world.phone.path(P1), &before)?;
    world.sync().await?;
    assert_eq!(world.mac.text(P1)?, before);
    assert_quiet(&world).await
}

#[tokio::test(flavor = "multi_thread")]
async fn a_version_whose_sync_was_cut_is_recorded_once_with_its_name() -> Test {
    let (world, host) = lossy().await?;
    edit_and_name_in_phone(&world)?;
    host.cut(&world, (syncs, 1, true)).await?;
    world.sync().await?;
    let log = git(world.mac.root.path(), &["log", "--format=%s"])?;
    assert_eq!(log.matches("Antes de la fiesta").count(), 1, "{log}");
    assert_eq!(world.phone.engine.sync_state()?.snapshots, 0);
    Ok(())
}

/// Another program saves the phone's part while a sync runs.
fn saved_meanwhile(world: &World, from: &'static str, to: &'static str) -> super::lossy::Happens {
    let phone = world.phone.path(P1);
    Box::new(move || {
        let text = fs::read_to_string(&phone).unwrap_or_default();
        drop(fs::write(&phone, text.replace(from, to)));
    })
}

#[tokio::test(flavor = "multi_thread")]
async fn a_save_on_the_phone_while_it_receives_joins_at_the_next_sync() -> Test {
    let (world, host) = lossy().await?;
    swap(&world.mac, "la del final.", "del Mac.")?;
    let saves = saved_meanwhile(&world, "con tilde: así.", "del móvil.");
    host.plans(Plan {
        before: Some((reads, saves)),
        ..Plan::default()
    });
    let report = world.sync().await?;
    assert_eq!((report.received, report.conflicts, report.left), (0, 0, 1));
    assert!(world.phone.text(P1)?.contains("Primera frase, del móvil."));
    assert_both_hold(&world, "Primera frase, del móvil.").await?;
    assert!(world.phone.text(P1)?.contains("Tercera frase, del Mac."));
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn saving_again_while_the_mac_takes_the_first_text_is_no_conflict_with_herself() -> Test {
    let (world, host) = lossy().await?;
    world.type_in_phone(1, "Segunda, primera redacción.")?;
    world.phone.engine.close_work();
    // Call 0 names the text, 1 sends it, 2 merges it.
    let saves = saved_meanwhile(&world, "primera redacción", "segunda redacción");
    host.plans(Plan {
        during: Some((2, saves)),
        ..Plan::default()
    });
    world.sync().await?;
    assert!(world.mac.text(P1)?.contains("primera redacción"));
    assert!(world.phone.text(P1)?.contains("segunda redacción"));
    assert_both_hold(&world, "segunda redacción").await
}

/// Her editor saves over what it shows, or shows what came and asks nothing when she had not begun by then.
fn editor_saves(phone: &Side, shown: crate::payload::BranchView, typed: &str) -> Test {
    if save_over(phone, shown, 0, typed).is_ok() {
        return Ok(());
    }
    says(phone, P1, &["Tercera frase, del Mac."])?;
    save(phone, 0, typed)
}

/// She types on the phone, in the part the Mac also changed, at each step of a sync in turn.
#[test]
fn words_typed_on_the_phone_at_any_step_of_a_sync_are_never_lost() -> Test {
    at_each(0..6, |step| async move {
        let (world, host) = lossy().await?;
        swap(&world.mac, "la del final.", "del Mac.")?;
        world.type_in_phone(1, "Segunda, del móvil.")?;
        let shown = world.phone.engine.open_branch("work", PART)?;
        let engine = world.phone.engine.clone();
        host.plans(Plan {
            during: Some((step, Box::new(move || engine.still_typing()))),
            ..Plan::default()
        });
        world.sync().await?;
        let typed = "Primera, tecleada mientras sincronizaba.";
        editor_saves(&world.phone, shown, typed)?;
        world.phone.engine.close_work();
        world.sync().await?;
        nothing_waits(&world)?;
        let all = [typed, "Segunda, del móvil.", "Tercera frase, del Mac."];
        says(&world.mac, P1, &all)?;
        assert_quiet(&world).await
    })
}

/// A phone and a Mac that each have something to give: a part each changed, new ones, one moved and one taken out.
fn both_have_changes(world: &World) -> Test {
    world.type_in_phone(0, "Primera, del móvil.")?;
    swap(&world.mac, "la del final.", "del Mac.")?;
    for (side, name) in [(&world.phone, "movil"), (&world.mac, "mac")] {
        fs::write(
            side.path(&format!("work/branches/nueva-{name}.md")),
            part(&format!(
                "Una parte nueva, escrita en {name}, que nadie más tiene."
            )),
        )?;
        fs::rename(
            side.path(&format!("work/branches/se-mueve-{name}.md")),
            side.path(&format!("work/branches/movida-{name}.md")),
        )?;
        fs::remove_file(side.path(&format!("work/branches/se-va-{name}.md")))?;
    }
    Ok(())
}

/// The parts that are going to move or go, on both sides.
async fn with_parts_to_move() -> Result<(World, Arc<Lossy>), Box<dyn Error>> {
    let (world, host) = lossy().await?;
    for name in ["movil", "mac"] {
        for (part_name, words) in [("se-mueve", "cambia de sitio"), ("se-va", "se quita")] {
            fs::write(
                world
                    .mac
                    .path(&format!("work/branches/{part_name}-{name}.md")),
                part(&format!(
                    "La parte que {words} en {name} y no en el otro lado."
                )),
            )?;
        }
    }
    world.sync().await?;
    both_have_changes(&world)?;
    Ok((world, host))
}

async fn assert_everything_arrived(world: &World, when: &str) -> Test {
    world.sync().await?;
    nothing_waits(world)?;
    let text = world.mac.text(P1)?;
    assert!(
        text.contains("Primera, del móvil.") && text.contains("Tercera frase, del Mac."),
        "{when}: {text}"
    );
    let parts: Vec<String> = paths(&world.mac)?
        .into_iter()
        .filter_map(|path| Some(path.strip_prefix("work/branches/")?.to_owned()))
        .collect();
    let expected = [
        "movida-mac.md",
        "movida-movil.md",
        "nueva-mac.md",
        "nueva-movil.md",
        "part-1.md",
    ];
    assert_eq!(parts, expected, "{when}");
    assert_quiet(world).await
}

#[test]
fn a_connection_that_drops_at_any_call_loses_and_doubles_nothing() -> Test {
    let points = (0..12).flat_map(|nth| [(nth, false), (nth, true)]);
    at_each(points, |(nth, after)| async move {
        let (world, host) = with_parts_to_move().await?;
        host.plans(Plan {
            cut: Some((|_| true, nth, after)),
            ..Plan::default()
        });
        drop(world.sync().await);
        host.plans(Plan::default());
        assert_everything_arrived(&world, &format!("call {nth}, after {after}")).await
    })
}

#[test]
fn a_mac_closed_before_any_of_its_writes_goes_on_at_the_next_sync() -> Test {
    at_each(0..8, |writes| async move {
        let (mut world, host) = with_parts_to_move().await?;
        super::super::phone_sync::stop::before(world.mac.root.path(), writes);
        drop(tokio::time::timeout(Duration::from_secs(60), world.sync()).await?);
        super::super::phone_sync::stop::never(world.mac.root.path());
        start_again(&mut world.mac, false)?;
        if let Ok(mut engine) = host.engine.lock() {
            *engine = world.mac.engine.clone();
        }
        assert_everything_arrived(&world, &format!("before write {writes}")).await
    })
}

#[test]
fn a_phone_closed_before_any_of_its_writes_goes_on_at_the_next_sync() -> Test {
    at_each(0..6, |writes| async move {
        let (mut world, _host) = with_parts_to_move().await?;
        super::super::phone_sync::stop::before(world.phone.root.path(), writes);
        let (engine, me, target) = (
            world.phone.engine.clone(),
            world.me.clone(),
            world.target.clone(),
        );
        let closed = tokio::spawn(async move {
            engine
                .sync_with_mac(&me, &target, "iPhone de prueba", &|_| {})
                .await
                .is_ok()
        })
        .await;
        drop(closed);
        super::super::phone_sync::stop::never(world.phone.root.path());
        start_again(&mut world.phone, true)?;
        assert_everything_arrived(&world, &format!("before write {writes}")).await
    })
}

/// What a phone paired with the last version keeps is all in `base.json`: the first sync after the update starts from it.
#[tokio::test(flavor = "multi_thread")]
async fn a_phone_paired_before_the_update_syncs_safely_the_first_time() -> Test {
    let (world, _host) = with_parts_to_move().await?;
    let kept = world.phone.path(".vivarium/phone");
    for one in ["offer.json", "left-out.json", "landed.jsonl"] {
        drop(fs::remove_file(kept.join(one)));
    }
    let base: serde_json::Value = serde_json::from_slice(&fs::read(kept.join("base.json"))?)?;
    let keys: Vec<&String> = base.as_object().ok_or("no base")?.keys().collect();
    assert_eq!(keys, ["commit", "files"]);
    assert_everything_arrived(&world, "after the update").await
}

const HERS: &str = "work/branches/hers.md";
const MACS: &str = "work/branches/macs.md";

/// Each side takes the part to a place of its own, and the Mac writes in it.
fn each_moves_it(world: &World) -> Test {
    fs::rename(world.phone.path(P1), world.phone.path(HERS))?;
    swap(&world.mac, "la del final.", "del Mac.")?;
    fs::rename(world.mac.path(P1), world.mac.path(MACS))?;
    Ok(())
}

/// She writes in it on the phone, wherever the cut left it, and the next sync joins what each wrote without asking her.
async fn assert_it_is_joined(world: &World) -> Test {
    let there = |at: &&str| world.phone.path(at).exists();
    let at = [HERS, MACS].into_iter().find(there);
    let at = at.ok_or("the part is not on the phone")?;
    let text = world.phone.text(at)?;
    fs::write(
        world.phone.path(at),
        text.replace("con tilde: así.", "del móvil."),
    )?;
    world.sync().await?;
    nothing_waits(world)?;
    for side in [&world.phone, &world.mac] {
        says(side, MACS, &["del móvil.", "del Mac."])?;
    }
    assert_quiet(world).await
}

#[test]
fn a_part_each_side_moved_is_joined_after_a_cut_by_what_both_started_from() -> Test {
    let points = (0..8).flat_map(|nth| [(nth, false), (nth, true)]);
    at_each(points, |(nth, after)| async move {
        let (world, host) = lossy().await?;
        each_moves_it(&world)?;
        host.plans(Plan {
            cut: Some((|_| true, nth, after)),
            ..Plan::default()
        });
        drop(world.sync().await);
        host.plans(Plan::default());
        assert_it_is_joined(&world).await
    })
}

#[test]
fn a_part_each_side_moved_is_joined_after_the_mac_was_closed() -> Test {
    at_each(0..3, |writes| async move {
        let (mut world, host) = lossy().await?;
        each_moves_it(&world)?;
        super::super::phone_sync::stop::before(world.mac.root.path(), writes);
        drop(tokio::time::timeout(Duration::from_secs(60), world.sync()).await?);
        super::super::phone_sync::stop::never(world.mac.root.path());
        start_again(&mut world.mac, false)?;
        if let Ok(mut engine) = host.engine.lock() {
            *engine = world.mac.engine.clone();
        }
        assert_it_is_joined(&world).await
    })
}

#[test]
fn a_part_each_side_moved_is_joined_after_the_phone_was_closed() -> Test {
    at_each(0..4, |writes| async move {
        let (mut world, _host) = lossy().await?;
        each_moves_it(&world)?;
        super::super::phone_sync::stop::before(world.phone.root.path(), writes);
        let (engine, me, target) = (
            world.phone.engine.clone(),
            world.me.clone(),
            world.target.clone(),
        );
        let closed = tokio::spawn(async move {
            engine
                .sync_with_mac(&me, &target, "iPhone de prueba", &|_| {})
                .await
                .is_ok()
        })
        .await;
        drop(closed);
        super::super::phone_sync::stop::never(world.phone.root.path());
        start_again(&mut world.phone, true)?;
        assert_it_is_joined(&world).await
    })
}
