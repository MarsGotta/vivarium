//! E16 on the phone: what a sync brings that she did not do there.

use super::*;
use crate::outside_files::{OutsideKind, OutsideNotice};

const ROOT: &str = "work/roots/characters/nora.md";
const NORA: &str =
    "---\ntype: Character\ntitle: Nora\n---\n\nNora cuenta los barcos desde el muelle.\n";

fn told(world: &World) -> Vec<(String, String, OutsideKind)> {
    let notices: Vec<OutsideNotice> = world.phone.engine.take_arrived();
    notices
        .into_iter()
        .flat_map(|notice| notice.files)
        .map(|file| (file.id, file.name, file.change))
        .collect()
}

#[tokio::test(flavor = "multi_thread")]
async fn e16_the_first_copy_is_not_something_that_changed_outside() -> Test {
    let world = world_synced().await?;
    assert_eq!(told(&world), []);
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn e16_texts_changed_added_and_removed_on_the_mac_are_told_once() -> Test {
    let world = world_synced().await?;
    write_all(
        world.mac.root.path(),
        &[
            (ROOT, NORA.as_bytes().to_vec()),
            (
                "work/index.md",
                b"---\nokf_version: \"0.3\"\ntitle: Mareas\n---\n\nUna.\n".to_vec(),
            ),
            ("work/branches/.hidden/x.md", b"nothing of hers\n".to_vec()),
            (
                "work/roots/characters/old.md",
                b"---\ntype: Character\nsuperseded_by: nora.md\n---\n".to_vec(),
            ),
        ],
    )?;
    fs::write(
        world.mac.path("work/branches/part-1.md"),
        format!("{TEXT}\nUna frase.\n"),
    )?;
    world.sync().await?;
    let mut said = told(&world);
    said.sort_by(|a, b| a.0.cmp(&b.0));
    assert_eq!(
        said,
        [
            (
                "branches/part-1.md".to_owned(),
                "Parte (I)".to_owned(),
                OutsideKind::Changed
            ),
            (
                "roots/characters/nora.md".to_owned(),
                "Nora".to_owned(),
                OutsideKind::New
            ),
        ]
    );
    assert_eq!(told(&world), [], "taken once");

    fs::remove_file(world.mac.path(ROOT))?;
    world.sync().await?;
    assert_eq!(
        told(&world),
        [(
            "roots/characters/nora.md".to_owned(),
            "Nora".to_owned(),
            OutsideKind::Missing
        )]
    );
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn e16_what_she_changed_on_the_phone_is_never_listed() -> Test {
    let world = world_synced().await?;
    world.type_in_phone(0, "Esto lo escribí en el teléfono.")?;
    world.sync().await?;
    world.sync().await?;
    assert_eq!(told(&world), []);
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn e16_what_changed_can_be_seen_and_put_back() -> Test {
    let world = world_synced().await?;
    let before = world.phone.text("work/branches/part-1.md")?;
    fs::write(
        world.mac.path("work/branches/part-1.md"),
        TEXT.replace("la del medio", "la otra"),
    )?;
    world.sync().await?;
    assert_eq!(told(&world).len(), 1);
    let passages = world
        .phone
        .engine
        .arrived_passages("work", "branches/part-1.md")?;
    assert_eq!(passages.len(), 1);
    world
        .phone
        .engine
        .take_back_arrived("work", "branches/part-1.md")?;
    assert_eq!(world.phone.text("work/branches/part-1.md")?, before);
    // It is a change of hers: the next sync takes it to the Mac.
    world.sync().await?;
    assert_eq!(world.mac.text("work/branches/part-1.md")?, before);
    Ok(())
}
