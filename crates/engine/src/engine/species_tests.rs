//! The species of a tree: Libre for a new work, `species.md` written when a setting changes, and
//! the type the kits no longer offer kept where a work has it.

use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::mpsc;

use super::Engine;
use super::new_tree::{TreeDetails, TreeDraft, Zeed};
use super::properties_tests::copy;
use crate::payload::TypeInfo;
use crate::templates::{SpeciesEdit, SpeciesLevel, SpeciesView};

type Test = Result<(), Box<dyn Error>>;
type Space = (tempfile::TempDir, Engine, PathBuf);

const OLD: &str = "tidewater";

fn engine_at(space: &Path) -> Result<Engine, Box<dyn Error>> {
    let (events, _inbox) = mpsc::channel();
    let engine = Engine::start(events, || "2026-12-27T10:00:00Z".to_owned())?;
    engine.open_space(space);
    Ok(engine)
}

fn empty_space() -> Result<(tempfile::TempDir, Engine), Box<dyn Error>> {
    let space = tempfile::tempdir()?;
    fs::write(
        space.path().join("vivarium.yml"),
        "vivarium: 1\nkind: author-space\n",
    )?;
    let engine = engine_at(space.path())?;
    Ok((space, engine))
}

/// A copy of a work made before there was any `species.md`, with its eves.
fn old_work() -> Result<Space, Box<dyn Error>> {
    let space = tempfile::tempdir()?;
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/mobile-space");
    copy(&fixtures, space.path())?;
    let marker = space.path().join("vivarium.yml");
    if !marker.exists() {
        fs::write(marker, "vivarium: 1\nkind: author-space\n")?;
    }
    let engine = engine_at(space.path())?;
    engine.open_work(OLD)?;
    engine.serve_work(OLD);
    let work = space.path().join(OLD);
    Ok((space, engine, work))
}

fn level(singular: &str, plural: &str) -> SpeciesLevel {
    SpeciesLevel {
        id: String::new(),
        singular: singular.to_owned(),
        plural: plural.to_owned(),
        gender: "masculine".to_owned(),
        numbered: true,
    }
}

fn create(
    engine: &Engine,
    kit: &str,
    form: &str,
    levels: Option<Vec<SpeciesLevel>>,
) -> Result<(), Box<dyn Error>> {
    let draft = TreeDraft {
        id: "draft".to_owned(),
        details: TreeDetails {
            name: "Manual".to_owned(),
            kit_id: kit.to_owned(),
            form: form.to_owned(),
            levels,
        },
        zeed: Zeed {
            premise: "Cómo se hace el pan.".to_owned(),
            central_problem: String::new(),
            intention: String::new(),
        },
        turns: Vec::new(),
        authored: Vec::new(),
        roots: Vec::new(),
    };
    engine.create_tree(&draft)?;
    Ok(())
}

fn offered(engine: &Engine, work: &str) -> Result<Vec<String>, Box<dyn Error>> {
    let types = engine.open_work(work)?.types;
    Ok(types.into_iter().map(|kind| kind.id).collect())
}

#[test]
fn e149_a_free_tree_is_divided_as_its_author_says_and_has_no_calendar() -> Test {
    let (space, engine) = empty_space()?;
    let blocks = vec![level("Bloque", "Bloques"), level("Tema", "Temas")];
    create(&engine, "free", "together", Some(blocks))?;
    let species = fs::read_to_string(space.path().join("manual/species.md"))?;
    assert!(species.contains("x-vivarium-species: free"), "{species}");
    assert_eq!(offered(&engine, "manual")?, ["n1", "n2"]);
    let view = engine.species("manual")?;
    assert_eq!(view.outline_name, "Índice");
    assert_eq!(view.released, "together");
    assert_eq!(view.zeed[0], "De qué va");
    let work = engine.open_work("manual")?;
    assert!(!work.story_time);
    Ok(())
}

#[test]
fn e149_a_free_tree_with_loose_texts_has_one_type() -> Test {
    let (_space, engine) = empty_space()?;
    create(&engine, "free", "installments", None)?;
    assert_eq!(offered(&engine, "manual")?, ["texto"]);
    assert_eq!(engine.species("manual")?.released, "installments");
    Ok(())
}

