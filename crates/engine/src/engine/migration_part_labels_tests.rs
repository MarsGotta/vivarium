//! What a folder says in its own words about where each part stands, what opens a part, and who a list
//! of names stands for: all of it on a copy of the "labelled-space" fixture with invented text, changed
//! in a temporary folder.

use std::collections::BTreeMap;
use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::mpsc;

use super::Engine;
use super::migration_labels_tests::wait_until_done;
use super::migration_real_tests::{copy, files, git, text};
use crate::migration::{FileDecision, GroupDecision};

type Test = Result<(), Box<dyn Error>>;

const FOLDER: &str = "noria";

/// Writes each file of `edits` in the space, over the one that is there or new.
fn write_over(space: &Path, edits: &[(&str, &str)]) -> Test {
    for (rel, body) in edits {
        let path = space.join(rel);
        fs::create_dir_all(path.parent().ok_or("a parent")?)?;
        fs::write(path, body)?;
    }
    Ok(())
}

/// The fixture with some files written over, as a space under git.
fn prepared(edits: &[(&str, &str)]) -> Result<(tempfile::TempDir, PathBuf), Box<dyn Error>> {
    let dir = tempfile::tempdir()?;
    let space: PathBuf = fs::canonicalize(dir.path())?;
    copy(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/labelled-space"),
        &space,
    )?;
    write_over(&space, edits)?;
    git(&space, &["init", "-q", "-b", "main"])?;
    git(&space, &["add", "-A"])?;
    git(&space, &["commit", "-q", "-m", "Prepared space"])?;
    Ok((dir, space))
}

/// The deterministic proposal of the folder, with what cannot be read archived and every group accepted.
fn accepted(engine: &Engine, space: &Path) -> Test {
    {
        let mut state = super::lock(&engine.state);
        crate::migration::start_proposal(&mut state.store, space, FOLDER, &engine.kit)?;
        crate::migration::finish_proposal(&mut state.store, space, FOLDER)?;
    }
    for file in engine.migration(FOLDER)?.unreadable {
        engine.decide_migration_file(FOLDER, &file.path, Some(FileDecision::Archive))?;
    }
    for group in &engine.migration(FOLDER)?.groups {
        engine.decide_migration_group(FOLDER, group.kind, GroupDecision::Accepted)?;
    }
    Ok(())
}

/// The fixture with some files written over, brought in with the deterministic proposal, every group
/// accepted.
fn converted(edits: &[(&str, &str)]) -> Result<BTreeMap<String, Vec<u8>>, Box<dyn Error>> {
    let (_dir, space) = prepared(edits)?;
    let (events, _inbox) = mpsc::channel();
    let engine = Engine::start(events, || "2026-12-11T10:00:00+01:00".to_owned())?;
    engine.open_space(&space);
    accepted(&engine, &space)?;
    assert_eq!(engine.apply_migration(FOLDER)?, None);
    wait_until_done(&engine, FOLDER)?;
    files(&space)
}

/// Whether a text holds every one of the words.
fn says(text: &str, words: &[&str]) -> bool {
    words.iter().all(|word| text.contains(word))
}

const EPISODE: &str = "# Episodio 1 · La llegada\n\nPlan del episodio.\n\n## Víspera · Saúl\n\n> **Lo que mueve.** Saúl llega de noche.\n\nSaúl desembarca.\n\n## Capítulo 1 · Lena\n\nLena sube al muelle.\n\n### Parte I\n\n<!-- nota: Publicada el 20 de noviembre. -->\n\n> Inventado, por confirmar: la bufanda.\n\n> Partida en tres el 12 de diciembre.\n>\n> Sigue la misma nota.\n\nEl agua estaba quieta.\n\n> Dijo la carta: vuelve.\n\nFin de la parte.\n\n### Parte II\n\nSaúl la esperaba.\n\n## Capítulo 2 · Marta\n\n> Tercera vuelta del 11 de diciembre.\n\nMarta barre.\n\n### Parte I\n\nBarría el muelle.\n\n### Parte II\n\nLo vio todo.\n";

