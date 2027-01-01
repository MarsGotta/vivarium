//! Saving on the phone: the same save as the desktop's, with versions kept as files and no process started.

use std::collections::BTreeMap;
use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::mpsc;
use std::time::Duration;

use crate::base::error::EngineError;
use crate::engine::{Engine, EngineEvent};
use crate::store::payload::NamedOutcome;
use crate::store::{self, Moment, Outcome, SavedFile};
use crate::text::payload::{Block, BlockEdit, Run};
use crate::tree::draft::{RootDecision, TreeDraft};
use crate::writing::event::WritingEvent;
use crate::writing::payload::SaveReceipt;

type Test = Result<(), Box<dyn Error>>;

const PART: &str = "branches/part-1.md";
const FIRST: &str = "---\ntype: Branch\nx-vivarium-level: part\ntitle: Parte (I)\n---\n\nPrimera frase, con tilde: así.\n\nSegunda frase.\n\n  Tercera, con espacios al inicio.\n";

fn write_space(root: &Path) -> Test {
    for (relative, text) in [
        ("vivarium.yml", "vivarium: 1\nkind: author-space\n"),
        (
            "work/index.md",
            "---\nokf_version: \"0.3\"\ntitle: Mareas\n---\n",
        ),
        ("work/branches/part-1.md", FIRST),
    ] {
        let file = root.join(relative);
        fs::create_dir_all(file.parent().ok_or("no folder")?)?;
        fs::write(file, text)?;
    }
    Ok(())
}

struct Phone {
    engine: Engine,
    events: mpsc::Receiver<EngineEvent>,
    root: tempfile::TempDir,
}

impl Phone {
    fn open() -> Result<Self, Box<dyn Error>> {
        let root = tempfile::tempdir()?;
        write_space(root.path())?;
        Self::on(root)
    }

    fn on(root: tempfile::TempDir) -> Result<Self, Box<dyn Error>> {
        let (sender, events) = mpsc::channel();
        let engine = Engine::start_on_phone(sender, || "2026-12-20T10:00:00Z".to_owned())?;
        engine.open_space(root.path());
        Ok(Phone {
            engine,
            events,
            root,
        })
    }

    fn part(&self) -> PathBuf {
        self.root.path().join("work").join(PART)
    }

    fn snapshots(&self) -> Vec<PathBuf> {
        let mut found: Vec<PathBuf> =
            fs::read_dir(self.root.path().join(".vivarium/phone/versions"))
                .map(|entries| entries.filter_map(|e| e.ok().map(|e| e.path())).collect())
                .unwrap_or_default();
        found.sort();
        found
    }

    fn manifest(&self, snapshot: &Path) -> Result<serde_json::Value, Box<dyn Error>> {
        Ok(serde_json::from_slice(&fs::read(
            snapshot.join("manifest.json"),
        )?)?)
    }

    /// Replaces the text of the first paragraph, every other block as the editor left it.
    fn type_first(&self, text: &str) -> Result<SaveReceipt, Box<dyn Error>> {
        let shown = self.engine.open_branch("work", PART)?;
        let mut edits: Vec<BlockEdit> = shown
            .blocks
            .into_iter()
            .map(Block::unchanged_edit)
            .collect();
        edits[0] = BlockEdit::Paragraph {
            id: Some("b0".to_owned()),
            runs: vec![Run {
                text: text.to_owned(),
                bold: false,
                italic: false,
                ..Default::default()
            }],
        };
        Ok(self
            .engine
            .save_branch("work", PART, edits, &shown.revision, false, None)?)
    }
}

#[test]
fn a_save_changes_only_the_edited_paragraph_and_keeps_every_other_byte() -> Test {
    let phone = Phone::open()?;
    let receipt = phone.type_first("Primera frase, cambiada.")?;
    let saved = fs::read(phone.part())?;
    let expected = FIRST.replace("Primera frase, con tilde: así.", "Primera frase, cambiada.");
    assert_eq!(saved, expected.as_bytes());
    assert_eq!(receipt.revision, store::hash(&saved));
    // The phone's save leaves nothing beside the file.
    let names: Vec<_> = fs::read_dir(phone.part().parent().ok_or("no folder")?)?
        .filter_map(|e| e.ok().map(|e| e.file_name()))
        .collect();
    assert_eq!(names.len(), 1, "{names:?}");
    Ok(())
}

