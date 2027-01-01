//! What a sync does not take, or leaves for the next one: it is said, with its reason, and never taken for something she removed.

use std::os::unix::fs::PermissionsExt;

use super::lossy::{
    P1, assert_quiet, assert_settled, left, one_left, save, save_over, says, shown, sides, swap,
};
use super::*;
use crate::store::layout::MAX_FILE;

const COVER: &str = "work/media/cover.bin";
const RENAMED: &str = "mareas/branches/part-1.md";

fn mode(path: &Path, mode: u32) -> Test {
    Ok(fs::set_permissions(path, fs::Permissions::from_mode(mode))?)
}

fn grow_too_big(side: &Side) -> Test {
    Ok(fs::File::create(side.path(COVER))?.set_len(MAX_FILE + 1)?)
}

#[tokio::test(flavor = "multi_thread")]
async fn a_picture_too_big_to_travel_stays_on_the_other_side_as_it_was_and_is_said() -> Test {
    picture_too_big(true).await?;
    picture_too_big(false).await
}

async fn picture_too_big(on_the_mac: bool) -> Test {
    let world = world_synced().await?;
    let (big, other) = sides(&world, !on_the_mac);
    grow_too_big(big)?;
    world.sync().await?;
    assert_eq!(other.read(COVER)?, media());
    assert_eq!(left(&world)?, [one_left(COVER, "big", on_the_mac)]);
    // It fits again: it travels, and there is nothing to say.
    fs::write(big.path(COVER), b"small")?;
    world.sync().await?;
    assert_eq!(other.read(COVER)?, b"small");
    assert_settled(&world)?;
    assert_quiet(&world).await
}

#[tokio::test(flavor = "multi_thread")]
async fn a_part_or_a_folder_that_cannot_be_read_removes_nothing_on_the_other_side() -> Test {
    for on_the_mac in [true, false] {
        let world = world_synced().await?;
        let cases = [
            (P1, 0o644, 0o000),
            ("work/branches", 0o755, 0o000),
            ("work/branches", 0o755, 0o600),
            ("work/branches", 0o755, 0o300),
        ];
        for case in cases {
            cannot_be_read(&world, on_the_mac, case).await?;
        }
        world.sync().await?;
        assert_settled(&world)?;
        assert_quiet(&world).await?;
    }
    Ok(())
}

