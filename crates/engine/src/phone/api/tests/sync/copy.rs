//! A phone that uses the copy in the cloud and also meets the Mac: what each way brought is not news for the other.

use super::*;
use crate::cloud::payload::{CloudConnect, CloudOutcome};

const PART: &str = "work/branches/part-1.md";

struct Both {
    world: World,
    _copy: tempfile::TempDir,
}

fn connect(side: &Side, address: &str, device: &str, join: bool) -> Test {
    let request = CloudConnect {
        address: address.to_owned(),
        user: None,
        key: None,
        github: false,
        device: device.to_owned(),
        join,
        folder: None,
    };
    match side.engine.connect_cloud(&request)? {
        CloudOutcome::Done { .. } => {}
        other => return Err(format!("{device} not connected: {other:?}").into()),
    }
    side.engine.cloud_catch_up();
    Ok(())
}

/// A Mac and a phone that met, and are both connected to the same copy.
async fn both() -> Result<Both, Box<dyn Error>> {
    let world = world_synced().await?;
    let copy = tempfile::tempdir()?;
    git(copy.path(), &["init", "--quiet", "--bare", "."])?;
    git(copy.path(), &["config", "uploadpack.allowFilter", "true"])?;
    let address = copy.path().to_string_lossy().into_owned();
    connect(&world.mac, &address, "Mac", false)?;
    connect(&world.phone, &address, "iPhone", true)?;
    world.mac.engine.cloud_catch_up();
    Ok(Both { world, _copy: copy })
}

fn change(side: &Side, was: &str, now: &str) -> Test {
    let text = side.text(PART)?;
    assert!(text.contains(was), "{was} is not in {text}");
    Ok(fs::write(side.path(PART), text.replace(was, now))?)
}

/// Puts what is on the side's disk into a version, as writing does after a pause.
fn record(side: &Side) -> Test {
    let root = side.engine.root()?;
    let recorded = side.engine.record_for_the_copy(&root);
    Ok(recorded.ok_or("not recorded")?)
}

fn nothing_is_asked(world: &World) -> Test {
    for side in [&world.mac, &world.phone] {
        let questions = side.engine.cloud_status().questions;
        assert!(questions.is_empty(), "{questions:?}");
    }
    let conflicts = world.phone.engine.sync_state()?.conflicts;
    assert!(conflicts.is_empty(), "{conflicts:?}");
    Ok(())
}

/// How many of the versions the side lists for the part say exactly this.
fn listed(side: &Side, says: &str) -> Result<usize, Box<dyn Error>> {
    let root = side.engine.root()?;
    let file = root.join(PART);
    let versions = store::list(&root, &file).ok_or("no versions")?;
    Ok(versions
        .iter()
        .filter_map(|version| store::bytes_of(&root, &version.id, &file))
        .filter(|bytes| String::from_utf8_lossy(bytes).contains(says))
        .count())
}

#[tokio::test(flavor = "multi_thread")]
async fn e132_what_the_phone_wrote_and_reached_the_mac_both_ways_is_there_once() -> Test {
    let both = both().await?;
    let world = &both.world;
    nothing_is_asked(world)?;
    change(&world.phone, "Primera frase", "Frase del móvil")?;
    world.phone.engine.cloud_catch_up();
    world.sync().await?;
    world.mac.engine.cloud_catch_up();
    nothing_is_asked(world)?;
    for side in [&world.mac, &world.phone] {
        assert!(side.text(PART)?.contains("Frase del móvil"));
        assert_eq!(listed(side, "Frase del móvil")?, 1);
    }
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn e132_writing_on_after_the_mac_took_it_over_the_network_asks_nothing() -> Test {
    let both = both().await?;
    let world = &both.world;
    change(&world.phone, "Primera frase", "Frase del móvil")?;
    record(&world.phone)?;
    world.sync().await?;
    change(&world.phone, "Frase del móvil", "Frase corregida")?;
    world.phone.engine.cloud_catch_up();
    // The Mac holds the first of the two, from the meeting, and the copy holds both.
    world.mac.engine.cloud_catch_up();
    nothing_is_asked(world)?;
    assert!(world.mac.text(PART)?.contains("Frase corregida"));
    meeting_again_asks_nothing(world).await
}

/// One more meeting and one more turn of the phone's: nothing to ask, and the same words on both.
async fn meeting_again_asks_nothing(world: &World) -> Test {
    world.sync().await?;
    world.phone.engine.cloud_catch_up();
    nothing_is_asked(world)?;
    for side in [&world.mac, &world.phone] {
        assert!(side.text(PART)?.contains("Frase corregida"));
    }
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn e132_what_the_mac_wrote_and_the_copy_brought_is_not_sent_back_as_the_phones() -> Test {
    let both = both().await?;
    let world = &both.world;
    change(&world.mac, "Segunda frase", "Frase del Mac")?;
    world.mac.engine.cloud_catch_up();
    world.phone.engine.cloud_catch_up();
    assert!(world.phone.text(PART)?.contains("Frase del Mac"));
    change(&world.mac, "Frase del Mac", "Frase del Mac, seguida")?;
    let report = world.sync().await?;
    assert_eq!(report.conflicts, 0, "{report:?}");
    nothing_is_asked(world)?;
    for side in [&world.mac, &world.phone] {
        assert!(side.text(PART)?.contains("Frase del Mac, seguida"));
    }
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn e132_the_mac_writing_elsewhere_after_the_meeting_is_joined_with_what_the_phone_wrote_on()
-> Test {
    let both = both().await?;
    let world = &both.world;
    change(&world.phone, "Primera frase", "Frase del móvil")?;
    record(&world.phone)?;
    world.sync().await?;
    change(&world.mac, "Tercera frase", "Frase del Mac")?;
    change(&world.phone, "Frase del móvil", "Frase corregida")?;
    world.phone.engine.cloud_catch_up();
    world.mac.engine.cloud_catch_up();
    nothing_is_asked(world)?;
    let text = world.mac.text(PART)?;
    assert!(
        text.contains("Frase corregida") && text.contains("Frase del Mac"),
        "{text}"
    );
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn e132_what_the_mac_took_from_the_copy_the_phone_writes_on_and_brings_over_the_network()
-> Test {
    let both = both().await?;
    let world = &both.world;
    change(&world.phone, "Primera frase", "Frase del móvil")?;
    record(&world.phone)?;
    world.phone.engine.cloud_catch_up();
    world.mac.engine.cloud_catch_up();
    assert!(world.mac.text(PART)?.contains("Frase del móvil"));
    change(&world.phone, "Frase del móvil", "Frase corregida")?;
    let report = world.sync().await?;
    assert_eq!(report.conflicts, 0, "{report:?}");
    nothing_is_asked(world)?;
    for side in [&world.mac, &world.phone] {
        assert!(side.text(PART)?.contains("Frase corregida"));
    }
    world.phone.engine.cloud_catch_up();
    world.mac.engine.cloud_catch_up();
    nothing_is_asked(world)
}