#[test]
fn e150_two_levels_cannot_share_a_name() -> Test {
    let (space, engine) = empty_space()?;
    let twice = vec![level("Lección", "Lecciones"), level("lección", "Lecciones")];
    assert!(create(&engine, "free", "together", Some(twice)).is_err());
    assert!(!space.path().join("manual").exists());
    Ok(())
}

#[test]
fn the_eve_leaves_a_new_work_and_stays_in_one_that_has_it() -> Test {
    let (_space, engine) = empty_space()?;
    create(&engine, "long-form-narrative", "serial", None)?;
    assert!(!offered(&engine, "manual")?.contains(&"eve".to_owned()));
    let levels = engine.species("manual")?.levels;
    assert!(levels.iter().all(|level| level.id != "eve"));

    let (_old, engine, work) = old_work()?;
    assert!(offered(&engine, OLD)?.contains(&"eve".to_owned()));
    assert!(!work.join("species.md").exists(), "reading writes nothing");
    Ok(())
}

/// Every branch of the old work with its label, in the order of the tree.
fn order(engine: &Engine) -> Result<Vec<(String, String)>, Box<dyn Error>> {
    let nodes = engine.open_work(OLD)?.nodes;
    Ok(nodes
        .into_iter()
        .map(|node| (node.id, node.label))
        .collect())
}

fn assert_moved(view: &SpeciesView, outline: &str) {
    assert!(view.own && view.levels.iter().any(|level| level.id == "eve"));
    assert_eq!(view.outline_name, outline);
    assert_eq!(view.released, "installments");
    assert_eq!(view.dash, "list");
}

#[test]
fn a_setting_writes_species_md_and_the_eves_keep_their_place() -> Test {
    let (_space, engine, work) = old_work()?;
    let before = order(&engine)?;
    let types = offered(&engine, OLD)?;
    let outline = engine.outline_naming(OLD)?.ok_or("no outline")?.name;
    let edit = SpeciesEdit {
        dash: Some("list".to_owned()),
        ..SpeciesEdit::default()
    };
    assert_moved(&engine.set_species(OLD, &edit)?, &outline);
    assert!(work.join("species.md").exists());
    assert_eq!(order(&engine)?, before);
    assert_eq!(offered(&engine, OLD)?, types);
    Ok(())
}

#[test]
fn the_version_kept_before_changing_species_says_so() -> Test {
    let (space, engine, _work) = old_work()?;
    let git = |args: &[&str]| -> Result<String, Box<dyn Error>> {
        let out = std::process::Command::new("git")
            .args(["-c", "user.name=A", "-c", "user.email=a@example.test", "-C"])
            .arg(space.path())
            .args(args)
            .output()?;
        Ok(String::from_utf8(out.stdout)?)
    };
    git(&["init", "-q", "-b", "main"])?;
    git(&["add", "-A"])?;
    git(&["commit", "-q", "-m", "First"])?;
    let edit = SpeciesEdit {
        species: Some("free".to_owned()),
        ..SpeciesEdit::default()
    };
    engine.set_species(OLD, &edit)?;
    let log = git(&["log", "--all", "--format=%s"])?;
    // Everything was committed already, and still there is exactly one.
    let named = log.matches("Antes de cambiar de especie").count();
    assert_eq!(named, 1, "{log}");
    assert!(!log.contains("Antes de cambiar las plantillas"), "{log}");
    Ok(())
}

/// The level of the parts, renamed in the tree's settings.
fn rename_parts(engine: &Engine) -> Test {
    let mut levels = engine.species(OLD)?.levels;
    for level in levels.iter_mut().filter(|level| level.id == "part") {
        "Trozo".clone_into(&mut level.singular);
        "Trozos".clone_into(&mut level.plural);
    }
    let edit = SpeciesEdit {
        levels: Some(levels),
        ..SpeciesEdit::default()
    };
    engine.set_species(OLD, &edit)?;
    Ok(())
}

fn part_type(engine: &Engine) -> Result<TypeInfo, Box<dyn Error>> {
    let types = engine.open_work(OLD)?.types;
    Ok(types
        .into_iter()
        .find(|kind| kind.id == "part")
        .ok_or("no part")?)
}

