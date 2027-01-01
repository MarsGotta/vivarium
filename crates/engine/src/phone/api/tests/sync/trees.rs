//! The library on the phone: what she says a tree is at travels as on the desktop, and «Eliminar…» is the Mac's to carry out.

use std::path::PathBuf;

use super::*;
use crate::engine::Services;
use crate::library::payload::SpaceStatus;
use crate::tree::payload::TreeState;

const PART: &str = "work/branches/part-1.md";

/// Hands the Mac a Trash of its own: a folder of the test, never the computer's.
fn give_a_trash(world: &World) -> Result<tempfile::TempDir, Box<dyn Error>> {
    let trash = tempfile::tempdir()?;
    let at: PathBuf = trash.path().to_owned();
    world.mac.engine.hand_services(Services {
        trash: Some(Box::new(move |folder| {
            let to = at.join(folder.file_name().ok_or(std::io::ErrorKind::InvalidInput)?);
            fs::rename(folder, &to)?;
            Ok(to)
        })),
        ..Services::default()
    });
    Ok(trash)
}

async fn ask_to_trash(world: &World, folder: &str) -> Result<(), SyncError> {
    world
        .phone
        .engine
        .ask_mac_to_trash(&world.me, &world.target, "iPhone de prueba", folder)
        .await
}

fn refused(result: Result<(), SyncError>) -> Option<String> {
    match result {
        Err(SyncError::Refused(reason)) => Some(reason),
        _ => None,
    }
}

// E78, E79: the states are written in the tree's index, one after the other, and the Mac holds the last.
#[tokio::test(flavor = "multi_thread")]
async fn e78_two_changes_of_state_reach_the_mac_in_order() -> Test {
    let world = world_synced().await?;
    let phone = &world.phone.engine;

    phone.set_tree_state("work", Some(TreeState::Paused))?;
    phone.set_tree_state("work", Some(TreeState::Reviewing))?;
    phone.archive_tree("work", true, None)?;
    world.sync().await?;

    let index = world.mac.text("work/index.md")?;
    assert!(
        index.contains("x-vivarium-state: \"en-revision\""),
        "{index}"
    );
    assert!(
        index.contains("x-vivarium-archived: \"2026-12-21\""),
        "{index}"
    );
    assert_eq!(
        world.mac.read("work/index.md")?,
        world.phone.read("work/index.md")?
    );
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn e79_the_mac_sends_the_whole_folder_to_its_trash_and_it_leaves_the_phone() -> Test {
    let world = world_synced().await?;
    let trash = give_a_trash(&world)?;
    let edited = format!(
        "{}\nUna línea que solo está en el teléfono.\n",
        world.phone.text(PART)?
    );
    fs::write(world.phone.path(PART), &edited)?;

    ask_to_trash(&world, "work").await?;

    // What she had written on the phone went to the Mac before the folder did.
    let binned = trash.path().join("work");
    assert_eq!(
        fs::read_to_string(binned.join("branches/part-1.md"))?,
        edited
    );
    assert_eq!(fs::read(binned.join("media/cover.bin"))?, media());
    assert!(!world.mac.path("work").exists());
    assert!(!world.phone.path("work/index.md").exists());
    assert!(!world.phone.path(PART).exists());
    let SpaceStatus::Space { works, .. } = world.phone.engine.space_status() else {
        return Err("no space".into());
    };
    assert!(works.iter().all(|work| work.id != "work"), "{works:?}");
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn e79_a_mac_with_no_trash_to_give_keeps_the_tree_on_both() -> Test {
    let world = world_synced().await?;

    assert_eq!(
        refused(ask_to_trash(&world, "work").await).as_deref(),
        Some("held")
    );

    assert!(world.mac.path(PART).exists() && world.phone.path(PART).exists());
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn e79_a_tree_she_has_open_on_the_mac_stays() -> Test {
    let world = world_synced().await?;
    let _trash = give_a_trash(&world)?;
    world.mac.engine.open_work("work")?;
    world.mac.engine.open_branch("work", "branches/part-1.md")?;

    assert_eq!(
        refused(ask_to_trash(&world, "work").await).as_deref(),
        Some("open")
    );

    assert!(world.mac.path(PART).exists() && world.phone.path(PART).exists());
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn a_tree_with_a_text_that_waits_for_her_choice_stays() -> Test {
    let world = world_synced().await?;
    let trash = give_a_trash(&world)?;
    both_change_the_second_paragraph(&world)?;

    assert_eq!(
        refused(ask_to_trash(&world, "work").await).as_deref(),
        Some("conflict")
    );

    assert!(world.mac.path(PART).exists() && world.phone.path(PART).exists());
    assert_eq!(fs::read_dir(trash.path())?.count(), 0);
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn only_a_tree_of_the_space_can_be_asked_for() -> Test {
    let world = world_synced().await?;
    let trash = give_a_trash(&world)?;
    for (folder, reason) in [
        ("..", "path"),
        ("work/branches", "path"),
        (".vivarium", "path"),
        ("no-such-tree", "notFound"),
    ] {
        let reply = ask(
            &world,
            Call::Trash {
                folder: folder.to_owned(),
            },
        )
        .await?;
        assert_eq!(reply, Reply::refused(reason), "{folder}");
    }
    assert_eq!(fs::read_dir(trash.path())?.count(), 0);
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn e79_without_the_mac_nothing_changes() -> Test {
    let mut world = world_synced().await?;
    let elsewhere = tempfile::tempdir()?;
    // The Mac stops listening.
    world.hub = open_hub(elsewhere.path(), Arc::new(world.mac.engine.clone()))?;

    assert!(matches!(
        ask_to_trash(&world, "work").await,
        Err(SyncError::Link(_))
    ));

    assert!(world.mac.path(PART).exists() && world.phone.path(PART).exists());
    Ok(())
}
