//! Notes the bring-in kept in `archive/` whose type the kit has now, offered back as roots and moved in one step. Invented names only.

use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::mpsc;

use crate::base::error::EngineError;
use crate::engine::Engine;
use crate::roots::archived::{ArchivedRefusal, ArchivedRoots};
use crate::story::index::HealthFinding;

type Test = Result<(), Box<dyn Error>>;

const WORK: &str = "tidewater";
const GROUP: &str = "archive/grafo/grupos/las-gaviotas.md";
const MOTIF: &str = "archive/grafo/motivos/la-sal.md";
const CANONICAL: &str = "archive/notas/los-faroles.md";
const TAKEN: &str = "archive/notas/iris-calloway.md";

const GROUP_TEXT: &str = "---\ntype: Grupo\ntitle: Las gaviotas\ndescription: Vuelan sobre el muelle.\n---\n\nSiempre llegan antes que la marea.  \n";
const MOTIF_TEXT: &str = "---\ntype: \"Motivo\"\ntitle: La sal\n---\n\nVuelve en cada escena.\n";
const CANONICAL_TEXT: &str =
    "---\ntype: Motif\ntitle: Los faroles\n---\n\nSe encienden al caer la tarde.\n";
const TAKEN_TEXT: &str = "---\ntype: Personaje\ntitle: Iris, otra vez\n---\n\nUna copia.\n";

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

fn put(work: &Path, id: &str, text: &str) -> Test {
    let file = work.join(id);
    fs::create_dir_all(file.parent().ok_or("no parent")?)?;
    fs::write(file, text)?;
    Ok(())
}

/// A work with roots and an archive that holds a group, a motif, a motif already named as the kit names it, a character whose place
/// is taken, a note with no type, and a root the author archived on purpose.
fn archived() -> Result<(tempfile::TempDir, Engine, PathBuf), Box<dyn Error>> {
    let space = tempfile::tempdir()?;
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures");
    copy(&fixtures.join("tidewater-space"), space.path())?;
    let work = space.path().join(WORK);
    copy(&fixtures.join("roots"), &work.join("roots"))?;
    fill_archive(&work)?;
    let (events, _inbox) = mpsc::channel();
    let engine = Engine::start(events, || "2026-12-20T10:00:00Z".to_owned())?;
    engine.open_space(space.path());
    engine.open_work(WORK)?;
    engine.serve_work(WORK);
    Ok((space, engine, work))
}

fn fill_archive(work: &Path) -> Test {
    put(work, GROUP, GROUP_TEXT)?;
    put(work, MOTIF, MOTIF_TEXT)?;
    put(work, CANONICAL, CANONICAL_TEXT)?;
    put(work, TAKEN, TAKEN_TEXT)?;
    // A file a note keeps beside it, like a picture: it is no note of the archive, whatever its header says.
    put(
        work,
        "archive/notas/los-faroles.assets/copia.md",
        MOTIF_TEXT,
    )?;
    put(
        work,
        "archive/notas/sin-tipo.md",
        "---\ntitle: Idea suelta\n---\n\nNada.\n",
    )?;
    put(
        work,
        "archive/roots/characters/vieja.md",
        "---\ntype: Character\ntitle: Vieja\n---\n\nArchivada a propósito.\n",
    )
}

fn proposal(engine: &Engine) -> Result<Option<ArchivedRoots>, EngineError> {
    Ok(engine
        .project_health(WORK)?
        .into_iter()
        .find_map(|finding| match finding {
            HealthFinding::ArchivedRoots { archived } => Some(archived),
            _ => None,
        }))
}

