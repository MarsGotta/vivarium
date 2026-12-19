//! Canon on a real author space: importing a transcript, searching it, confirming who speaks and the
//! tools the agents read it with.

use std::fs;
use std::path::Path;
use std::process::Command;

use serde_json::{Value, json};

use super::lock;
use super::tool_server_tests::{Run, Test, WORK, started, text};
use crate::CanonSearchQuery;
use crate::canon::{self, Proposal};
use crate::store::{Directory, Moment};

const TRANSCRIPT: &str = "<html><head><title>Noche de las luces</title></head><body>\
<h1>Episodio 1</h1><p>NORA: Te dejé la llave.</p><p>IRIS &rarr; NORA: ¿Qué llave?</p>\
<p>La marea subía.</p><p>Nadie contestó.</p><hr><p>NORA: Es la de la barca.</p></body></html>";

fn ready() -> Result<Run, Box<dyn std::error::Error>> {
    let run = started()?;
    run.open_work()?;
    Ok(run)
}

fn canon_file(run: &Run, name: &str) -> std::path::PathBuf {
    run.space.path().join(WORK).join("canon").join(name)
}

fn imported(run: &Run) -> Result<String, Box<dyn std::error::Error>> {
    let made = run
        .engine
        .import_canon(WORK, "Noche de las luces.html", TRANSCRIPT.as_bytes())?;
    Ok(made.document.id)
}

fn ask(run: &Run, name: &str, arguments: Value) -> Result<Value, Box<dyn std::error::Error>> {
    let vivarium = lock(&run.engine.server)
        .vivarium
        .clone()
        .ok_or("no serving work")?;
    let answer = vivarium.try_tool(name, arguments.as_object().cloned().unwrap_or_default());
    let said = text(&answer);
    assert_ne!(answer.is_error, Some(true), "{name}: {said}");
    Ok(serde_json::from_str(&said)?)
}

#[test]
fn canon_1_a_transcript_becomes_a_canon_document_and_the_original_is_kept_as_it_came() -> Test {
    let run = ready()?;
    let made = run
        .engine
        .import_canon(WORK, "Noche de las luces.html", TRANSCRIPT.as_bytes())?;
    assert_eq!(made.document.id, "noche-de-las-luces.md");
    assert_eq!(made.document.lines, 5);
    assert_eq!(made.document.attributed, 3);
    assert_eq!(made.original, "canon/originals/noche-de-las-luces.html");
    assert_eq!(
        fs::read(canon_file(&run, "originals/noche-de-las-luces.html"))?,
        TRANSCRIPT.as_bytes()
    );
    let source = fs::read_to_string(canon_file(&run, "noche-de-las-luces.md"))?;
    assert!(source.contains("**NORA**: Te dejé la llave. ^l0001"));
    assert!(source.contains("**IRIS** → **NORA**: ¿Qué llave? ^l0002"));
    assert!(source.contains("source: \"canon/originals/noche-de-las-luces.html\""));
    // The same file again does not replace anything.
    let again = run
        .engine
        .import_canon(WORK, "Noche de las luces.html", TRANSCRIPT.as_bytes())?;
    assert_eq!(again.document.id, "noche-de-las-luces-2.md");
    assert_eq!(run.engine.canon_documents(WORK)?.len(), 2);
    Ok(())
}

#[test]
fn canon_1_only_a_transcript_in_text_or_html_is_taken() -> Test {
    let run = ready()?;
    assert!(run.engine.import_canon(WORK, "a.pdf", b"x").is_err());
    assert!(
        run.engine
            .import_canon(WORK, "a.txt", &[0xff, 0xfe])
            .is_err()
    );
    assert!(!run.space.path().join(WORK).join("canon").exists());
    Ok(())
}

