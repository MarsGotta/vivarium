//! The nodes of the map the author put in place, over the Tidewater fixture.

use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::mpsc;

use crate::base::error::EngineError;
use crate::engine::Engine;

type Test = Result<(), Box<dyn Error>>;

const WORK: &str = "tidewater";
const NORA: &str = "roots/characters/nora-vance.md";
const IRIS: &str = "roots/characters/iris-calloway.md";

fn copy(from: &Path, to: &Path) -> Test {
    fs::create_dir_all(to)?;
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        let target = to.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            copy(&entry.path(), &target)?;
        } else {
            fs::copy(entry.path(), target)?;
        }
    }
    Ok(())
}

fn tidewater() -> Result<(tempfile::TempDir, Engine, PathBuf), Box<dyn Error>> {
    let space = tempfile::tempdir()?;
    copy(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/tidewater-space"),
        space.path(),
    )?;
    let work = space.path().join(WORK);
    copy(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/roots"),
        &work.join("roots"),
    )?;
    let (events, _inbox) = mpsc::channel();
    let engine = Engine::start(events, || "2026-12-20T10:00:00Z".to_owned())?;
    engine.open_space(space.path());
    engine.open_work(WORK)?;
    engine.serve_work(WORK);
    Ok((space, engine, work))
}

#[test]
fn a_node_the_author_moves_stays_and_a_second_move_replaces_the_first() -> Test {
    let (_space, engine, work) = tidewater()?;
    assert!(engine.map_pins(WORK)?.is_empty());
    let before = fs::read(work.join(NORA))?;
    let pins = engine.pin_map_node(WORK, NORA, 120.4, -30.0)?;
    assert_eq!(pins.len(), 1);
    assert_eq!(
        (pins[0].root.as_str(), pins[0].x, pins[0].y),
        (NORA, 120.0, -30.0)
    );
    engine.pin_map_node(WORK, IRIS, 5.0, 6.0)?;
    let moved = engine.pin_map_node(WORK, NORA, 300.0, 40.0)?;
    assert_eq!(moved.len(), 2);
    let nora = moved.iter().find(|pin| pin.root == NORA);
    assert_eq!(nora.map(|pin| (pin.x, pin.y)), Some((300.0, 40.0)));
    // The choice is a file of the author's under `.vivarium/`, read again as it was left.
    assert!(work.join(".vivarium/map-pins.json").is_file());
    assert_eq!(engine.map_pins(WORK)?.len(), 2);
    assert_eq!(
        fs::read(work.join(NORA))?,
        before,
        "the root's file is untouched"
    );
    Ok(())
}

#[test]
fn reorder_clears_every_pin_and_clearing_twice_is_calm() -> Test {
    let (_space, engine, _work) = tidewater()?;
    engine.clear_map_pins(WORK)?;
    engine.pin_map_node(WORK, NORA, 1.0, 2.0)?;
    engine.pin_map_node(WORK, IRIS, 3.0, 4.0)?;
    engine.clear_map_pins(WORK)?;
    assert!(engine.map_pins(WORK)?.is_empty());
    engine.clear_map_pins(WORK)?;
    Ok(())
}

#[test]
fn only_a_root_of_the_work_and_a_point_of_the_map_are_kept() -> Test {
    let (_space, engine, work) = tidewater()?;
    for id in [
        "/etc/passwd",
        "roots/../../outside.md",
        "../roots/characters/nora-vance.md",
        "branches/ep3-harvest-festival/branch.md",
        "roots/characters/nobody.md",
        "roots\\characters\\nora-vance.md",
    ] {
        assert!(
            matches!(
                engine.pin_map_node(WORK, id, 1.0, 1.0),
                Err(EngineError::Invalid(_) | EngineError::NotFound(_))
            ),
            "{id}"
        );
    }
    for point in [(f64::NAN, 0.0), (0.0, f64::INFINITY), (1.0e9, 0.0)] {
        assert!(engine.pin_map_node(WORK, NORA, point.0, point.1).is_err());
    }
    assert!(!work.join(".vivarium/map-pins.json").exists());
    Ok(())
}

#[test]
fn a_root_that_is_gone_leaves_no_pin_behind() -> Test {
    let (_space, engine, work) = tidewater()?;
    engine.pin_map_node(WORK, NORA, 1.0, 2.0)?;
    fs::remove_file(work.join(NORA))?;
    let kept = engine.pin_map_node(WORK, IRIS, 3.0, 4.0)?;
    assert_eq!(
        kept.iter().map(|pin| pin.root.as_str()).collect::<Vec<_>>(),
        [IRIS]
    );
    Ok(())
}

#[test]
fn pins_that_cannot_be_read_are_never_written_over() -> Test {
    let (_space, engine, work) = tidewater()?;
    let kept = work.join(".vivarium/map-pins.json");
    fs::create_dir_all(work.join(".vivarium"))?;
    fs::write(&kept, "{\"pins\": ")?;

    assert!(engine.map_pins(WORK)?.is_empty(), "the map still opens");
    for refused in [
        engine.pin_map_node(WORK, IRIS, 1.0, 1.0).map(|_| ()),
        engine.clear_map_pins(WORK),
    ] {
        let why = refused.err().ok_or("a refusal")?.to_string();
        assert!(why.contains(".vivarium/map-pins.json"), "{why}");
    }
    assert_eq!(fs::read_to_string(&kept)?, "{\"pins\": ");
    Ok(())
}
