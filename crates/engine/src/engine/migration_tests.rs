//! Bringing in the folder of the fixture "legacy-tidewater-space": what the conversion makes, what it
//! archives and what it leaves alone, driven through the engine with the proposal the agent would make.

use std::collections::BTreeMap;
use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::mpsc;
use std::time::{Duration, Instant};

use super::Engine;
use crate::ai::migration::{Group, Item, KnownBy, Proposal};
use crate::migration::{self, GroupDecision, GroupKind, MigrationStage};

type Test = Result<(), Box<dyn Error>>;

const FOLDER: &str = "tidewater";
const PART_2: &str = "tidewater/manuscript/ep3-fiesta-de-la-cosecha/cap-05-iris/parte-2.md";

fn fixture() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/legacy-tidewater-space")
}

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

fn git(space: &Path, args: &[&str]) -> Result<String, Box<dyn Error>> {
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

fn skipped(name: &std::ffi::OsStr) -> bool {
    name == ".git" || name == ".vivarium"
}

fn relative(root: &Path, path: &Path) -> Result<String, Box<dyn Error>> {
    Ok(path.strip_prefix(root)?.to_string_lossy().into_owned())
}

fn files(space: &Path) -> Result<BTreeMap<String, Vec<u8>>, Box<dyn Error>> {
    fn walk(root: &Path, dir: &Path, out: &mut BTreeMap<String, Vec<u8>>) -> Test {
        for entry in fs::read_dir(dir)? {
            let entry = entry?;
            if skipped(&entry.file_name()) {
                continue;
            }
            if entry.file_type()?.is_dir() {
                walk(root, &entry.path(), out)?;
            } else {
                out.insert(relative(root, &entry.path())?, fs::read(entry.path())?);
            }
        }
        Ok(())
    }
    let mut out = BTreeMap::new();
    walk(space, space, &mut out)?;
    Ok(out)
}

fn item(name: &str, quote: &str) -> Item {
    Item {
        name: name.to_owned(),
        between: None,
        label: None,
        known_by: None,
        quote: quote.to_owned(),
        draft_from: None,
    }
}

fn started() -> Result<(tempfile::TempDir, PathBuf, Engine), Box<dyn Error>> {
    let dir = tempfile::tempdir()?;
    let space = fs::canonicalize(dir.path())?;
    copy(&fixture(), &space)?;
    git(&space, &["init", "-q", "-b", "main"])?;
    git(&space, &["add", "-A"])?;
    git(&space, &["commit", "-q", "-m", "Prepared space"])?;
    let (events, _inbox) = mpsc::channel();
    let engine = Engine::start(events, || "2026-12-11T10:00:00+01:00".to_owned())?;
    engine.open_space(&space);
    Ok((dir, space, engine))
}

fn propose(engine: &Engine, space: &Path) -> Test {
    let mut state = super::lock(&engine.state);
    let relationships = Proposal {
        group: Group::Relationships,
        source: "bible/09-relationships.md".to_owned(),
        items: vec![
            Item {
                between: Some(vec!["Nora Vance".to_owned(), "Iris Calloway".to_owned()]),
                label: Some("la marea entre ellas".to_owned()),
                ..item(
                    "Nora e Iris",
                    "Comparten un barco desde los quince y nunca han hablado de quién lo paga.",
                )
            },
            Item {
                between: Some(vec!["Theo".to_owned(), "Nora Vance".to_owned()]),
                label: Some("tregua".to_owned()),
                draft_from: Some(
                    "manuscript/ep3-fiesta-de-la-cosecha/cap-05-iris/parte-2.md".to_owned(),
                ),
                ..item("Theo y Nora, después", "Theo y Nora hacen las paces.")
            },
        ],
    };
    let secrets = Proposal {
        group: Group::Secrets,
        source: "bible/11-secrets.md".to_owned(),
        items: vec![Item {
            known_by: Some(vec![KnownBy {
                who: "Nora Vance".to_owned(),
                since: Some("always".to_owned()),
            }]),
            ..item(
                "Las cartas",
                "Nora guarda las cartas que Iris nunca recibió.",
            )
        }],
    };
    migration::start_proposal(&mut state.store, space, FOLDER)?;
    migration::propose(&mut state.store, space, FOLDER, relationships)?;
    migration::propose(&mut state.store, space, FOLDER, secrets)?;
    migration::finish_proposal(&mut state.store, space, FOLDER)?;
    Ok(())
}

fn accept_all(engine: &Engine) -> Test {
    for kind in [
        GroupKind::Characters,
        GroupKind::Relationships,
        GroupKind::Secrets,
        GroupKind::Branches,
    ] {
        engine.decide_migration_group(FOLDER, kind, GroupDecision::Accepted)?;
    }
    Ok(())
}

fn wait_for(engine: &Engine, stage: MigrationStage) -> Test {
    let deadline = Instant::now() + Duration::from_secs(20);
    while engine.migration(FOLDER)?.stage != stage {
        assert!(
            Instant::now() < deadline,
            "the migration never reached {stage:?}"
        );
        std::thread::sleep(Duration::from_millis(50));
    }
    // The thread that converted ends a moment after the stage says done.
    std::thread::sleep(Duration::from_millis(300));
    Ok(())
}

#[test]
fn the_folder_is_listed_and_read_without_writing_anything() -> Test {
    let (_dir, space, engine) = started()?;
    let before = files(&space)?;
    let offers = engine.migration_offers();
    assert_eq!(offers.len(), 1);
    assert_eq!(offers[0].folder, FOLDER);
    let view = engine.migration(FOLDER)?;
    assert_eq!(
        (
            view.inventory.bible,
            view.inventory.manuscript,
            view.inventory.tone_and_skills
        ),
        (5, 3, 2)
    );
    assert_eq!(
        view.inventory.unrecognized,
        ["bible/13-chronology.docx", "notes-loose.md"]
    );
    assert!(
        view.plan
            .iter()
            .any(|row| row.from == "bible/04-nora-vance.md"
                && row.to == "Nora Vance"
                && row.detail == "Raíz · Personaje")
    );
    assert!(!space.join(".vivarium").exists());
    assert_eq!(files(&space)?, before);
    Ok(())
}

/// Proposes, accepts every group, applies and waits until the conversion ends.
fn converted(engine: &Engine, space: &Path) -> Test {
    propose(engine, space)?;
    accept_all(engine)?;
    engine.apply_migration(FOLDER)?;
    wait_for(engine, MigrationStage::Done)
}

/// The draft fact stays a draft, the report counts what was made and the history holds the version from before.
fn assert_draft_and_report(
    engine: &Engine,
    space: &Path,
    after: &BTreeMap<String, Vec<u8>>,
) -> Test {
    let draft =
        String::from_utf8(after["tidewater/roots/relationships/theo-y-nora-despues.md"].clone())?;
    assert!(draft.contains("status: draft\n"));
    assert!(draft.contains("branches/ep3-fiesta-de-la-cosecha/ch-05-iris/part-2.md"));
    let report = engine.migration(FOLDER)?.report.ok_or("no report")?;
    assert_eq!((report.roots, report.branches, report.drafts), (6, 7, 1));
    assert!(git(space, &["log", "--format=%s"])?.contains("Antes de traer «Tidewater»"));
    let status = git(space, &["status", "--porcelain", "--", ".", ":!.vivarium"])?;
    assert_eq!(status.trim(), "");
    Ok(())
}

fn assert_originals_kept(before: &BTreeMap<String, Vec<u8>>, after: &BTreeMap<String, Vec<u8>>) {
    for (path, bytes) in before {
        let outside = ["redes/", "marca/"].iter().any(|dir| path.starts_with(dir));
        if outside || path == "vivarium.yml" {
            assert_eq!(after.get(path), Some(bytes), "{path} was touched");
        } else if let Some(rest) = path.strip_prefix("tidewater/") {
            let kept = after.get(&format!("tidewater/archive/{rest}"));
            assert_eq!(kept, Some(bytes), "{path} is not archived as it was");
        }
    }
}

fn assert_made(after: &BTreeMap<String, Vec<u8>>) {
    for made in [
        "tidewater/index.md",
        "tidewater/tone.md",
        "tidewater/roots/characters/nora-vance.md",
        "tidewater/roots/relationships/nora-e-iris.md",
        "tidewater/roots/secrets/las-cartas.md",
        "tidewater/branches/ep3-fiesta-de-la-cosecha/ch-05-iris/part-2.md",
        "tidewater/archive/index.md",
        "skills/oficio-narrativo/SKILL.md",
    ] {
        assert!(after.contains_key(made), "{made} is missing");
    }
}

#[test]
fn the_conversion_archives_every_original_byte_for_byte_and_leaves_what_is_not_the_tree() -> Test {
    let (_dir, space, engine) = started()?;
    let before = files(&space)?;
    converted(&engine, &space)?;
    let after = files(&space)?;
    assert_originals_kept(&before, &after);
    assert_made(&after);
    assert_draft_and_report(&engine, &space, &after)
}

#[test]
fn going_back_restores_every_file_as_it_was() -> Test {
    let (_dir, space, engine) = started()?;
    let before = files(&space)?;
    propose(&engine, &space)?;
    accept_all(&engine)?;
    engine.apply_migration(FOLDER)?;
    wait_for(&engine, MigrationStage::Done)?;
    engine.undo_migration(FOLDER)?;
    assert_eq!(files(&space)?, before);
    assert_eq!(git(&space, &["status", "--porcelain"])?.trim(), "");
    assert!(
        !PathBuf::from(&space)
            .join(PART_2.replace("tidewater/", "tidewater/archive/"))
            .exists()
    );
    Ok(())
}

/// Files that must never enter a version: a private key, a hidden folder, an ignored secret, a file outside the tree.
fn plant_what_must_stay_out(space: &Path) -> Test {
    fs::write(space.join(".gitignore"), "claves.env\n")?;
    git(space, &["add", ".gitignore"])?;
    git(space, &["commit", "-q", "-m", "Ignore"])?;
    fs::create_dir_all(space.join(".ssh"))?;
    fs::write(space.join(".ssh/id_ed25519"), "private")?;
    fs::create_dir_all(space.join("tidewater/.claude"))?;
    fs::write(space.join("tidewater/.claude/settings.json"), "{}")?;
    fs::write(space.join("tidewater/claves.env"), "TOKEN=1")?;
    fs::write(space.join("secreto-del-espacio.txt"), "outside the tree")?;
    Ok(())
}

#[test]
fn a_secret_and_a_dot_folder_never_enter_the_version_from_before() -> Test {
    let (_dir, space, engine) = started()?;
    plant_what_must_stay_out(&space)?;
    converted(&engine, &space)?;
    let id = git(&space, &["log", "--format=%H %s", "--grep=Antes de traer"])?;
    let id = id.split_whitespace().next().ok_or("no version")?.to_owned();
    let tree = git(&space, &["ls-tree", "-r", "--name-only", &id])?;
    assert!(tree.contains("tidewater/bible/04-nora-vance.md"));
    let leaked: Vec<&str> = [".ssh", ".claude", "claves.env", "secreto-del-espacio"]
        .into_iter()
        .filter(|secret| tree.contains(secret))
        .collect();
    assert!(leaked.is_empty(), "{leaked:?} entered the version:\n{tree}");
    Ok(())
}

/// A finished conversion made to look unfinished, with paths that lead out of the space.
fn tamper_with_paths(path: &Path, outside: &Path) -> Test {
    let mut journal: serde_json::Value = serde_json::from_slice(&fs::read(path)?)?;
    let applying = &mut journal["applying"];
    applying["finished"] = false.into();
    applying["next"] = 0.into();
    applying["units"][0]["moves"] = serde_json::json!(["../vivarium-outside-sentinel.md"]);
    applying["units"][1]["writes"][0]["target"] = "../vivarium-outside-new.md".into();
    applying["units"][2]["moves"] = serde_json::json!([outside.to_string_lossy()]);
    applying["beforeFiles"] = serde_json::json!(["../vivarium-outside-sentinel.md"]);
    fs::write(path, serde_json::to_vec(&journal)?)?;
    Ok(())
}

#[test]
fn a_tampered_journal_touches_nothing_outside_the_folder() -> Test {
    let (dir, space, engine) = started()?;
    let outside = dir.path().join("../vivarium-outside-sentinel.md");
    fs::write(&outside, "keep me")?;
    converted(&engine, &space)?;
    tamper_with_paths(&space.join(".vivarium/migration/tidewater.json"), &outside)?;
    assert_eq!(
        engine.apply_migration(FOLDER)?,
        Some(crate::migration::MigrationProblem::Failed)
    );
    assert!(engine.undo_migration(FOLDER).is_err());
    assert_eq!(fs::read_to_string(&outside)?, "keep me");
    assert!(!dir.path().join("../vivarium-outside-new.md").exists());
    fs::remove_file(&outside)?;
    Ok(())
}

/// Writes the journal with another version from before and another list of the files it held.
fn forge(path: &Path, original: &[u8], version: &str, before_files: &[&str]) -> Test {
    let mut journal: serde_json::Value = serde_json::from_slice(original)?;
    journal["applying"]["version"] = version.into();
    journal["applying"]["beforeFiles"] = serde_json::json!(before_files);
    fs::write(path, serde_json::to_vec(&journal)?)?;
    Ok(())
}

/// The undo is refused when the journal names this version from before and these files.
fn refuses_undo(engine: &Engine, journal: (&Path, &[u8]), version: &str, listed: &[&str]) -> Test {
    forge(journal.0, journal.1, version, listed)?;
    assert!(engine.undo_migration(FOLDER).is_err());
    Ok(())
}

/// A finished conversion, with its journal as it was and every file of the space as it is.
fn finished_with_journal() -> Result<Finished, Box<dyn Error>> {
    let (dir, space, engine) = started()?;
    converted(&engine, &space)?;
    let path = space.join(".vivarium/migration/tidewater.json");
    let original = fs::read(&path)?;
    let after = files(&space)?;
    Ok(Finished {
        _dir: dir,
        space,
        engine,
        path,
        original,
        after,
    })
}

struct Finished {
    _dir: tempfile::TempDir,
    space: PathBuf,
    engine: Engine,
    path: PathBuf,
    original: Vec<u8>,
    after: BTreeMap<String, Vec<u8>>,
}

#[test]
fn undo_refuses_a_version_vivarium_did_not_make_for_this_migration() -> Test {
    let done = finished_with_journal()?;
    // A version of the space's own history, with a file outside the folder in the journal's list.
    let head = git(&done.space, &["rev-parse", "HEAD~1"])?
        .trim()
        .to_owned();
    let listed = ["redes/calendario.md", "tidewater/tone.md"];
    refuses_undo(&done.engine, (&done.path, &done.original), &head, &listed)?;
    assert_eq!(files(&done.space)?, done.after);
    Ok(())
}

#[test]
fn undo_refuses_a_version_that_does_not_exist_and_a_path_that_leaves_the_space() -> Test {
    let done = finished_with_journal()?;
    let sentinel = done._dir.path().join("../vivarium-undo-sentinel.md");
    fs::write(&sentinel, "keep me")?;
    let missing = "0123456789abcdef0123456789abcdef01234567";
    let listed = ["../vivarium-undo-sentinel.md"];
    refuses_undo(&done.engine, (&done.path, &done.original), missing, &listed)?;
    assert_eq!(fs::read_to_string(&sentinel)?, "keep me");
    assert_eq!(files(&done.space)?, done.after);
    fs::remove_file(&sentinel)?;
    Ok(())
}

/// A file git ignores and a file nobody can read, both inside the folder.
fn plant_what_cannot_be_put_back(space: &Path) -> Test {
    use std::os::unix::fs::PermissionsExt;
    fs::write(space.join(".gitignore"), "claves.env\n")?;
    git(space, &["add", ".gitignore"])?;
    git(space, &["commit", "-q", "-m", "Ignore"])?;
    fs::write(space.join("tidewater/claves.env"), "TOKEN=1")?;
    let sealed = space.join("tidewater/notas-selladas.md");
    fs::write(&sealed, "# Selladas\n")?;
    fs::set_permissions(&sealed, fs::Permissions::from_mode(0o000))?;
    Ok(())
}

fn assert_left_in_place(engine: &Engine, space: &Path) -> Test {
    assert_eq!(
        fs::read(space.join("tidewater/claves.env"))?,
        b"TOKEN=1".to_vec()
    );
    assert!(!space.join("tidewater/archive/claves.env").exists());
    assert!(!space.join("tidewater/archive/notas-selladas.md").exists());
    let report = engine.migration(FOLDER)?.report.ok_or("no report")?;
    for path in ["claves.env", "notas-selladas.md"] {
        let listed = report
            .by_hand
            .iter()
            .any(|file| file.path == path && file.reason == crate::migration::HandReason::Left);
        assert!(listed, "{path} is not listed as left as it was");
    }
    Ok(())
}

fn migrate_and_undo_with_planted_files(engine: &Engine, space: &Path) -> Test {
    use std::os::unix::fs::PermissionsExt;
    converted(engine, space)?;
    assert_left_in_place(engine, space)?;
    engine.undo_migration(FOLDER)?;
    let sealed = space.join("tidewater/notas-selladas.md");
    fs::set_permissions(&sealed, fs::Permissions::from_mode(0o644))?;
    assert_eq!(fs::read(&sealed)?, b"# Selladas\n".to_vec());
    assert_eq!(
        fs::read(space.join("tidewater/claves.env"))?,
        b"TOKEN=1".to_vec()
    );
    Ok(())
}

#[test]
fn a_file_that_cannot_be_put_back_is_never_moved() -> Test {
    use std::os::unix::fs::PermissionsExt;
    let (_dir, space, engine) = started()?;
    plant_what_cannot_be_put_back(&space)?;
    let result = migrate_and_undo_with_planted_files(&engine, &space);
    let sealed = space.join("tidewater/notas-selladas.md");
    let _ = fs::set_permissions(&sealed, fs::Permissions::from_mode(0o644));
    result
}

#[test]
fn the_version_from_before_holds_only_the_folder_and_undo_leaves_the_space_skills_alone() -> Test {
    let (_dir, space, engine) = started()?;
    fs::create_dir_all(space.join("skills/otra"))?;
    fs::write(space.join("skills/otra/SKILL.md"), "mine")?;
    converted(&engine, &space)?;
    let held = crate::migration::load(&space, FOLDER)?
        .applying
        .ok_or("no journal")?
        .before_files;
    assert!(!held.is_empty());
    assert!(
        held.iter().all(|path| path.starts_with("tidewater/")),
        "{held:?}"
    );
    engine.undo_migration(FOLDER)?;
    assert_eq!(
        fs::read(space.join("skills/otra/SKILL.md"))?,
        b"mine".to_vec()
    );
    assert!(!space.join("skills/oficio-narrativo").exists());
    Ok(())
}

#[test]
fn undo_leaves_a_file_the_author_edited_after_the_conversion() -> Test {
    let (_dir, space, engine) = started()?;
    let before = files(&space)?;
    converted(&engine, &space)?;
    let tone = space.join("tidewater/tone.md");
    fs::write(&tone, "El tono, como lo dejé yo.\n")?;
    let kept = engine.undo_migration(FOLDER)?;
    assert_eq!(kept, ["tidewater/tone.md"]);
    assert_eq!(fs::read_to_string(&tone)?, "El tono, como lo dejé yo.\n");
    let mut after = files(&space)?;
    after.insert(
        "tidewater/tone.md".to_owned(),
        before["tidewater/tone.md"].clone(),
    );
    assert_eq!(after, before);
    Ok(())
}