#[test]
fn the_archive_notes_of_a_type_the_kit_has_are_one_proposal_and_nothing_else_is() -> Test {
    let (_space, engine, _work) = archived()?;
    let found = proposal(&engine)?.ok_or("no proposal")?;
    let seen: Vec<_> = found
        .notes
        .iter()
        .map(|note| {
            (
                note.id.as_str(),
                note.kind.as_str(),
                note.taken,
                note.renamed_from.as_deref(),
            )
        })
        .collect();
    assert_eq!(
        seen,
        [
            (GROUP, "Colectivo", false, Some("Grupo")),
            (MOTIF, "Motivo", false, Some("Motivo")),
            (TAKEN, "Personaje", true, Some("Personaje")),
            (CANONICAL, "Motivo", false, None),
        ]
    );
    assert_eq!(found.kinds, ["colectivos", "motivos", "personajes"]);
    let group = &found.notes[0];
    assert_eq!(group.to, "roots/groups/las-gaviotas.md");
    assert!(group.preview.contains("type: \"Group\"") && !group.preview.contains("Siempre llegan"));
    Ok(())
}

#[test]
fn accepting_moves_each_note_with_its_bytes_and_only_the_type_value_changes() -> Test {
    let (_space, engine, work) = archived()?;
    let found = proposal(&engine)?.ok_or("no proposal")?;
    let receipt = engine.bring_archived_roots(WORK, &found.fingerprint)?;
    assert_eq!(
        receipt.moved,
        [
            "roots/groups/las-gaviotas.md",
            "roots/motifs/la-sal.md",
            "roots/motifs/los-faroles.md"
        ]
    );
    assert_eq!(receipt.refused.len(), 1);
    assert_eq!(
        (receipt.refused[0].id.as_str(), receipt.refused[0].reason),
        (TAKEN, ArchivedRefusal::Taken)
    );
    let read = |id: &str| fs::read_to_string(work.join(id));
    assert_eq!(
        read("roots/groups/las-gaviotas.md")?,
        GROUP_TEXT.replace("type: Grupo", "type: \"Group\"")
    );
    assert_eq!(
        read("roots/motifs/la-sal.md")?,
        MOTIF_TEXT.replace("type: \"Motivo\"", "type: \"Motif\"")
    );
    assert_eq!(
        read("roots/motifs/los-faroles.md")?,
        CANONICAL_TEXT,
        "a type named as the kit names it is not touched"
    );
    for gone in [GROUP, MOTIF, CANONICAL] {
        assert!(!work.join(gone).exists(), "{gone}");
    }
    assert_eq!(
        fs::read_to_string(work.join(TAKEN))?,
        TAKEN_TEXT,
        "a refused note stays as it was"
    );
    assert!(work.join("archive/roots/characters/vieja.md").is_file());
    Ok(())
}

#[test]
fn the_roots_reader_takes_the_notes_as_roots_of_their_types_and_nothing_is_left_to_propose() -> Test
{
    let (_space, engine, _work) = archived()?;
    let found = proposal(&engine)?.ok_or("no proposal")?;
    engine.bring_archived_roots(WORK, &found.fingerprint)?;
    let catalogue = engine.list_roots(WORK)?;
    let of = |type_id: &str| {
        catalogue
            .roots
            .iter()
            .filter(|root| root.type_id == type_id)
            .count()
    };
    assert_eq!((of("Group"), of("Motif")), (1, 2));
    assert!(proposal(&engine)?.is_none());
    Ok(())
}

#[test]
fn the_work_opens_again_after_its_notes_came_back() -> Test {
    let (space, engine, work) = archived()?;
    let seen = proposal(&engine)?.ok_or("no proposal")?;
    engine.bring_archived_roots(WORK, &seen.fingerprint)?;
    let left: Vec<_> = fs::read_dir(work.join(".vivarium"))?
        .filter_map(|entry| Some(entry.ok()?.file_name().to_string_lossy().into_owned()))
        .filter(|name| name.starts_with(".reorder"))
        .collect();
    assert_eq!(left, [""; 0]);
    engine.close_work();
    engine.open_space(space.path());
    engine.open_work(WORK)?;
    assert!(!work.join(GROUP).exists());
    Ok(())
}