#[test]
fn canon_2_search_answers_who_said_what_to_whom_and_where() -> Test {
    let run = ready()?;
    let id = imported(&run)?;
    let found = run.engine.canon_search(
        WORK,
        &CanonSearchQuery {
            speaker: "iris".to_owned(),
            addressee: "Nora".to_owned(),
            ..CanonSearchQuery::default()
        },
    )?;
    assert_eq!(found.total, 1);
    let hit = &found.hits[0];
    assert_eq!(hit.document, id);
    assert_eq!(hit.line.id, "l0002");
    assert_eq!(hit.episode.as_deref(), Some("Episodio 1"));
    let in_scene = run.engine.canon_search(
        WORK,
        &CanonSearchQuery {
            scene: "Sección 2".to_owned(),
            ..CanonSearchQuery::default()
        },
    )?;
    assert_eq!(in_scene.hits.len(), 1);
    assert_eq!(in_scene.hits[0].scene.as_deref(), Some("Sección 2"));
    Ok(())
}

#[test]
fn canon_3_confirming_a_line_changes_only_that_line_through_the_store() -> Test {
    let run = ready()?;
    let id = imported(&run)?;
    let before = fs::read_to_string(canon_file(&run, &id))?;
    let view = run
        .engine
        .confirm_canon_line(WORK, &id, "l0003", Some("Narradora"), None)?;
    assert_eq!(view.lines[2].speaker.as_deref(), Some("Narradora"));
    let after = fs::read_to_string(canon_file(&run, &id))?;
    let changed: Vec<_> = before
        .lines()
        .zip(after.lines())
        .filter(|(old, new)| old != new)
        .collect();
    assert_eq!(changed.len(), 1);
    assert!(after.contains("**Narradora**: La marea subía. ^l0003"));
    assert!(
        run.engine
            .confirm_canon_line(WORK, &id, "l0099", Some("X"), None)
            .is_err()
    );
    assert!(
        run.engine
            .confirm_canon_line(WORK, &id, "l0003", None, Some("Y"))
            .is_err()
    );
    Ok(())
}

/// Two proposals of the AI, as its run would queue them.
fn propose_two(run: &Run, id: &str) -> Result<usize, Box<dyn std::error::Error>> {
    let work = Directory::open(&run.space.path().join(WORK))?;
    let mut state = lock(&run.engine.state);
    let kept = canon::propose(
        &mut state.store,
        &work,
        id,
        vec![
            Proposal {
                line: "l0003".to_owned(),
                speaker: Some("Narradora".to_owned()),
                addressee: None,
                reason: "Describe la escena.".to_owned(),
            },
            Proposal {
                line: "l0004".to_owned(),
                speaker: Some("Iris".to_owned()),
                addressee: Some("Nora".to_owned()),
                reason: "Responde a Nora.".to_owned(),
            },
        ],
    )?;
    drop(state);
    Ok(kept)
}

#[test]
fn canon_4_what_the_ai_proposes_waits_until_the_author_decides() -> Test {
    let run = ready()?;
    let id = imported(&run)?;
    let kept = propose_two(&run, &id)?;
    assert_eq!(kept, 2);
    let before = fs::read_to_string(canon_file(&run, &id))?;
    let view = run.engine.canon_document(WORK, &id)?;
    assert_eq!(view.document.proposed, 2);
    assert_eq!(
        view.lines[2]
            .proposal
            .as_ref()
            .map(|found| found.reason.as_str()),
        Some("Describe la escena.")
    );
    assert_eq!(
        view.lines[2].speaker, None,
        "the document still says nobody"
    );
    assert!(run.space.path().join(WORK).join(".vivarium/canon").exists());
    // Confirming one writes it; leaving the other aside keeps the line as it was.
    run.engine
        .confirm_canon_line(WORK, &id, "l0003", Some("Narradora"), None)?;
    let view = run.engine.dismiss_canon_proposal(WORK, &id, "l0004")?;
    assert_eq!(view.document.proposed, 0);
    assert_eq!(view.lines[3].speaker, None);
    assert_ne!(fs::read_to_string(canon_file(&run, &id))?, before);
    Ok(())
}