const GUIDE: &str = "# Noria: manuscrito\n\n## Estado de los capítulos\n\n| Parte | Episodio | Punto de vista | Estado | Fecha | Notas |\n| --- | --- | --- | --- | --- | --- |\n| Víspera 1 | 1 · La llegada | Saúl Roca | publicada | 15 nov 2026 | Suelta |\n| Capítulo 1 (I) | 1 · La llegada | Lena Vidal | publicada | 20 nov 2026 | |\n| Capítulo 1 (II) | 1 · La llegada | Lena Vidal | programada | 13 dic 2026 | |\n| Capítulo 2 (I) | 1 · La llegada | Marta Beltrán | aprobada | | |\n| Capítulo 2 (II) | 1 · La llegada | Marta Beltrán | borrador | 14 dic 2026 | |\n";

/// A table that only says a state for each whole chapter, in another file.
const OLD_TABLE: &str = "# Plan\n\n| Cap. | Estado |\n| --- | --- |\n| 1 | Borrador |\n| 2 | Publicada el 2026-01-01 |\n";

fn branch(files: &BTreeMap<String, Vec<u8>>, name: &str) -> Result<String, Box<dyn Error>> {
    text(files, &format!("noria/branches/ep1-la-llegada/{name}"))
}

#[test]
fn a_table_with_one_row_for_each_part_says_where_each_stands_and_who_tells_it() -> Test {
    let files = converted(&[
        ("noria/manuscrito/ep1-la-llegada.md", EPISODE),
        ("noria/manuscrito/00-guia-y-estado.md", GUIDE),
        ("noria/plan-de-publicacion.md", OLD_TABLE),
    ])?;
    let eve = branch(&files, "eve-saul.md")?;
    let saul = "x-vivarium-point-of-view: \"/roots/characters/saul-roca.md\"";
    assert!(
        says(
            &eve,
            &[
                "status: stable\n",
                "x-vivarium-published: 2026-11-15\n",
                saul
            ]
        ),
        "{eve}"
    );
    let one = branch(&files, "ch-01-lena/part-1.md")?;
    let lena = "point-of-view: \"/roots/characters/lena-vidal.md\"";
    assert!(
        says(
            &one,
            &[
                "status: stable\n",
                "x-vivarium-published: 2026-11-20\n",
                lena
            ]
        ),
        "{one}"
    );
    let two = branch(&files, "ch-01-lena/part-2.md")?;
    assert!(
        says(
            &two,
            &["status: scheduled\n", "x-vivarium-planned: 2026-12-13\n"]
        ),
        "{two}"
    );
    Ok(())
}

#[test]
fn an_approved_part_is_approved_and_a_draft_stays_one_whatever_day_it_is_due() -> Test {
    let files = converted(&[
        ("noria/manuscrito/ep1-la-llegada.md", EPISODE),
        ("noria/manuscrito/00-guia-y-estado.md", GUIDE),
    ])?;
    let three = branch(&files, "ch-02-marta/part-1.md")?;
    assert!(three.contains("status: approved\n"), "{three}");
    let four = branch(&files, "ch-02-marta/part-2.md")?;
    assert!(says(&four, &["status: draft\n"]) && !four.contains("planned"));
    Ok(())
}

#[test]
fn the_table_of_parts_wins_over_a_table_of_chapters_and_the_file_name_does_not_matter() -> Test {
    // The same table in a file nobody would call a guide.
    let files = converted(&[
        ("noria/manuscrito/ep1-la-llegada.md", EPISODE),
        ("noria/manuscrito/00-guia-y-estado.md", "# Guía\n"),
        ("noria/apuntes-sueltos.md", GUIDE),
        ("noria/plan-de-publicacion.md", OLD_TABLE),
    ])?;
    let one = branch(&files, "ch-01-lena/part-1.md")?;
    assert!(one.contains("status: stable\n"), "{one}");
    Ok(())
}