#[test]
fn a_note_an_older_version_could_not_tidy_does_not_keep_the_work_closed() -> Test {
    let (space, engine, work) = archived()?;
    engine.close_work();
    fs::write(
        work.join(".vivarium/.reorder-complete.json"),
        r#"[{"path":"archive/gone/a.md","temp":null,"backup":".a.md.vivarium-old-1-2","original":"00","replacement":null},{"path":"elsewhere/b.md","temp":null,"backup":".b.md.vivarium-old-1-3","original":"00","replacement":null}]"#,
    )?;
    engine.open_space(space.path());
    engine.open_work(WORK)?;
    assert!(!work.join(".vivarium/.reorder-complete.json").exists());
    Ok(())
}

#[test]
fn the_list_and_the_log_of_the_archive_are_no_notes_of_it() -> Test {
    let (_space, engine, work) = archived()?;
    put(&work, "archive/index.md", MOTIF_TEXT)?;
    put(&work, "archive/notas/log.md", MOTIF_TEXT)?;
    let seen = proposal(&engine)?.ok_or("no proposal")?;
    assert!(
        seen.notes
            .iter()
            .all(|note| !note.id.ends_with("index.md") && !note.id.ends_with("log.md"))
    );
    Ok(())
}

#[test]
fn a_note_a_root_already_names_as_its_source_is_not_offered_again() -> Test {
    let (_space, engine, work) = archived()?;
    put(
        &work,
        "roots/references/el-bando-del-muelle.md",
        "---\ntype: Reference\ntitle: El bando del muelle\nsources:\n  - resource: \"../../archive/grafo/grupos/las-gaviotas.md\"\n---\n\nSiempre llegan antes que la marea.\n",
    )?;
    put(
        &work,
        "notebook/notes/la-sal.md",
        "---\ntype: Note\ntitle: La sal\nsources:\n  - resource: ../../archive/grafo/motivos/la-sal.md#uno\n---\n\nVuelve.\n",
    )?;
    let found = proposal(&engine)?.ok_or("no proposal")?;
    let ids: Vec<_> = found.notes.iter().map(|note| note.id.as_str()).collect();
    assert_eq!(ids, [TAKEN, CANONICAL]);
    let receipt = engine.bring_archived_roots(WORK, &found.fingerprint)?;
    assert_eq!(receipt.moved, ["roots/motifs/los-faroles.md"]);
    assert!(work.join(GROUP).is_file() && work.join(MOTIF).is_file());
    assert!(
        proposal(&engine)?.is_none(),
        "with every note in the roots there is nothing to say"
    );
    Ok(())
}

#[test]
fn declining_hides_the_proposal_until_the_archive_changes() -> Test {
    let (_space, engine, work) = archived()?;
    let found = proposal(&engine)?.ok_or("no proposal")?;
    engine.decline_archived_roots(WORK, &found.fingerprint)?;
    assert!(proposal(&engine)?.is_none());
    assert!(
        work.join(".vivarium/archived-roots-dismissed.json")
            .is_file()
    );
    put(
        &work,
        "archive/otros/la-bruma.md",
        "---\ntype: Motivo\ntitle: La bruma\n---\n\nSube del mar.\n",
    )?;
    let again = proposal(&engine)?.ok_or("the archive changed: the proposal comes back")?;
    assert_eq!(again.notes.len(), 5);
    Ok(())
}

#[test]
fn what_the_author_did_not_see_is_not_moved() -> Test {
    let (_space, engine, work) = archived()?;
    let found = proposal(&engine)?.ok_or("no proposal")?;
    put(&work, GROUP, &format!("{GROUP_TEXT}Cambiada fuera.\n"))?;
    assert!(matches!(
        engine.bring_archived_roots(WORK, &found.fingerprint),
        Err(EngineError::StaleComment)
    ));
    assert!(matches!(
        engine.decline_archived_roots(WORK, &found.fingerprint),
        Err(EngineError::StaleComment)
    ));
    assert!(work.join(GROUP).is_file() && !work.join("roots/groups").exists());
    Ok(())
}