#[test]
fn canon_5_a_root_links_to_the_lines_it_speaks_or_is_spoken_to_in() -> Test {
    let run = ready()?;
    imported(&run)?;
    let root = run.space.path().join(WORK).join("roots/characters");
    fs::create_dir_all(&root)?;
    fs::write(
        root.join("nora.md"),
        "---\ntype: Character\ntitle: Nora Vance\nx-vivarium-alias: [Nora, La farera]\n---\n\nNora.\n",
    )?;
    let linked = run.engine.root_canon(WORK, "roots/characters/nora.md")?;
    assert_eq!(linked.total, 3, "two lines she speaks and one said to her");
    assert!(
        run.engine
            .root_canon(WORK, "roots/characters/nadie.md")
            .is_err()
    );
    Ok(())
}

#[test]
fn canon_6_the_tools_read_canon_and_say_so_when_there_is_none() -> Test {
    let run = ready()?;
    let empty = ask(&run, "search_canon", json!({"words": "llave"}))?;
    assert_eq!(empty["documents"], 0);
    imported(&run)?;
    let found = ask(
        &run,
        "search_canon",
        json!({"speaker": "nora", "words": "BARCA"}),
    )?;
    assert_eq!(found["total"], 1);
    assert_eq!(found["hits"][0]["line"], "l0005");
    assert_eq!(found["hits"][0]["scene"], "Sección 2");
    let listed = ask(&run, "read_canon", json!({}))?;
    assert_eq!(listed["documents"][0]["document"], "noche-de-las-luces.md");
    let read = ask(
        &run,
        "read_canon",
        json!({"document": "noche-de-las-luces.md", "scene": "sección 2"}),
    )?;
    assert_eq!(read["total"], 1);
    assert_eq!(read["lines"][0]["text"], "Es la de la barca.");
    let from = ask(
        &run,
        "read_canon",
        json!({"document": "noche-de-las-luces.md", "from": "l0004"}),
    )?;
    assert_eq!(from["total"], 2);
    Ok(())
}

#[test]
fn canon_6_a_search_with_nothing_asked_and_a_path_are_refused() -> Test {
    let run = ready()?;
    imported(&run)?;
    let vivarium = lock(&run.engine.server)
        .vivarium
        .clone()
        .ok_or("no serving work")?;
    let nothing = vivarium.try_tool("search_canon", serde_json::Map::new());
    assert_eq!(nothing.is_error, Some(true));
    for path in [
        "../tidewater/index.md",
        "/etc/passwd",
        ".hidden.md",
        "canon/originals/x.md",
    ] {
        let refused = vivarium.try_tool(
            "read_canon",
            json!({ "document": path })
                .as_object()
                .cloned()
                .unwrap_or_default(),
        );
        assert_eq!(refused.is_error, Some(true), "{path}");
    }
    assert!(run.engine.canon_document(WORK, "../index.md").is_err());
    let _ = Path::new("");
    Ok(())
}

#[test]
fn canon_6_ids_and_names_that_leave_the_canon_folder_are_refused_everywhere() -> Test {
    let run = ready()?;
    let id = imported(&run)?;
    let outside = run.space.path().join(WORK).join("secret.md");
    fs::write(&outside, "# no")?;
    let absolute = outside.to_string_lossy().into_owned();
    for bad in [
        "../secret.md",
        "canon/../secret.md",
        absolute.as_str(),
        "./noche-de-las-luces.md",
        "sub/x.md",
        ".vivarium/x.md",
        "",
    ] {
        assert!(run.engine.canon_document(WORK, bad).is_err(), "read {bad}");
        assert!(
            run.engine
                .confirm_canon_line(WORK, bad, "l0001", Some("A"), None)
                .is_err(),
            "confirm {bad}"
        );
        assert!(
            run.engine
                .dismiss_canon_proposal(WORK, bad, "l0001")
                .is_err(),
            "dismiss {bad}"
        );
        assert!(
            run.engine.attribute_canon(WORK, bad).is_err(),
            "attribute {bad}"
        );
    }
    // A line id is matched against the document's lines, never used as a path.
    assert!(
        run.engine
            .confirm_canon_line(WORK, &id, "../../x", Some("A"), None)
            .is_err()
    );
    Ok(())
}

