//! Bringing in a folder shaped like a real author's: one file per episode, a guide with a status table, a
//! bible of mixed kinds, a cast file, a generated graph, an index of its own, a voice skill and a narrative
//! guide beside the folder. The fixture "legacy-serial-space" holds invented text only.

mod converting;
mod decisions;
mod following;
mod front_matter;
mod going_back;
mod plain_folders;
mod reading;
mod roots;
mod voice;

use std::collections::BTreeMap;
use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::mpsc;
use std::time::Duration;

use crate::bring_in::api::tests::migration_labels::wait_until_done;
use crate::bring_in::migration::{
    self, BibleKind, FileDecision, GroupDecision, GroupKind, PlanKind,
};
use crate::engine::{Engine, State};
use crate::library::payload::SpaceStatus;
use crate::library::space;
use crate::story::index::HealthFinding;
use crate::team::proposals::{
    MigrationGroup as Group, MigrationItem as Item, MigrationProposal as Proposal,
};
use crate::tree;
use crate::writing::payload::Follow;

pub(crate) type Test = Result<(), Box<dyn Error>>;

pub(crate) const FOLDER: &str = "faro";

pub(crate) fn copy(from: &Path, to: &Path) -> Test {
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

pub(crate) fn git(space: &Path, args: &[&str]) -> Result<String, Box<dyn Error>> {
    let out = Command::new("git")
        .args([
            "-c",
            "user.name=Test",
            "-c",
            "user.email=test@example.invalid",
        ])
        .args(args)
        .current_dir(space)
        .output()?;
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

/// One file of the space: its path inside it and its bytes.
fn file_of(root: &Path, path: &Path) -> Result<(String, Vec<u8>), Box<dyn Error>> {
    Ok((
        path.strip_prefix(root)?.to_string_lossy().into_owned(),
        fs::read(path)?,
    ))
}

/// What a folder holds, without git's and Vivarium's own folders: its files and its folders.
fn entries(folder: &Path) -> Result<(Vec<PathBuf>, Vec<PathBuf>), Box<dyn Error>> {
    let (mut files, mut folders) = (Vec::new(), Vec::new());
    for entry in fs::read_dir(folder)? {
        let entry = entry?;
        let name = entry.file_name();
        if name == ".git" || name == ".vivarium" {
            continue;
        }
        if entry.file_type()?.is_dir() {
            folders.push(entry.path());
        } else {
            files.push(entry.path());
        }
    }
    Ok((files, folders))
}

pub(crate) fn files(space: &Path) -> Result<BTreeMap<String, Vec<u8>>, Box<dyn Error>> {
    let mut out = BTreeMap::new();
    let mut pending = vec![space.to_path_buf()];
    while let Some(folder) = pending.pop() {
        let (found, inner) = entries(&folder)?;
        pending.extend(inner);
        for path in found {
            out.extend([file_of(space, &path)?]);
        }
    }
    // The `.gitignore` a bring-in adds to a space that had none is its own, and not part of what is compared.
    out.remove(".gitignore");
    Ok(out)
}

pub(crate) fn started() -> Result<(tempfile::TempDir, PathBuf, Engine), Box<dyn Error>> {
    let dir = tempfile::tempdir()?;
    let space = fs::canonicalize(dir.path())?;
    copy(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/legacy-serial-space"),
        &space,
    )?;
    fs::write(space.join("vivarium.yml"), "vivarium: 1\n")?;
    git(&space, &["init", "-q", "-b", "main"])?;
    git(&space, &["add", "-A"])?;
    git(&space, &["commit", "-q", "-m", "Prepared space"])?;
    let (events, _inbox) = mpsc::channel();
    let engine = Engine::start(events, || "2026-12-11T10:00:00+01:00".to_owned())?;
    engine.open_space(&space);
    Ok((dir, space, engine))
}

pub(crate) fn text(
    files: &BTreeMap<String, Vec<u8>>,
    path: &str,
) -> Result<String, Box<dyn Error>> {
    Ok(String::from_utf8(
        files.get(path).ok_or(format!("{path} is missing"))?.clone(),
    )?)
}

/// Fails when a file of the converted space lacks one of the words, or holds one it must not.
pub(crate) fn holds(
    files: &BTreeMap<String, Vec<u8>>,
    path: &str,
    has: &[&str],
    lacks: &[&str],
) -> Test {
    let text = text(files, path)?;
    for word in has {
        assert!(text.contains(word), "{path} does not say {word:?}");
    }
    for word in lacks {
        assert!(!text.contains(word), "{path} says {word:?}");
    }
    Ok(())
}

/// A fresh space, converted as the author of the folder would convert it.
fn converted_files() -> Result<BTreeMap<String, Vec<u8>>, Box<dyn Error>> {
    let (_dir, space, engine) = started()?;
    converted(&engine, &space)?;
    files(&space)
}

fn propose(engine: &Engine, space: &Path) -> Test {
    let mut state = engine.state();
    migration_start(&mut state, space, engine)?;
    let proposal = Proposal {
        group: Group::Relationships,
        source: "biblia/07-relaciones.md".to_owned(),
        items: vec![Item {
            name: "Inés y Teo".to_owned(),
            between: Some(vec!["Inés Moreno".to_owned(), "Teo Ramos".to_owned()]),
            label: Some("la barca hundida".to_owned()),
            known_by: None,
            quote: "Comparten un secreto de infancia: la barca que hundieron.".to_owned(),
            draft_from: Some("manuscrito/ep2-la-tormenta.md".to_owned()),
        }],
    };
    migration::propose(&mut state.store, space, FOLDER, &engine.kit, proposal)?;
    migration::finish_proposal(&mut state.store, space, FOLDER)?;
    Ok(())
}

fn migration_start(state: &mut State, space: &Path, engine: &Engine) -> Test {
    migration::start_proposal(&mut state.store, space, FOLDER, &engine.kit)?;
    Ok(())
}

fn accept_all(engine: &Engine) -> Test {
    engine.decide_migration_file(
        FOLDER,
        "transcripciones/t1/e01.html",
        Some(FileDecision::Archive),
    )?;
    let view = engine.migration(FOLDER)?;
    for group in &view.groups {
        engine.decide_migration_group(FOLDER, group.kind, GroupDecision::Accepted)?;
    }
    Ok(())
}

/// What the author does in the proposal for this folder: the cast's last section is left out, and the
/// relationship file of one pair is not a relationship.
fn decide(engine: &Engine) -> Test {
    engine.set_migration_kind(FOLDER, "bible:biblia/08-reparto.md#3", BibleKind::Archive)?;
    engine.set_migration_kind(
        FOLDER,
        "bible:biblia/06-ines-y-teo.md",
        BibleKind::Reference,
    )?;
    Ok(())
}

/// Proposes and decides, as the author of this folder would, without applying.
pub(crate) fn prepare(engine: &Engine, space: &Path) -> Test {
    propose(engine, space)?;
    decide(engine)?;
    engine.set_migration_title(FOLDER, "Las luces del muelle (primera edición)")?;
    engine.set_migration_published(
        FOLDER,
        "branches:manuscrito/ep1-la-llegada.md#0",
        Some("2026-11-27".to_owned()),
    )?;
    accept_all(engine)
}

/// Accepts every group, settles the dates and applies.
pub(crate) fn converted(engine: &Engine, space: &Path) -> Test {
    prepare(engine, space)?;
    engine.apply_migration(FOLDER)?;
    wait_until_done(engine, FOLDER)
}

/// Where an original of the folder is after the conversion: archived, or still where it was.
fn kept<'a>(after: &'a BTreeMap<String, Vec<u8>>, path: &str) -> Option<&'a Vec<u8>> {
    let rest = path.strip_prefix("faro/")?;
    let archived = if rest == "index.md" {
        "faro/archive/legacy-index.md".to_owned()
    } else {
        format!("faro/archive/{rest}")
    };
    after.get(&archived).or_else(|| after.get(path))
}