#[test]
fn two_notes_with_one_file_name_move_one_and_say_the_other() -> Test {
    let (_space, engine, work) = archived()?;
    put(
        &work,
        "archive/zeta/la-sal.md",
        "---\ntype: Motivo\ntitle: La otra sal\n---\n\nOtra.\n",
    )?;
    let found = proposal(&engine)?.ok_or("no proposal")?;
    let receipt = engine.bring_archived_roots(WORK, &found.fingerprint)?;
    assert!(
        receipt
            .refused
            .iter()
            .any(|refused| refused.id == "archive/zeta/la-sal.md"
                && refused.reason == ArchivedRefusal::Taken)
    );
    assert!(work.join("archive/zeta/la-sal.md").is_file());
    assert!(work.join("roots/motifs/la-sal.md").is_file());
    Ok(())
}

#[test]
fn a_link_or_a_hidden_folder_in_the_archive_is_never_followed() -> Test {
    let (space, engine, work) = archived()?;
    let outside = space.path().join("fuera.md");
    fs::write(&outside, "---\ntype: Grupo\ntitle: Fuera\n---\n")?;
    std::os::unix::fs::symlink(&outside, work.join("archive/enlace.md"))?;
    put(
        &work,
        "archive/.oculta/x.md",
        "---\ntype: Grupo\ntitle: Oculta\n---\n",
    )?;
    let found = proposal(&engine)?.ok_or("no proposal")?;
    assert!(
        found
            .notes
            .iter()
            .all(|note| note.title != "Fuera" && note.title != "Oculta")
    );
    Ok(())
}

#[test]
fn it_is_one_version_the_author_can_go_back_to() -> Test {
    let (space, engine, work) = archived()?;
    let git = |args: &[&str]| git_in(space.path(), args);
    git(&["init", "-q", "-b", "main"])?;
    git(&["add", "-A"])?;
    git(&["commit", "-q", "-m", "Before"])?;
    let found = proposal(&engine)?.ok_or("no proposal")?;
    engine.bring_archived_roots(WORK, &found.fingerprint)?;
    let listed = git(&["log", "-1", "--name-status", "--format=%s"])?;
    assert!(
        listed.contains("roots/groups/las-gaviotas.md")
            && listed.contains("archive/grafo/grupos/las-gaviotas.md"),
        "{listed}"
    );
    assert!(work.join("roots/groups/las-gaviotas.md").is_file());
    Ok(())
}

fn git_in(space: &Path, args: &[&str]) -> Result<String, Box<dyn Error>> {
    let out = Command::new("git")
        .current_dir(space)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .args([
            "-c",
            "user.name=Prueba",
            "-c",
            "user.email=prueba@example.org",
        ])
        .args(args)
        .output()?;
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    Ok(String::from_utf8(out.stdout)?)
}

#[test]
fn e134_a_note_brought_back_keeps_its_bytes_in_either_format() -> Test {
    let (_space, engine, work) = archived()?;
    let new = "---\r\ntype: Motif\r\n# hers\r\ntitle: La red\r\nx-other: {a: 1}\r\nx-vivarium-properties: []\r\n---\r\n\r\nSe remienda.\r\n";
    let old = "---\r\ntype: Motif\r\n# hers\r\ntitle: El ancla\r\nx-vivarium-role: Peso\r\n---\r\n\r\nAguanta.\r\n";
    put(&work, "archive/notas/la-red.md", new)?;
    put(&work, "archive/notas/el-ancla.md", old)?;
    let found = proposal(&engine)?.ok_or("no proposal")?;
    engine.bring_archived_roots(WORK, &found.fingerprint)?;
    assert_eq!(
        fs::read_to_string(work.join("roots/motifs/la-red.md"))?,
        new
    );
    assert_eq!(
        fs::read_to_string(work.join("roots/motifs/el-ancla.md"))?,
        old
    );
    Ok(())
}