#[test]
fn canon_6_an_import_keeps_only_the_stem_and_the_kind_of_the_name_it_is_given() -> Test {
    let run = ready()?;
    let outside = run.space.path().join(WORK).join("secret.md");
    fs::write(&outside, "# no")?;
    let made = run
        .engine
        .import_canon(WORK, "../../evil.html", TRANSCRIPT.as_bytes())?;
    assert_eq!(made.document.id, "evil.md");
    assert!(canon_file(&run, "evil.md").exists());
    assert!(!run.space.path().join("evil.md").exists());
    assert_eq!(fs::read_to_string(&outside)?, "# no");
    Ok(())
}

#[test]
fn canon_6_the_tools_refuse_a_document_that_is_not_in_the_canon_folder() -> Test {
    let run = ready()?;
    imported(&run)?;
    let outside = run.space.path().join(WORK).join("secret.md");
    fs::write(&outside, "# no")?;
    let absolute = outside.to_string_lossy().into_owned();
    for bad in [
        "../secret.md",
        "canon/../secret.md",
        absolute.as_str(),
        "sub/x.md",
        ".vivarium/x.md",
        "",
    ] {
        let vivarium = lock(&run.engine.server)
            .vivarium
            .clone()
            .ok_or("no serving work")?;
        let read = vivarium.try_tool(
            "read_canon",
            json!({ "document": bad })
                .as_object()
                .cloned()
                .unwrap_or_default(),
        );
        assert_eq!(read.is_error, Some(true), "tool {bad}");
        let search = vivarium.try_tool(
            "search_canon",
            json!({ "words": "x", "document": bad })
                .as_object()
                .cloned()
                .unwrap_or_default(),
        );
        let found = text(&search);
        assert!(!found.contains("secret"), "search {bad}");
    }
    Ok(())
}

// ── canon-in-versions ────────────────────────────────────────────────────────────────────────────

/// A run on a space that keeps versions, with its work open.
fn versioned() -> Result<Run, Box<dyn std::error::Error>> {
    let run = started()?;
    git(run.space.path(), &["init", "-q", "-b", "main"])?;
    run.open_work()?;
    Ok(run)
}

fn git(space: &Path, args: &[&str]) -> Result<String, Box<dyn std::error::Error>> {
    let out = Command::new("git")
        .current_dir(space)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .args(args)
        .output()?;
    if !out.status.success() {
        return Err(String::from_utf8_lossy(&out.stderr).into_owned().into());
    }
    Ok(String::from_utf8(out.stdout)?)
}

/// Every file of the space outside `.git`, with its bytes.
fn files_of(
    folder: &Path,
    found: &mut Vec<(std::path::PathBuf, Vec<u8>)>,
) -> Result<(), Box<dyn std::error::Error>> {
    for entry in fs::read_dir(folder)? {
        let path = entry?.path();
        if path.file_name().is_some_and(|name| name == ".git") {
            continue;
        }
        if path.is_dir() {
            files_of(&path, found)?;
        } else {
            found.push((path.clone(), fs::read(&path)?));
        }
    }
    found.sort();
    Ok(())
}

#[test]
fn canon_in_versions_a_document_and_its_original_go_into_the_next_version() -> Test {
    let run = versioned()?;
    let id = imported(&run)?;
    propose_two(&run, &id)?;

    assert!(run.engine.version(Moment::Now).is_recorded());

    let tree = git(run.space.path(), &["ls-tree", "-r", "--name-only", "HEAD"])?;
    let held: Vec<&str> = tree.lines().collect();
    assert!(
        held.contains(&"tidewater/canon/noche-de-las-luces.md"),
        "{tree}"
    );
    assert!(
        held.contains(&"tidewater/canon/originals/noche-de-las-luces.html"),
        "{tree}"
    );
    assert!(
        !tree.contains(".vivarium/canon"),
        "what the AI proposed is in a version: {tree}"
    );
    let listed = run.engine.canon_versions(WORK, &id)?;
    assert_eq!(listed.versions.len(), 1);
    assert!(listed.versions[0].automatic);
    Ok(())
}