#[test]
fn a_file_changed_on_disk_is_not_overwritten_and_is_reported() -> Test {
    let phone = Phone::open()?;
    let shown = phone.engine.open_branch("work", PART)?;
    let theirs = format!("{FIRST}\nAlguien más escribió aquí.\n");
    fs::write(phone.part(), &theirs)?;
    let mut edits: Vec<BlockEdit> = shown
        .blocks
        .into_iter()
        .map(Block::unchanged_edit)
        .collect();
    edits[1] = BlockEdit::Paragraph {
        id: Some("b1".to_owned()),
        runs: vec![Run {
            text: "Mi frase.".to_owned(),
            bold: false,
            italic: false,
            ..Default::default()
        }],
    };
    let refused = phone
        .engine
        .save_branch("work", PART, edits, &shown.revision, false, None);
    assert!(matches!(refused, Err(EngineError::ExternalEditConflict)));
    assert_eq!(fs::read_to_string(phone.part())?, theirs);
    // The engine's watcher tells the screen too.
    let told = phone.events.iter().take_while({
        let mut waited = 0;
        move |_| {
            waited += 1;
            waited < 200
        }
    });
    assert!(
        told.into_iter().any(|event| matches!(
            event,
            EngineEvent::Writing(WritingEvent::PartChangedOutside(_))
        )),
        "the change was reported"
    );
    Ok(())
}

#[test]
fn a_snapshot_is_written_after_the_pause_with_the_changed_files_and_a_manifest() -> Test {
    let phone = Phone::open()?;
    phone.type_first("Primera frase, cambiada.")?;
    assert_eq!(phone.engine.version(Moment::AfterPause), Outcome::Nothing);
    assert!(phone.snapshots().is_empty());
    let Outcome::Recorded(id) = phone.engine.version_once_paused() else {
        return Err("no version was recorded after the pause".into());
    };
    let [folder] = phone.snapshots().try_into().map_err(|_| "one snapshot")?;
    let manifest = phone.manifest(&folder)?;
    assert_eq!(manifest["name"], "Automática");
    assert_eq!(manifest["automatic"], true);
    assert_eq!(manifest["base"], "");
    assert!(manifest["at"].as_u64().is_some_and(|at| at > 1_700_000_000));
    let saved = fs::read(phone.part())?;
    assert_eq!(
        manifest["files"],
        serde_json::json!([{"path": format!("work/{PART}"), "hash": store::hash(&saved)}])
    );
    assert_eq!(fs::read(folder.join("files/work").join(PART))?, saved);
    // The same text again is no new snapshot.
    phone.type_first("Primera frase, cambiada.")?;
    assert_eq!(phone.engine.version_once_paused(), Outcome::Nothing);
    assert_eq!(phone.snapshots().len(), 1);
    // The Versions tab lists it over the one the space started with, and reads its bytes back.
    let listed = phone.engine.branch_versions("work", PART)?;
    assert_eq!(listed.versions.len(), 2);
    assert_eq!(listed.versions[0].id, id);
    assert!(listed.versions[0].automatic);
    Ok(())
}

/// Putting a version back is told to the Mac as any other change of hers: the text she leaves and the one that takes its place are
/// both versions.
#[test]
fn a_version_put_back_is_a_snapshot_as_any_other() -> Test {
    let phone = Phone::open()?;
    let first = Some(store::hash(FIRST.as_bytes()));
    let hers = Some(phone.type_first("Primera frase, cambiada.")?.revision);
    let listed = phone.engine.branch_versions("work", PART)?.versions;
    let start = listed.last().ok_or("no version")?.id.clone();
    phone.engine.open_branch("work", PART)?;
    phone.engine.restore_version("work", PART, &start)?;
    assert_eq!(fs::read(phone.part())?, FIRST.as_bytes());
    let unsent = store::unsent(&phone.engine.root()?).into_iter();
    let told: Vec<_> = unsent
        .flat_map(|one| one.files)
        .map(|file| file.1)
        .collect();
    assert_eq!(told, [hers, first]);
    Ok(())
}