#[test]
fn a_renamed_level_reaches_the_types_and_a_saved_type_reaches_the_level() -> Test {
    let (_space, engine, _work) = old_work()?;
    rename_parts(&engine)?;
    let part = part_type(&engine)?;
    assert_eq!(
        (part.label.as_str(), part.noun.as_str()),
        ("Trozo", "trozo")
    );
    let again = TypeInfo {
        label: "Pieza".to_owned(),
        noun: "pieza".to_owned(),
        plural: "piezas".to_owned(),
        ..part
    };
    engine.save_work_type(OLD, &again)?;
    let levels = engine.species(OLD)?.levels;
    let part = levels.iter().find(|level| level.id == "part");
    assert_eq!(part.ok_or("no part")?.singular, "Pieza");
    Ok(())
}

#[test]
fn libre_offers_only_the_blank_root() -> Test {
    let (_space, engine) = empty_space()?;
    create(&engine, "free", "together", None)?;
    // No template is listed beside «En blanco», and it is all «+» and «Añadir a una raíz» offer.
    assert!(engine.templates("manual")?.is_empty());
    let types = engine.list_roots("manual")?.types;
    let offered: Vec<_> = types
        .iter()
        .filter(|kind| !kind.unlisted)
        .map(|kind| kind.label.as_str())
        .collect();
    assert_eq!(offered, ["En blanco"]);
    // The relationships drawn on the Map keep their kind.
    assert!(types.iter().any(|kind| kind.id == "Relationship"));
    Ok(())
}

/// What `species.md` says a fact is firm at, beside how it says the work comes out.
fn said(work: &Path) -> Result<(String, String), Box<dyn Error>> {
    let source = fs::read_to_string(work.join("species.md"))?;
    let word = |key: &str| {
        let line = source.lines().find_map(|line| line.strip_prefix(key));
        line.map(|word| word.trim().trim_matches('"').to_owned())
    };
    Ok((
        word("x-vivarium-released:").ok_or("no release")?,
        word("x-vivarium-firm-at:").ok_or("no firm-at")?,
    ))
}

fn agree(work: &Path, released: &str, firm_at: &str) -> Test {
    assert_eq!(said(work)?, (released.to_owned(), firm_at.to_owned()));
    Ok(())
}

#[test]
fn firm_at_says_what_how_it_comes_out_says() -> Test {
    let (space, engine) = empty_space()?;
    create(&engine, "free", "installments", None)?;
    let work = space.path().join("manual");
    agree(&work, "installments", "publish")?;
    let released = |released: &str| SpeciesEdit {
        released: Some(released.to_owned()),
        ..SpeciesEdit::default()
    };
    engine.set_species("manual", &released("together"))?;
    agree(&work, "together", "approve")?;
    engine.set_species("manual", &released("installments"))?;
    agree(&work, "installments", "publish")?;
    let poetry = SpeciesEdit {
        species: Some("poetry".to_owned()),
        ..SpeciesEdit::default()
    };
    assert_eq!(engine.set_species("manual", &poetry)?.firm_at, "publish");
    agree(&work, "installments", "publish")
}

#[test]
fn an_old_work_says_a_firm_at_that_agrees_once_its_species_is_written() -> Test {
    let (_space, engine, work) = old_work()?;
    assert_eq!(engine.species(OLD)?.firm_at, "publish");
    let edit = SpeciesEdit {
        dash: Some("list".to_owned()),
        ..SpeciesEdit::default()
    };
    engine.set_species(OLD, &edit)?;
    agree(&work, "installments", "publish")
}

#[test]
fn a_file_that_says_both_ways_is_read_by_how_it_comes_out_and_left_alone() -> Test {
    let (space, engine) = empty_space()?;
    create(&engine, "free", "together", None)?;
    let file = space.path().join("manual/species.md");
    let against = fs::read_to_string(&file)?.replace("approve", "publish");
    fs::write(&file, &against)?;
    assert_eq!(engine.species("manual")?.firm_at, "approve");
    let firm = engine.open_work("manual")?.firm_statuses;
    assert_eq!(firm.len(), 3, "approved, scheduled and published");
    assert_eq!(fs::read_to_string(&file)?, against);
    Ok(())
}
