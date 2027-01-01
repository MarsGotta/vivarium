//! A save of a root never waits for a version: it records one only before it turns a root to the new format, and then the
//! engine's state is not held while git keeps it.

use std::fs;

use crate::base::locks::lock;
use crate::engine::Engine;
use crate::roots::additions::{
    AdditionAs, AdditionOutcome, AdditionRequest, AdditionSource, Resolution,
};
use crate::roots::api::tests::properties::{NORA, WORK, tidewater};
use crate::roots::payload::RootEdits;
use crate::writing::api::tests::support::{answered, while_git_waits};

type Test = Result<(), Box<dyn std::error::Error>>;

fn alias(engine: &Engine, name: &str) -> Result<(), crate::base::error::EngineError> {
    let base = engine.open_root(WORK, NORA)?.revision;
    let changes = RootEdits {
        aliases: vec![name.to_owned()],
        ..RootEdits::default()
    };
    engine.save_root(WORK, NORA, &base, changes).map(|_| ())
}

#[test]
fn a_root_is_turned_to_the_new_format_while_git_keeps_the_engine_answering() -> Test {
    let (space, engine, work) = tidewater()?;
    let (turning, other) = (engine.clone(), engine.clone());

    let (turned, asked) = while_git_waits(
        (space.path(), "commit-tree"),
        move || alias(&turning, "La vigía"),
        move || other.root_properties(WORK, NORA).and(other.work(WORK)),
    )?;

    turned?;
    asked?;
    assert!(fs::read_to_string(work.join(NORA))?.contains("x-vivarium-properties"));
    Ok(())
}

#[test]
fn an_addition_from_a_part_on_turns_a_root_while_git_keeps_the_engine_answering() -> Test {
    let (space, engine, work) = tidewater()?;
    let theo = "roots/characters/theo.md";
    let old = "---\ntype: Character\ntitle: Theo Marlow\nx-vivarium-fields:\n  - label: Barca\n    value: Una chalupa azul\n---\n";
    fs::write(work.join(theo), old)?;
    let request = AdditionRequest {
        source: AdditionSource {
            document: Some("branches/ep3-harvest-festival/ch-05-iris/part-2.md".to_owned()),
            words: "Una chalupa gris".to_owned(),
            block_id: None,
            from_ai: false,
            title: None,
        },
        root_id: theo.to_owned(),
        keep: AdditionAs::Field {
            key: "own:Barca".to_owned(),
        },
        text: "Una chalupa gris".to_owned(),
        resolution: Some(Resolution::Since),
    };
    let (adding, other) = (engine.clone(), engine.clone());

    let (added, asked) = while_git_waits(
        (space.path(), "commit-tree"),
        move || adding.add_to_root(WORK, &request),
        move || other.work(WORK),
    )?;

    asked?;
    assert!(matches!(added?, AdditionOutcome::Added { .. }));
    assert!(fs::read_to_string(work.join(theo))?.contains("x-vivarium-properties"));
    Ok(())
}

#[test]
fn a_root_that_is_not_turned_is_saved_while_a_version_is_being_recorded() -> Test {
    let (_space, engine, work) = tidewater()?;
    alias(&engine, "La vigía")?;
    let other = engine.clone();

    let _a_version = lock(&engine.recording);
    let saved = answered(move || {
        alias(&other, "La farera")?;
        let base = other.open_root(WORK, NORA)?.revision;
        other.describe_root(WORK, NORA, &base, "Vigila el puerto.")
    })?;

    saved?;
    assert!(fs::read_to_string(work.join(NORA))?.contains("La farera"));
    Ok(())
}
