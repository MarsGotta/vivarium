//! The labels an author puts in her own files, and the guesses made when she puts none, on the fixture
//! "labelled-space": invented text only, with the shapes of a folder like hers. An explicit label always
//! wins over what the names suggest.

use std::collections::BTreeMap;
use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::time::{Duration, Instant};

use crate::base::locks;
use crate::bring_in::api::tests::migration_real::{copy, files, git, text};
use crate::bring_in::migration::{
    self, FileDecision, GroupDecision, ItemFieldKind, MigrationStage,
};
use crate::engine::Engine;

type Test = Result<(), Box<dyn Error>>;

const FOLDER: &str = "noria";

pub(crate) fn started(
    fixture: &str,
) -> Result<(tempfile::TempDir, PathBuf, Engine), Box<dyn Error>> {
    let dir = tempfile::tempdir()?;
    let space = fs::canonicalize(dir.path())?;
    copy(
        &Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../fixtures")
            .join(fixture),
        &space,
    )?;
    if !space.join("vivarium.yml").exists() {
        fs::write(space.join("vivarium.yml"), "vivarium: 1\n")?;
    }
    git(&space, &["init", "-q", "-b", "main"])?;
    git(&space, &["add", "-A"])?;
    git(&space, &["commit", "-q", "-m", "Prepared space"])?;
    let (events, _inbox) = mpsc::channel();
    let engine = Engine::start(events, || "2026-12-11T10:00:00+01:00".to_owned())?;
    engine.open_space(&space);
    Ok((dir, space, engine))
}

/// Waits for the conversion of a folder to end: its record says so, and the thread that converted it is done with it.
pub(crate) fn wait_until_done(engine: &Engine, folder: &str) -> Test {
    // Only a guard against a hang: a conversion saves a version of the whole folder, which takes long on a busy Mac.
    let deadline = Instant::now() + Duration::from_secs(300);
    while engine.migration(folder)?.stage != MigrationStage::Done
        || locks::lock(&engine.migrating).contains(folder)
    {
        assert!(Instant::now() < deadline, "{folder} never ended");
        std::thread::sleep(Duration::from_millis(50));
    }
    Ok(())
}

/// The deterministic proposal, every group accepted and the conversion applied.
pub(crate) fn converted(engine: &Engine, space: &Path, folder: &str) -> Test {
    {
        let mut state = engine.state();
        migration::start_proposal(&mut state.store, space, folder, &engine.kit)?;
        migration::finish_proposal(&mut state.store, space, folder)?;
    }
    for file in engine.migration(folder)?.unreadable {
        engine.decide_migration_file(folder, &file.path, Some(FileDecision::Archive))?;
    }
    for group in &engine.migration(folder)?.groups {
        engine.decide_migration_group(folder, group.kind, GroupDecision::Accepted)?;
    }
    assert_eq!(engine.apply_migration(folder)?, None);
    wait_until_done(engine, folder)
}

fn novel() -> Result<BTreeMap<String, Vec<u8>>, Box<dyn Error>> {
    let (_dir, space, engine) = started("labelled-space")?;
    converted(&engine, &space, FOLDER)?;
    files(&space)
}

fn roots(files: &BTreeMap<String, Vec<u8>>, kind: &str) -> Vec<String> {
    let prefix = format!("{FOLDER}/roots/{kind}/");
    files
        .keys()
        .filter_map(|path| path.strip_prefix(&prefix))
        .map(str::to_owned)
        .collect()
}

#[test]
fn a_label_says_what_a_file_is_and_nothing_else_the_names_say_decides_it() -> Test {
    let files = novel()?;
    // Relationship by label, with its two names; the secret with who knows it and who does not.
    // Two files say the same relationship, between Lena and Saúl: it is one root, with both after one another.
    let barca = text(&files, "noria/roots/relationships/lena-y-saul.md")?;
    assert!(barca.contains("type: Relationship\n"));
    assert!(!files.contains_key("noria/roots/relationships/lo-de-la-barca.md"));
    assert!(barca.contains(
        "- value:\n          - ../characters/lena-vidal.md\n          - ../characters/saul-roca.md\n"
    ));
    assert!(barca.contains("Lo que se hundió entre los dos."));
    let deuda = text(&files, "noria/roots/secrets/la-deuda-de-la-barca.md")?;
    assert!(deuda.contains("- who: ../characters/lena-vidal.md\n        value: knows\n"));
    assert!(deuda.contains("- who: ../characters/marta-beltran.md\n        value: not-yet\n      - who: ../characters/saul-roca.md\n        value: not-yet\n"));
    assert!(!deuda.contains("not-known-by"));
    // A place with its aliases.
    let faro = text(&files, "noria/roots/places/el-faro.md")?;
    assert!(
        faro.contains("type: Place\n")
            && faro.contains("la torre")
            && faro.contains("el faro viejo")
    );
    // Ignored: no root, no archive, still where it was.
    assert!(
        !files
            .keys()
            .any(|path| path.contains("apuntes") && path.starts_with("noria/roots"))
    );
    assert!(files.contains_key("noria/biblia/07-apuntes.md"));
    Ok(())
}