const EPISODE_1: &str = "faro/branches/ep1-la-llegada";

pub(crate) fn plain_folder() -> Result<(tempfile::TempDir, PathBuf, Engine), Box<dyn Error>> {
    let dir = tempfile::tempdir()?;
    let space = fs::canonicalize(dir.path())?;
    copy(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/legacy-serial-space"),
        &space,
    )?;
    let (events, _inbox) = mpsc::channel();
    let engine = Engine::start(events, || "2026-12-11T10:00:00+01:00".to_owned())?;
    engine.open_space(&space);
    Ok((dir, space, engine))
}

/// The parts of the work with that state: the id and the file of each, in reading order.
fn parts(space: &Path, engine: &Engine, published: bool) -> Vec<(String, PathBuf)> {
    let work = space.join(FOLDER);
    tree::scan(&work, &engine.kit)
        .into_iter()
        .filter(|node| node.level.id == "part" && node.published() == published)
        .map(|node| (node.id.clone(), work.join(&node.id)))
        .collect()
}

/// A version of the author's with everything the space holds, made that many seconds from now.
fn version(space: &Path, message: &str, seconds: u64) -> Test {
    let made = std::time::SystemTime::now() + Duration::from_secs(seconds);
    let at = made.duration_since(std::time::UNIX_EPOCH)?.as_secs();
    git(space, &["add", "-A"])?;
    let done = Command::new("git")
        .current_dir(space)
        .env("GIT_COMMITTER_DATE", format!("@{at} +0000"))
        .args(["-c", "user.name=Test"])
        .args(["-c", "user.email=test@example.invalid"])
        .args(["commit", "-q", "-m", message])
        .status()?;
    assert!(done.success(), "{message}");
    Ok(())
}

/// Gives a file a time that many seconds from now.
fn changed_later(file: &Path, seconds: u64) -> Test {
    fs::File::options()
        .write(true)
        .open(file)?
        .set_modified(std::time::SystemTime::now() + Duration::from_secs(seconds))?;
    Ok(())
}

/// Publishes every part of the work.
fn all_published(space: &Path, engine: &Engine) -> Test {
    for (_, file) in parts(space, engine, false) {
        let source = fs::read_to_string(&file)?;
        fs::write(&file, source.replacen("status: draft", "status: stable", 1))?;
    }
    Ok(())
}

/// Plans a branch for that day, which changes what its file says of itself and not its text.
fn plan(file: &Path, day: &str) -> Test {
    let source = fs::read_to_string(file)?;
    let planned = format!("---\nx-day: {day}\n");
    fs::write(file, source.replacen("---\n", &planned, 1))?;
    changed_later(file, 60)
}