#[test]
fn a_named_version_is_a_snapshot_with_its_name_and_a_name_is_taken_once() -> Test {
    let phone = Phone::open()?;
    phone.type_first("Antes de la mudanza.")?;
    assert!(matches!(
        phone
            .engine
            .save_named_version("work", PART, "Antes de la mudanza")?,
        NamedOutcome::Saved
    ));
    let [snapshot] = phone.snapshots().try_into().map_err(|_| "one snapshot")?;
    let manifest = phone.manifest(&snapshot)?;
    assert_eq!(manifest["name"], "Versión con nombre: Antes de la mudanza");
    assert_eq!(manifest["automatic"], false);
    assert!(matches!(
        phone
            .engine
            .save_named_version("work", PART, "antes de la mudanza")?,
        NamedOutcome::NameTaken
    ));
    assert!(
        phone
            .engine
            .save_named_version("work", "../index.md", "Fuera")
            .is_err()
    );
    assert_eq!(phone.snapshots().len(), 1);
    Ok(())
}

#[test]
fn the_close_of_a_part_is_recorded_once() -> Test {
    let phone = Phone::open()?;
    let root = &phone.engine.root()?;
    let work = store::Directory::open(&root.join("work"))?;
    let paths = [Path::new(PART)];
    // A close is recorded from its journal, as on the Mac.
    let journal = root
        .join("work/.vivarium/close")
        .join(format!("{PART}.json"));
    fs::create_dir_all(journal.parent().ok_or("no folder")?)?;
    fs::write(&journal, "{\"id\":\"close-1\"}")?;
    let first = store::record_close(
        root,
        &work,
        "Cierre de la parte",
        PART,
        "close-1",
        "2026-12-20",
        &paths,
    );
    assert_eq!(first, Some(true));
    assert!(store::close_saved(root, "close-1"));
    assert!(!store::close_saved(root, "close-2"));
    let again = store::record_close(
        root,
        &work,
        "Cierre de la parte",
        PART,
        "close-1",
        "2026-12-20",
        &paths,
    );
    assert_eq!(again, Some(false));
    assert_eq!(phone.snapshots().len(), 1);
    Ok(())
}

#[test]
fn the_base_starts_empty_and_a_file_equal_to_it_is_no_change_of_the_phones() -> Test {
    let phone = Phone::open()?;
    assert_eq!(phone.engine.phone_base()?, (String::new(), BTreeMap::new()));
    let came_with = BTreeMap::from([(format!("work/{PART}"), store::hash(FIRST.as_bytes()))]);
    let base = store::PhoneBase {
        commit: "0123abc".to_owned(),
        files: came_with.clone(),
        ..Default::default()
    };
    store::set_phone_base(phone.root.path(), &base)?;
    assert_eq!(
        phone.engine.phone_base()?,
        ("0123abc".to_owned(), came_with)
    );
    // Saving the bytes the Mac sent changes nothing; its own words do.
    let shown = phone.engine.open_branch("work", PART)?;
    let same = shown
        .blocks
        .into_iter()
        .map(Block::unchanged_edit)
        .collect();
    phone
        .engine
        .save_branch("work", PART, same, &shown.revision, false, None)?;
    assert_eq!(phone.engine.version_once_paused(), Outcome::Nothing);
    phone.type_first("Otra primera frase.")?;
    assert!(phone.engine.version_once_paused().is_recorded());
    let [snapshot] = phone.snapshots().try_into().map_err(|_| "one snapshot")?;
    assert_eq!(phone.manifest(&snapshot)?["base"], "0123abc");
    Ok(())
}

#[test]
fn ids_that_escape_the_space_are_refused() -> Test {
    let phone = Phone::open()?;
    fs::write(phone.root.path().join("outside.md"), "No es de la obra.\n")?;
    for id in [
        "../index.md",
        "../../outside.md",
        "/etc/passwd",
        "branches/../../vivarium.yml",
    ] {
        assert!(phone.engine.open_branch("work", id).is_err(), "{id}");
        assert!(
            phone
                .engine
                .save_branch("work", id, Vec::new(), "x", true, None)
                .is_err(),
            "{id}"
        );
    }
    assert!(phone.engine.open_branch("../work", PART).is_err());
    // A snapshot's bytes are read only under a plain id of the history's own.
    phone.type_first("Una versión.")?;
    phone.engine.save_named_version("work", PART, "Una")?;
    let root = &phone.engine.root()?;
    for id in ["..", "../..", "../../../outside.md", "a/b", ""] {
        assert_eq!(store::bytes_of(root, id, &phone.part()), None, "{id}");
    }
    assert_eq!(
        store::bytes_of(root, "0000000000-0000000000000000", &phone.part()),
        None
    );
    assert_eq!(
        store::list(root, &root.join("../outside.md")),
        None,
        "a file outside the space has no history"
    );
    Ok(())
}