/// Syncs while a side keeps something shut, and opens it again.
async fn cannot_be_read(
    world: &World,
    on_the_mac: bool,
    (path, open, closed): (&str, u32, u32),
) -> Test {
    let (shut, other) = sides(world, !on_the_mac);
    mode(&shut.path(path), closed)?;
    let result = world.sync().await;
    let said = left(world);
    mode(&shut.path(path), open)?;
    result?;
    assert!(other.path(P1).exists(), "{path} {closed:o}");
    let said = said?;
    assert_eq!(said.len(), 1, "{path} {closed:o}: {said:?}");
    assert_eq!((said[0].1.as_str(), said[0].2), ("unreadable", on_the_mac));
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn a_part_with_a_second_name_on_the_mac_stays_on_the_phone() -> Test {
    let world = world_synced().await?;
    fs::hard_link(world.mac.path(P1), world.mac.root.path().join(".copia"))?;
    world.sync().await?;
    assert!(world.phone.path(P1).exists());
    assert_eq!(left(&world)?, [one_left(P1, "linked", true)]);
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn a_part_edited_on_one_side_and_too_big_on_the_other_keeps_the_edit() -> Test {
    let world = world_synced().await?;
    grow_too_big(&world.mac)?;
    fs::write(world.phone.path(COVER), b"mine")?;
    world.sync().await?;
    assert_eq!(world.phone.read(COVER)?, b"mine");
    assert_eq!(left(&world)?, [one_left(COVER, "big", true)]);
    fs::write(world.mac.path(COVER), media())?;
    world.sync().await?;
    assert_eq!(world.mac.read(COVER)?, b"mine");
    assert_quiet(&world).await
}

/// She typed on the Mac a moment ago in one paragraph, and the phone changed another: the part waits, and once she stops they join.
#[tokio::test(flavor = "multi_thread")]
async fn a_part_that_waited_while_she_typed_on_the_mac_joins_once_she_stops() -> Test {
    waited_while_she_typed(true).await?;
    waited_while_she_typed(false).await
}

/// What she typed on the Mac was saved by the editor, or by another program with the part open.
async fn waited_while_she_typed(saved: bool) -> Test {
    let world = world_synced().await?;
    world.type_in_phone(0, "Primera, del móvil.")?;
    if saved {
        save(&world.mac, 2, "Tercera, del Mac.")?;
    } else {
        world.mac.engine.open_branch("work", PART)?;
        let whole = "Tercera frase, la del final.";
        swap(&world.mac, whole, "Tercera, del Mac.")?;
    }
    world.mac.engine.still_typing();
    assert_eq!(world.sync().await?.conflicts, 0);
    assert_eq!(left(&world)?, [one_left(P1, "typing", true)]);
    // Neither side changed.
    says(&world.phone, P1, &["la del final."])?;
    world.mac.engine.close_work();
    joined_and_settled(&world, &["Primera, del móvil.", "Tercera, del Mac."]).await
}

/// She writes in the part on the Mac, renames its work there and goes on typing in it.
fn write_rename_and_go_on(mac: &Side) -> Test {
    save(mac, 2, "Tercera, del Mac.")?;
    mac.engine.save_named_version("work", PART, "Una")?;
    mac.engine.close_work();
    fs::rename(mac.path("work"), mac.path("mareas"))?;
    mac.engine.open_branch("mareas", PART)?;
    mac.engine.still_typing();
    Ok(())
}

/// The part waited in a work that has another name on the Mac by now, and she had written in it there before: what both started from is
/// an older text of the place it left, and the two changes are joined by it.
#[tokio::test(flavor = "multi_thread")]
async fn a_part_that_waited_in_a_work_the_mac_renamed_is_joined_without_asking() -> Test {
    let world = world_synced().await?;
    world.type_in_phone(0, "Primera, del móvil.")?;
    write_rename_and_go_on(&world.mac)?;
    world.sync().await?;
    assert_eq!(left(&world)?.len(), 1, "it waits while she types");
    world.mac.engine.close_work();
    world.sync().await?;
    assert_eq!(shown(&world)?, [], "she is asked");
    for side in [&world.phone, &world.mac] {
        says(side, RENAMED, &["Primera, del móvil.", "Tercera, del Mac."])?;
    }
    assert_quiet(&world).await
}

/// The next sync joins what waited, and nothing waits any more.
async fn joined_and_settled(world: &World, words: &[&str]) -> Test {
    world.sync().await?;
    says(&world.mac, P1, words)?;
    assert_settled(world)?;
    assert_quiet(world).await
}

/// Her editor on the phone holds words that are not in the file yet: nothing is written under it, and it saves as if nothing came.
#[tokio::test(flavor = "multi_thread")]
async fn a_sync_does_not_write_under_the_part_she_is_typing_in_on_the_phone() -> Test {
    let world = world_synced().await?;
    let editor = world.phone.engine.open_branch("work", PART)?;
    world.phone.engine.still_typing();
    swap(&world.mac, "la del final.", "del Mac.")?;
    world.sync().await?;
    assert_eq!(left(&world)?, [one_left(P1, "typing", false)]);
    let typed = "Primera, tecleada durante la sincronización.";
    save_over(&world.phone, editor, 0, typed)?;
    world.phone.engine.close_work();
    joined_and_settled(&world, &[typed, "Tercera frase, del Mac."]).await
}

/// A part open on the phone and not typed in is written, and the editor is told so it can follow the file.
#[tokio::test(flavor = "multi_thread")]
async fn a_part_open_and_idle_on_either_side_takes_the_others_text() -> Test {
    let world = world_synced().await?;
    world.phone.engine.open_branch("work", PART)?;
    swap(&world.mac, "la del final.", "del Mac.")?;
    assert_eq!(world.sync().await?.received, 1);
    world.mac.engine.open_branch("work", PART)?;
    world.type_in_phone(0, "Primera, del móvil.")?;
    assert_eq!(world.sync().await?.taken, 1);
    assert!(left(&world)?.is_empty());
    assert_quiet(&world).await
}