#[test]
fn canon_in_versions_a_confirmed_line_is_versioned_and_the_document_can_be_restored() -> Test {
    let run = versioned()?;
    let Versioned {
        id,
        imported: imported_bytes,
        confirmed,
        first,
    } = imported_and_confirmed(&run)?;
    let before = all_files(run.space.path())?;

    let view = run.engine.restore_canon_version(WORK, &id, &first)?;

    assert_eq!(fs::read(canon_file(&run, &id))?, imported_bytes);
    assert_eq!(view.lines[2].speaker, None);
    let changed = changed_since(&before, run.space.path())?;
    assert_eq!(
        changed,
        [canon_file(&run, &id)],
        "only the document changed"
    );
    let listed = run.engine.canon_versions(WORK, &id)?;
    assert_eq!(listed.versions.len(), 3, "the restoring is a version");
    let kept = git(
        run.space.path(),
        &["show", &format!("HEAD^:{WORK}/canon/{id}")],
    )?;
    assert_eq!(kept.as_bytes(), confirmed, "what it held is kept");
    Ok(())
}

/// A canon document in two versions: as it was imported, and with one line confirmed.
struct Versioned {
    id: String,
    imported: Vec<u8>,
    confirmed: Vec<u8>,
    /// The version that holds it as it was imported.
    first: String,
}

fn imported_and_confirmed(run: &Run) -> Result<Versioned, Box<dyn std::error::Error>> {
    let id = imported(run)?;
    assert!(run.engine.version(Moment::Now).is_recorded());
    let imported = fs::read(canon_file(run, &id))?;
    run.engine
        .confirm_canon_line(WORK, &id, "l0003", Some("Narradora"), None)?;
    let confirmed = fs::read(canon_file(run, &id))?;
    assert!(run.engine.version(Moment::Now).is_recorded());
    let listed = run.engine.canon_versions(WORK, &id)?;
    assert_eq!(listed.versions.len(), 2, "the confirmation is a version");
    let first = listed.versions[1].id.clone();
    Ok(Versioned {
        id,
        imported,
        confirmed,
        first,
    })
}

type Files = Vec<(std::path::PathBuf, Vec<u8>)>;

/// Every file of the space outside `.git`, with its bytes.
fn all_files(space: &Path) -> Result<Files, Box<dyn std::error::Error>> {
    let mut found = Vec::new();
    files_of(space, &mut found)?;
    Ok(found)
}

/// The files of the space that are not as they were.
fn changed_since(
    before: &Files,
    space: &Path,
) -> Result<Vec<std::path::PathBuf>, Box<dyn std::error::Error>> {
    Ok(all_files(space)?
        .into_iter()
        .filter(|file| !before.contains(file))
        .map(|(path, _)| path)
        .collect())
}

#[test]
fn canon_in_versions_a_restore_refuses_what_is_not_a_document_of_the_canon() -> Test {
    let run = versioned()?;
    let id = imported(&run)?;
    assert!(run.engine.version(Moment::Now).is_recorded());
    let version = run.engine.canon_versions(WORK, &id)?.versions[0].id.clone();
    for document in [
        "../index.md",
        "originals/noche-de-las-luces.html",
        "nada.md",
    ] {
        assert!(
            run.engine
                .restore_canon_version(WORK, document, &version)
                .is_err(),
            "{document}"
        );
    }
    assert!(
        run.engine
            .restore_canon_version(WORK, &id, "0123456789abcdef0123456789abcdef01234567")
            .is_err()
    );
    Ok(())
}