#[test]
fn a_pair_of_known_characters_is_a_relationship_and_its_file_is_that_relationships_body() -> Test {
    let files = novel()?;
    let relations = roots(&files, "relationships");
    // «Lena y Saúl», the file of the bible: the relationship, not a character.
    assert!(
        relations.contains(&"lena-y-saul.md".to_owned()),
        "{relations:?}"
    );
    assert!(!roots(&files, "characters").contains(&"lena-y-saul.md".to_owned()));
    let pair = text(&files, "noria/roots/relationships/lena-y-saul.md")?;
    assert!(pair.contains("Dos hermanos que se quieren"));
    assert!(pair.contains(
        "- value:\n          - ../characters/lena-vidal.md\n          - ../characters/saul-roca.md\n"
    ));
    // «Lena y Marta», a section of the cast.
    assert!(relations.contains(&"lena-y-marta.md".to_owned()));
    assert!(!roots(&files, "characters").contains(&"lena-y-marta.md".to_owned()));
    Ok(())
}

#[test]
fn a_section_marker_says_what_its_section_is() -> Test {
    let files = novel()?;
    let characters = roots(&files, "characters");
    // «personajes»: every row of the table is a character, with its columns as fields.
    assert!(
        characters.contains(&"don-ezequiel.md".to_owned()),
        "{characters:?}"
    );
    let pili = text(&files, "noria/roots/characters/la-pili.md")?;
    assert!(
        pili.contains("**Oficio.** Pescadera") && pili.contains("**Dónde vive.** Frente al faro")
    );
    assert!(!characters.contains(&"los-vecinos.md".to_owned()));
    // «relación entre=…»: a relationship between the two, and «referencia»: a reference.
    let gemelos = text(&files, "noria/roots/relationships/lena-y-marta.md")?;
    assert!(
        gemelos.contains("Se conocen de niñas")
            && gemelos.contains("Dos nombres para una misma historia.")
    );
    assert!(gemelos.contains(
        "- value:\n          - ../characters/lena-vidal.md\n          - ../characters/marta-beltran.md\n"
    ));
    assert!(roots(&files, "references").contains(&"lo-que-ha-pasado.md".to_owned()));
    // «ignorar»: the section makes no root, but the original is archived whole.
    assert!(!roots(&files, "characters").contains(&"notas-de-trabajo.md".to_owned()));
    assert!(!roots(&files, "references").contains(&"notas-de-trabajo.md".to_owned()));
    assert!(files.contains_key("noria/archive/biblia/08-reparto.md"));
    Ok(())
}

#[test]
fn a_label_after_a_paragraph_of_its_section_still_says_what_the_section_is() -> Test {
    let (_dir, space, engine) = started("labelled-space")?;
    let cast = space.join(FOLDER).join("biblia/08-reparto.md");
    let before = fs::read_to_string(&cast)?;
    fs::write(
        &cast,
        format!(
            "{before}\n## En el segundo invierno\n\n**Aviso.** Manda la escaleta.\n<!-- vivarium: referencia -->\n\nLo decidido para cada vecino.\n\n| Personaje | Decidido |\n| --- | --- |\n| Marta Beltrán | Se queda en el puerto |\n| Lena Vidal | Vuelve a la barca |\n"
        ),
    )?;
    converted(&engine, &space, FOLDER)?;
    let files = files(&space)?;
    let name = "en-el-segundo-invierno.md".to_owned();
    assert!(!roots(&files, "characters").contains(&name));
    let root = text(&files, &format!("noria/roots/references/{name}"))?;
    assert!(root.contains("type: Reference\n"), "{root}");
    assert!(
        root.contains("**Aviso.** Manda la escaleta.")
            && root.contains("Lo decidido para cada vecino."),
        "{root}"
    );
    // As with a label right under the heading, what its table says of a character is in her own file.
    let marta = text(&files, "noria/roots/characters/marta-beltran.md")?;
    assert!(
        marta.contains("## En el segundo invierno")
            && marta.contains("**Decidido.** Se queda en el puerto"),
        "{marta}"
    );
    Ok(())
}

