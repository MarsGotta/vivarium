//! A root in the old format, saved, turned to properties and read by the rest of the app, over the
//! Tidewater fixture.

use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::mpsc;

use super::Engine;
use crate::discoveries::{DiscoveryChange, Stands};
use crate::payload::{RootEdits, RootView};

type Test = Result<(), Box<dyn Error>>;

pub(super) const WORK: &str = "tidewater";
pub(super) const LETTERS: &str = "roots/secrets/letters.md";
pub(super) const NORA: &str = "roots/characters/nora-vance.md";
const IRIS: &str = "roots/characters/iris-calloway.md";
pub(super) const PART_2: &str = "branches/ep3-harvest-festival/ch-05-iris/part-2.md";

pub(super) fn copy(from: &Path, to: &Path) -> Test {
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

fn git(folder: &Path, args: &[&str]) -> Result<String, Box<dyn Error>> {
    let out = Command::new("git")
        .args([
            "-c",
            "user.name=Author",
            "-c",
            "user.email=author@example.invalid",
        ])
        .args(args)
        .current_dir(folder)
        .output()?;
    Ok(String::from_utf8(out.stdout)?)
}

pub(super) fn tidewater() -> Result<(tempfile::TempDir, Engine, PathBuf), Box<dyn Error>> {
    let space = tempfile::tempdir()?;
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures");
    copy(&fixtures.join("tidewater-space"), space.path())?;
    let work = space.path().join(WORK);
    copy(&fixtures.join("roots"), &work.join("roots"))?;
    git(space.path(), &["init", "-q", "-b", "main"])?;
    git(space.path(), &["add", "-A"])?;
    git(space.path(), &["commit", "-q", "-m", "First"])?;
    let (events, _inbox) = mpsc::channel();
    let engine = Engine::start(events, || "2026-12-11T10:00:00Z".to_owned())?;
    engine.open_space(space.path());
    engine.open_work(WORK)?;
    engine.serve_work(WORK);
    Ok((space, engine, work))
}

fn alias(engine: &Engine, id: &str, name: &str) -> Result<RootView, Box<dyn Error>> {
    let opened = engine.open_root(WORK, id)?;
    let changes = RootEdits {
        aliases: vec![name.to_owned()],
        ..RootEdits::default()
    };
    Ok(engine.save_root(WORK, id, &opened.revision, changes)?)
}

/// Takes a name off the list of a root, as its page does.
fn unalias(engine: &Engine, id: &str, name: &str) -> Result<RootView, Box<dyn Error>> {
    let opened = engine.open_root(WORK, id)?;
    let changes = RootEdits {
        dropped: Some(vec![name.to_owned()]),
        ..RootEdits::default()
    };
    Ok(engine.save_root(WORK, id, &opened.revision, changes)?)
}

fn said(view: &RootView) -> String {
    let rows: Vec<_> = view
        .fields
        .iter()
        .map(|row| (&row.field.key, &row.values, &row.records))
        .collect();
    serde_json::to_string(&rows).unwrap_or_default()
}

fn assert_kept(space: &Path) -> Test {
    let log = git(space, &["log", "--format=%s"])?;
    assert!(log.contains("Antes de convertir al formato nuevo"), "{log}");
    Ok(())
}

/// The card and who knows what read the same before and after.
fn assert_same(engine: &Engine, (now, then): (&RootView, &RootView), ledger: &str) -> Test {
    assert_eq!(said(now), said(then));
    assert_eq!(
        serde_json::to_string(&engine.knowledge_view(WORK)?)?,
        ledger
    );
    Ok(())
}

fn assert_turned(file: &str) {
    assert!(file.contains("x-vivarium-properties:"), "{file}");
    assert!(!file.contains("x-vivarium-known-by"), "{file}");
    assert!(!file.contains("x-vivarium-unknown-by"), "{file}");
}

#[test]
fn saving_a_root_turns_its_old_fields_after_keeping_a_version() -> Test {
    let (space, engine, work) = tidewater()?;
    let before = fs::read_to_string(work.join(LETTERS))?;
    let opened = engine.open_root(WORK, LETTERS)?;
    let ledger = serde_json::to_string(&engine.knowledge_view(WORK)?)?;
    // Opening writes nothing.
    assert!(fs::read_to_string(work.join(LETTERS))? == before);

    let saved = alias(&engine, LETTERS, "las hojas")?;
    let after = fs::read_to_string(work.join(LETTERS))?;
    assert_turned(&after);
    assert_same(&engine, (&saved, &opened), &ledger)?;
    assert_kept(space.path())
}

#[test]
fn e142_who_knows_is_changed_on_a_turned_root() -> Test {
    let (_space, engine, work) = tidewater()?;
    alias(&engine, LETTERS, "las hojas")?;
    engine.change_discovery(
        WORK,
        LETTERS,
        &DiscoveryChange::Stand {
            who: IRIS.to_owned(),
            state: Some(Stands::Suspects),
            part: PART_2.to_owned(),
        },
    )?;
    let after = fs::read_to_string(work.join(LETTERS))?;
    assert!(!after.contains("x-vivarium-known-by"), "{after}");
    assert!(after.contains("value: suspects"), "{after}");
    assert!(
        after.contains("who: ../characters/nora-vance.md"),
        "{after}"
    );
    Ok(())
}

#[test]
fn a_link_drawn_from_a_turned_root_is_a_connection() -> Test {
    let (_space, engine, work) = tidewater()?;
    alias(&engine, NORA, "Norita")?;
    engine.add_link(WORK, NORA, IRIS, "se evitan")?;
    let after = fs::read_to_string(work.join(NORA))?;
    assert!(after.contains("x-vivarium-connections:"), "{after}");
    assert!(after.contains("# keep this comment"), "{after}");
    let map = serde_json::to_string(&engine.work_map(WORK, None, None)?)?;
    assert!(map.contains("se evitan"), "{map}");
    Ok(())
}

/// Nora's role changes from the second part on.
const TURNED: &str = "---\ntype: Character\ntitle: Nora Vance\nx-vivarium-properties:\n  - name: Papel\n    holds: text\n    values:\n      - value: Vigila el puerto\n      - value: Lo abandona\n        since: ../../branches/ep3-harvest-festival/ch-05-iris/part-2.md\n---\n";

fn role(view: &RootView) -> Vec<String> {
    view.fields
        .iter()
        .filter(|row| row.field.key == "x-vivarium-role")
        .flat_map(|row| row.values.clone())
        .collect()
}

#[test]
fn e139_a_part_reads_the_value_that_holds_there() -> Test {
    let (_space, engine, work) = tidewater()?;
    fs::write(work.join(NORA), TURNED)?;
    let part_1 = "branches/ep3-harvest-festival/ch-05-iris/part-1.md";
    assert_eq!(
        role(&engine.root_at(WORK, NORA, part_1)?),
        ["Vigila el puerto"]
    );
    assert_eq!(role(&engine.root_at(WORK, NORA, PART_2)?), ["Lo abandona"]);
    // A branch that holds others stands for the last of them.
    let chapter = "branches/ep3-harvest-festival/ch-05-iris/branch.md";
    assert_eq!(role(&engine.root_at(WORK, NORA, chapter)?), ["Lo abandona"]);
    assert_eq!(role(&engine.open_root(WORK, NORA)?), ["Lo abandona"]);
    Ok(())
}

#[test]
fn a_change_to_another_root_leaves_the_open_one_to_be_saved() -> Test {
    let (_space, engine, _work) = tidewater()?;
    let opened = engine.open_root(WORK, NORA)?;
    let other = engine.root_properties(WORK, IRIS)?;
    let connect = crate::PropertyChange::Connect {
        with: "nora-vance.md".to_owned(),
        label: "neighbours".to_owned(),
        since: None,
    };
    engine.change_root_property(WORK, IRIS, &other.revision, &connect)?;
    let changes = RootEdits {
        aliases: vec!["The keeper".to_owned()],
        ..RootEdits::default()
    };
    engine.save_root(WORK, NORA, &opened.revision, changes)?;
    Ok(())
}

#[test]
fn an_alias_is_taken_off_one_root_and_nothing_else_changes() -> Test {
    let (_space, engine, work) = tidewater()?;
    alias(&engine, NORA, "La guardiana")?;
    let before = fs::read_to_string(work.join(NORA))?;
    alias(&engine, IRIS, "La guardiana")?;
    let other = fs::read_to_string(work.join(IRIS))?;

    let view = unalias(&engine, NORA, "La guardiana")?;
    assert_eq!(view.summary.aliases, ["Nora"]);
    let after = fs::read_to_string(work.join(NORA))?;
    assert_eq!(after, before.replace(", \"La guardiana\"", ""));
    assert_eq!(fs::read_to_string(work.join(IRIS))?, other);

    Ok(())
}

#[test]
fn the_last_alias_is_taken_off_and_put_back_and_one_she_does_not_have_changes_nothing() -> Test {
    let (_space, engine, work) = tidewater()?;
    let view = unalias(&engine, NORA, "Nora")?;
    assert!(view.summary.aliases.is_empty());
    let view = alias(&engine, NORA, "Nora")?;
    assert_eq!(view.summary.aliases, ["Nora"]);
    let same = fs::read_to_string(work.join(NORA))?;
    unalias(&engine, NORA, "Nadie")?;
    assert_eq!(fs::read_to_string(work.join(NORA))?, same);
    Ok(())
}