#[test]
fn a_quotation_that_opens_a_part_is_a_note_whatever_it_says_and_a_later_one_stays() -> Test {
    let files = converted(&[("noria/manuscrito/ep1-la-llegada.md", EPISODE)])?;
    let eve = branch(&files, "eve-saul.md")?;
    assert!(!eve.contains("Lo que mueve") && eve.contains("Saúl desembarca."));
    let part = branch(&files, "ch-01-lena/part-1.md")?;
    assert!(!part.contains("Inventado") && !part.contains("Partida en tres"));
    assert!(!part.contains("Sigue la misma nota") && !part.contains("nota:"));
    assert!(part.contains("El agua estaba quieta.") && part.contains("> Dijo la carta: vuelve."));
    let chapter = branch(&files, "ch-02-marta/branch.md")?;
    assert!(!chapter.contains("Tercera vuelta"));
    Ok(())
}

#[test]
fn the_quotations_taken_out_of_the_text_are_kept_whole_in_the_notes() -> Test {
    let files = converted(&[("noria/manuscrito/ep1-la-llegada.md", EPISODE)])?;
    let notes = branch(&files, "notes.md")?;
    for kept in [
        "> **Lo que mueve.** Saúl llega de noche.",
        "Inventado, por confirmar: la bufanda.",
        "Partida en tres el 12 de diciembre.",
        "Sigue la misma nota.",
        "Tercera vuelta del 11 de diciembre.",
        "<!-- nota: Publicada el 20 de noviembre. -->",
    ] {
        assert!(notes.contains(kept), "{kept}\n{notes}");
    }
    assert!(!notes.contains("Dijo la carta"));
    Ok(())
}

const CAST: &str = "# Reparto\n\nQuién hay en el puerto.\n\n## Marta Beltrán\n\nBarre el muelle y lo ve todo.\n\n## Los habituales\n<!-- vivarium: personajes -->\n\n| Nombre | Oficio |\n| --- | --- |\n| Don Ezequiel | Prestamista |\n| Lena y Saúl | Hermanos del muelle |\n| Lena, Marta y Saúl | Las tres barcas |\n\n## Los gemelos del muelle\n<!-- vivarium: relación entre=Lena Vidal, Marta Beltrán -->\n\nDos nombres para una misma historia.\n";

const OUTLINE: &str = "# Escaleta\n\n## Los hilos, de un vistazo\n\n| Quién | Su recorrido | Llega por |\n| --- | --- | --- |\n| Lena | Sube al muelle (1) | Marta |\n| Lena y Marta | Se conocen de niñas (1) | Saúl |\n| El pueblo | Mira (1) | Las dos |\n";

#[test]
fn a_name_that_lists_known_characters_is_never_a_person() -> Test {
    let files = converted(&[
        ("noria/biblia/08-reparto.md", CAST),
        ("noria/biblia/12-escaleta.md", OUTLINE),
    ])?;
    let characters: Vec<&String> = files
        .keys()
        .filter(|path| path.starts_with("noria/roots/characters/"))
        .collect();
    for path in &characters {
        assert!(
            !path.contains("-y-") && !path.contains("tres"),
            "a person made of a list of names: {path}"
        );
    }
    assert!(
        files
            .keys()
            .any(|path| path == "noria/roots/characters/don-ezequiel.md")
    );
    // Two of them are the relationship between them: the one the files already made, to which the row
    // only links, and no second relationship is made for it.
    let between = |path: &str| {
        text(&files, path)
            .is_ok_and(|body| body.contains("lena-vidal.md") && body.contains("saul-roca.md"))
    };
    let relations: Vec<&String> = files
        .keys()
        .filter(|path| path.starts_with("noria/roots/relationships/") && between(path))
        .collect();
    assert_eq!(relations.len(), 2, "{relations:?}");
    let row = text(&files, "noria/roots/references/lena-y-saul.md")?;
    assert!(
        row.contains("Hermanos del muelle") && row.contains("x-vivarium-relation:"),
        "{row}"
    );
    assert!(!row.contains("x-vivarium-between"));
    // Three are not a person nor a relationship: the row stays in the file that is archived whole.
    assert!(files.contains_key("noria/archive/biblia/08-reparto.md"));
    assert!(
        !files
            .keys()
            .any(|path| path.starts_with("noria/roots/") && path.contains("barcas"))
    );
    // The Escaleta keeps its text, byte for byte, and makes no one.
    assert!(text(&files, "noria/outline.md")?.ends_with(OUTLINE));
    Ok(())
}