/// One session on the phone's side or the Mac's: a save, a pause, a named version and a close.
fn session(root: &Path, phone: bool) -> Test {
    let (sender, _events) = mpsc::channel();
    let engine = if phone {
        Engine::start_on_phone(sender, || "2026-12-20T10:00:00Z".to_owned())?
    } else {
        Engine::start(sender, || "2026-12-20T10:00:00Z".to_owned())?
    };
    engine.open_space(root);
    let shown = engine.open_branch("work", PART)?;
    let mut edits: Vec<BlockEdit> = shown
        .blocks
        .into_iter()
        .map(Block::unchanged_edit)
        .collect();
    edits[0] = BlockEdit::Paragraph {
        id: Some("b0".to_owned()),
        runs: vec![Run {
            text: "Una frase nueva.".to_owned(),
            bold: false,
            italic: false,
            ..Default::default()
        }],
    };
    engine.save_branch("work", PART, edits, &shown.revision, false, None)?;
    engine.version(Moment::Now);
    let _ = engine.save_named_version("work", PART, "Nombrada");
    let _ = engine.branch_versions("work", PART);
    engine.record_version();
    engine.close_work();
    // A new tree is written through the same store, and recorded as a version as the Mac records one.
    engine.create_tree(&a_new_tree())?;
    Ok(())
}

/// A new tree with a Zeed and one root accepted.
fn a_new_tree() -> TreeDraft {
    use crate::tree::draft::{RootIdea, RootIdeaCard, TreeDetails, Zeed};
    TreeDraft {
        id: "nuevo".to_owned(),
        details: TreeDetails {
            name: "Las noches largas".to_owned(),
            kit_id: "long-form-narrative".to_owned(),
            form: "serial".to_owned(),
            levels: None,
        },
        zeed: Zeed {
            premise: "Una farera se queda en el faro.".to_owned(),
            ..crate::tree::draft::Zeed::default()
        },
        turns: Vec::new(),
        authored: vec!["premise".to_owned()],
        roots: vec![RootIdeaCard {
            idea: RootIdea {
                by: None,
                type_id: "Character".to_owned(),
                name: "La abuela".to_owned(),
                description: "Farera jubilada.".to_owned(),
            },
            decision: RootDecision::Accepted,
        }],
        saved: None,
    }
}

/// The child process of `no_process_is_started_on_the_phone`: it runs a session with a `git` that only leaves a mark.
#[test]
#[ignore = "run by no_process_is_started_on_the_phone in a process of its own"]
fn session_in_a_process_of_its_own() -> Test {
    let root = std::env::var("VIVARIUM_SESSION_ROOT")?;
    session(
        Path::new(&root),
        std::env::var("VIVARIUM_SESSION_PHONE")? == "1",
    )
}

/// A real repository of the space with one version, made before the PATH is changed: the Mac's side would use it, the phone's must not.
fn make_repository(space: &Path) -> Result<(), Box<dyn Error>> {
    for args in [&["init", "-q", "-b", "main"][..], &["add", "-A"]] {
        assert!(
            Command::new("git")
                .args(args)
                .current_dir(space)
                .status()?
                .success()
        );
    }
    assert!(
        Command::new("git")
            .args([
                "-c",
                "user.name=A",
                "-c",
                "user.email=a@example.invalid",
                "commit",
                "-q",
                "-m",
                "First"
            ])
            .current_dir(space)
            .status()?
            .success()
    );
    Ok(())
}

/// A `git` in `tools` that only leaves a mark, which it says.
fn marking_git(tools: &Path) -> Result<PathBuf, Box<dyn Error>> {
    let mark = tools.join("git-was-run");
    let script = tools.join("git");
    fs::write(
        &script,
        format!("#!/bin/sh\necho \"$@\" >> '{}'\nexit 1\n", mark.display()),
    )?;
    #[allow(clippy::disallowed_methods)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&script, fs::Permissions::from_mode(0o755))?;
    }
    Ok(mark)
}