#[test]
fn the_state_of_each_part_comes_from_the_words_and_the_dates_of_the_guide() -> Test {
    let files = novel()?;
    let part = |chapter: &str, n: u32| {
        let name = format!("noria/branches/ep1-la-llegada/{chapter}/part-{n}.md");
        text(&files, &name)
    };
    let one = part("ch-01-lena", 1)?;
    assert!(
        one.contains("status: stable\n") && one.contains("x-vivarium-published: 2026-11-20\n"),
        "{one}"
    );
    let two = part("ch-01-lena", 2)?;
    assert!(
        two.contains("status: scheduled\n") && two.contains("x-vivarium-planned: 2026-12-13\n")
    );
    let three = part("ch-02-marta", 1)?;
    assert!(three.contains("status: approved\n") && !three.contains("planned"));
    let four = part("ch-02-marta", 2)?;
    assert!(four.contains("status: draft\n"));
    Ok(())
}

#[test]
fn a_comment_under_a_chapter_says_who_tells_it_and_a_note_comment_leaves_the_prose() -> Test {
    let files = novel()?;
    let chapter = text(
        &files,
        "noria/branches/ep1-la-llegada/ch-02-marta/branch.md",
    )?;
    assert!(
        chapter.contains("x-vivarium-point-of-view: \"/roots/characters/marta-beltran.md\""),
        "{chapter}"
    );
    assert!(!chapter.contains("acortar el principio"));
    let notes = text(&files, "noria/branches/ep1-la-llegada/notes.md")?;
    assert!(notes.contains("acortar el principio") && !notes.contains("<!--"));
    Ok(())
}

#[test]
fn the_retired_list_says_what_each_entry_is_and_who_it_is_about() -> Test {
    let files = novel()?;
    let knowledge: Vec<&String> = files
        .keys()
        .filter(|path| path.starts_with("noria/notebook/knowledge/"))
        .collect();
    assert_eq!(knowledge.len(), 1, "{knowledge:?}");
    let entry = text(&files, knowledge[0])?;
    assert!(
        entry.contains("**Quién.** Saúl. **Hasta.** episodio 3."),
        "{entry}"
    );
    assert!(
        files
            .keys()
            .any(|path| path.starts_with("noria/notebook/revisions/"))
    );
    assert!(
        files
            .keys()
            .any(|path| path.starts_with("noria/notebook/decisions/"))
    );
    Ok(())
}

#[test]
fn arco_grupo_and_motivo_are_the_kits_types_and_fall_back_to_a_reference_when_a_kit_has_none()
-> Test {
    let files = novel()?;
    let arc = text(&files, "noria/roots/arcs/la-deuda-se-paga.md")?;
    assert!(arc.contains("type: Arc\n") && arc.contains("Lena pasa de esconder a confesar."));
    // The narrative kit declares a group and a motif (the author's decision of 20 December 2026):
    // they come in as those, with their text untouched.
    let group = text(&files, "noria/roots/groups/las-gaviotas.md")?;
    assert!(group.contains("type: Group\n"), "{group}");
    let motif = text(&files, "noria/roots/motifs/la-sal.md")?;
    assert!(motif.contains("type: Motif\n"), "{motif}");
    assert!(motif.contains("Vuelve en cada escena."), "{motif}");
    Ok(())
}

#[test]
fn the_proposal_says_what_a_label_became_and_when_it_came_in_as_a_reference_for_want_of_a_type()
-> Test {
    let (_dir, space, engine) = started("labelled-space")?;
    {
        let mut state = engine.state();
        migration::start_proposal(&mut state.store, &space, FOLDER, &engine.kit)?;
        migration::finish_proposal(&mut state.store, &space, FOLDER)?;
    }
    let view = engine.migration(FOLDER)?;
    let note = |name: &str| -> Option<String> {
        view.groups
            .iter()
            .flat_map(|group| &group.items)
            .find(|item| item.name == name)?
            .fields
            .iter()
            .find(|field| field.kind == ItemFieldKind::Note)
            .map(|field| field.value.clone())
    };
    assert_eq!(note("La sal").as_deref(), Some("Raíz · Motivo"));
    assert_eq!(note("Las gaviotas").as_deref(), Some("Raíz · Grupo"));
    assert_eq!(note("La deuda se paga").as_deref(), Some("Raíz · Arco"));
    Ok(())
}

#[test]
fn a_note_of_the_graph_is_an_arc_only_when_it_is_one_characters_arc() -> Test {
    let files = novel()?;
    let arcs = roots(&files, "arcs");
    // The arc of Lena names one character; the overview and the thread nobody owns stay references.
    assert!(
        arcs.contains(&"el-arco-de-lena-de-esconder-a-confesar.md".to_owned()),
        "{arcs:?}"
    );
    assert_eq!(arcs.len(), 2, "{arcs:?}");
    let references = roots(&files, "references");
    for kept in [
        "planteamiento-nudo-y-desenlace.md",
        "quien-manda-en-el-puerto.md",
    ] {
        assert!(references.contains(&kept.to_owned()), "{kept}");
    }
    Ok(())
}