/// Runs a session of the phone (or of the Mac) in a process whose `git` is a script that leaves a mark, and says whether it was run.
fn git_was_run(phone: bool) -> Result<bool, Box<dyn Error>> {
    let space = tempfile::tempdir()?;
    write_space(space.path())?;
    make_repository(space.path())?;
    let tools = tempfile::tempdir()?;
    let mark = marking_git(tools.path())?;
    let (_, tests) = module_path!().split_once("::").unwrap_or_default();
    let session = format!("{tests}::session_in_a_process_of_its_own");
    let outcome = Command::new(std::env::current_exe()?)
        .args([session.as_str(), "--exact", "--ignored", "--test-threads=1"])
        .env("PATH", tools.path())
        .env("VIVARIUM_SESSION_ROOT", space.path())
        .env("VIVARIUM_SESSION_PHONE", if phone { "1" } else { "0" })
        .output()?;
    assert!(
        outcome.status.success(),
        "{}{}",
        String::from_utf8_lossy(&outcome.stdout),
        String::from_utf8_lossy(&outcome.stderr)
    );
    assert!(
        String::from_utf8_lossy(&outcome.stdout).contains("1 passed"),
        "the session ran"
    );
    std::thread::sleep(Duration::from_millis(100));
    Ok(mark.exists())
}

#[test]
fn no_process_is_started_on_the_phone() -> Test {
    assert!(
        git_was_run(false)?,
        "the check can see a git: the Mac's side runs one"
    );
    assert!(!git_was_run(true)?, "the phone's side starts no process");
    Ok(())
}

/// A part whose name another app wrote in another case was saved by both names before the pause. A disk that tells no case apart holds
/// one of the two: the version names only what it holds, and that is the text by the name the part has now.
#[test]
fn a_version_names_only_the_texts_it_holds() -> Test {
    let (old, now) = ("work/branches/nueva.md", "work/branches/Nueva.md");
    for turned in [false, true] {
        let phone = Phone::open()?;
        let root = &phone.engine.root()?;
        fs::write(root.join(now), "Lo de ahora.\n")?;
        let mut saved = [(old, "Lo de antes.\n"), (now, "Lo de ahora.\n")]
            .map(|(path, text)| SavedFile::new(&root.join(path), text.into()));
        if turned {
            saved.reverse();
        }
        assert!(store::record(root, &saved, false).is_recorded());
        let mut found = 0;
        for version in store::unsent(root) {
            for (path, hash) in version.files {
                let held = store::bytes_of(root, &version.id, &root.join(&path));
                let held = held.ok_or_else(|| format!("{path} is not in the version"))?;
                assert_eq!(Some(store::hash(&held)), hash);
                if path == now {
                    assert_eq!(held, b"Lo de ahora.\n");
                    found += 1;
                }
            }
        }
        assert_eq!(found, 1, "the text by its name now, saved first: {turned}");
    }
    Ok(())
}

/// A snapshot as a phone without a repository left it.
fn snapshot_from_before(root: &Path, name: &str, path: &str, text: &str) -> Test {
    let folder = root.join(".vivarium/phone/versions").join(name);
    let file = folder.join("files").join(path);
    fs::create_dir_all(file.parent().ok_or("no folder")?)?;
    fs::write(&file, text)?;
    let manifest = serde_json::json!({
        "id": name, "name": "Automática", "automatic": true, "at": 1_700_000_000, "date": null,
        "key": null, "base": "", "seq": 1,
        "files": [{ "path": path, "hash": store::hash(text.as_bytes()) }],
    });
    Ok(fs::write(
        folder.join("manifest.json"),
        manifest.to_string(),
    )?)
}

#[test]
fn a_phone_with_snapshots_keeps_them_and_saves_a_version_before_anything_changes() -> Test {
    let root = tempfile::tempdir()?;
    write_space(root.path())?;
    let path = format!("work/{PART}");
    let older = FIRST.replace("Segunda frase.", "Segunda frase de antes.");
    snapshot_from_before(root.path(), "1700000000-00ff", &path, &older)?;
    let phone = Phone::on(root)?;
    let listed = phone.engine.branch_versions("work", PART)?.versions;
    assert_eq!(listed.len(), 2);
    assert_eq!(listed[1].id, "1700000000-00ff");
    let root = phone.engine.root()?;
    let file = root.join(&path);
    let read = |id: &str| store::bytes_of(&root, id, &file).ok_or("no bytes");
    assert_eq!(read(&listed[0].id)?, FIRST.as_bytes());
    assert_eq!(read(&listed[1].id)?, older.as_bytes());
    assert_eq!(phone.snapshots().len(), 1, "opening notes nothing to send");
    // Opening it again records nothing more.
    phone.engine.open_space(phone.root.path());
    assert_eq!(
        phone.engine.branch_versions("work", PART)?.versions.len(),
        2
    );
    Ok(())
}
