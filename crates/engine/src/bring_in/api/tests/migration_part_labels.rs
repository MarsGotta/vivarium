//! What a folder says in its own words about where each part stands, what opens a part, and who a list
//! of names stands for: all of it on a copy of the "labelled-space" fixture with invented text, changed
//! in a temporary folder.

use std::collections::BTreeMap;
use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::mpsc;

use crate::bring_in::api::tests::migration_labels::wait_until_done;
use crate::bring_in::api::tests::migration_real::{copy, files, git, text};
use crate::bring_in::migration::{self, FileDecision, GroupDecision};
use crate::engine::Engine;
use crate::library::settings::TextSettings;
use crate::store::{self, Moment};

type Test = Result<(), Box<dyn Error>>;

pub(crate) const FOLDER: &str = "noria";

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
pub(crate) fn prepared(
    edits: &[(&str, &str)],
) -> Result<(tempfile::TempDir, PathBuf), Box<dyn Error>> {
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
pub(crate) fn accepted(engine: &Engine, space: &Path) -> Test {
    {
        let mut state = engine.state();
        migration::start_proposal(&mut state.store, space, FOLDER, &engine.kit)?;
        migration::finish_proposal(&mut state.store, space, FOLDER)?;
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
pub(crate) fn brought(
    edits: &[(&str, &str)],
) -> Result<(tempfile::TempDir, PathBuf), Box<dyn Error>> {
    brought_with(edits, &[])
}

/// The same, with `late` files written after the space's first commit: never part of it.
fn brought_with(
    edits: &[(&str, &str)],
    late: &[(&str, &str)],
) -> Result<(tempfile::TempDir, PathBuf), Box<dyn Error>> {
    let (dir, space) = prepared(edits)?;
    write_over(&space, late)?;
    let (events, _inbox) = mpsc::channel();
    let engine = Engine::start(events, || "2026-12-11T10:00:00+01:00".to_owned())?;
    engine.open_space(&space);
    accepted(&engine, &space)?;
    assert_eq!(engine.apply_migration(FOLDER)?, None);
    wait_until_done(&engine, FOLDER)?;
    Ok((dir, space))
}

pub(crate) fn converted(
    edits: &[(&str, &str)],
) -> Result<BTreeMap<String, Vec<u8>>, Box<dyn Error>> {
    let (_dir, space) = brought(edits)?;
    files(&space)
}

/// Whether a text holds every one of the words.
pub(crate) fn says(text: &str, words: &[&str]) -> bool {
    words.iter().all(|word| text.contains(word))
}

pub(crate) const EPISODE: &str = "# Episodio 1 · La llegada\n\nPlan del episodio.\n\n## Víspera · Saúl\n\n> **Lo que mueve.** Saúl llega de noche.\n\nSaúl desembarca.\n\n## Capítulo 1 · Lena\n\nLena sube al muelle.\n\n### Parte I\n\n<!-- nota: Publicada el 20 de noviembre. -->\n\n> Inventado, por confirmar: la bufanda.\n\n> Partida en tres el 12 de diciembre.\n>\n> Sigue la misma nota.\n\nEl agua estaba quieta.\n\n> Dijo la carta: vuelve.\n\nFin de la parte.\n\n### Parte II\n\nSaúl la esperaba.\n\n## Capítulo 2 · Marta\n\n> Tercera vuelta del 11 de diciembre.\n\nMarta barre.\n\n### Parte I\n\nBarría el muelle.\n\n### Parte II\n\nLo vio todo.\n";

pub(crate) const GUIDE: &str = "# Noria: manuscrito\n\n## Estado de los capítulos\n\n| Parte | Episodio | Punto de vista | Estado | Fecha | Notas |\n| --- | --- | --- | --- | --- | --- |\n| Víspera 1 | 1 · La llegada | Saúl Roca | publicada | 15 nov 2026 | Suelta |\n| Capítulo 1 (I) | 1 · La llegada | Lena Vidal | publicada | 20 nov 2026 | |\n| Capítulo 1 (II) | 1 · La llegada | Lena Vidal | programada | 13 dic 2026 | |\n| Capítulo 2 (I) | 1 · La llegada | Marta Beltrán | aprobada | | |\n| Capítulo 2 (II) | 1 · La llegada | Marta Beltrán | borrador | 14 dic 2026 | |\n";

/// A table that only says a state for each whole chapter, in another file.
const OLD_TABLE: &str = "# Plan\n\n| Cap. | Estado |\n| --- | --- |\n| 1 | Borrador |\n| 2 | Publicada el 2026-01-01 |\n";

pub(crate) fn branch(
    files: &BTreeMap<String, Vec<u8>>,
    name: &str,
) -> Result<String, Box<dyn Error>> {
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
    // Its day is the one it is due: it is kept as its planned day, and it is no more scheduled for it.
    assert!(says(
        &four,
        &["status: draft\n", "x-vivarium-planned: 2026-12-14\n"]
    ));
    Ok(())
}

#[test]
fn a_chapter_and_an_episode_whose_parts_are_all_published_are_published_on_the_last_day() -> Test {
    let all_published = GUIDE
        .replace("| scheduled |", "| publicada |")
        .replace(
            "| programada | 13 dic 2026 |",
            "| publicada | 21 nov 2026 |",
        )
        .replace("| aprobada | |", "| publicada | 22 nov 2026 |")
        .replace("| borrador | 14 dic 2026 |", "| publicada | 23 nov 2026 |");
    let files = converted(&[
        ("noria/manuscrito/ep1-la-llegada.md", EPISODE),
        ("noria/manuscrito/00-guia-y-estado.md", &all_published),
    ])?;
    let chapter = branch(&files, "ch-01-lena/branch.md")?;
    assert!(says(
        &chapter,
        &["status: stable\n", "x-vivarium-published: 2026-11-21\n"]
    ));
    let episode = branch(&files, "branch.md")?;
    assert!(says(
        &episode,
        &["status: stable\n", "x-vivarium-published: 2026-11-23\n"]
    ));
    Ok(())
}

#[test]
fn a_chapter_with_a_part_still_to_publish_is_not_published() -> Test {
    let files = converted(&[
        ("noria/manuscrito/ep1-la-llegada.md", EPISODE),
        ("noria/manuscrito/00-guia-y-estado.md", GUIDE),
    ])?;
    assert!(branch(&files, "ch-01-lena/branch.md")?.contains("status: draft\n"));
    assert!(branch(&files, "branch.md")?.contains("status: draft\n"));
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
        "Publicada el 20 de noviembre.",
    ] {
        assert!(notes.contains(kept), "{kept}\n{notes}");
    }
    assert!(!notes.contains("Dijo la carta") && !notes.contains("<!--"));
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
    // Two of them are the relationship between them: one root for the pair, whatever number of files say it.
    let between = |path: &str| {
        text(&files, path)
            .is_ok_and(|body| body.contains("lena-vidal.md") && body.contains("saul-roca.md"))
    };
    let relations: Vec<&String> = files
        .keys()
        .filter(|path| path.starts_with("noria/roots/relationships/") && between(path))
        .collect();
    assert_eq!(relations.len(), 1, "{relations:?}");
    let pair = text(&files, relations[0])?;
    assert!(says(
        &pair,
        &["Hermanos del muelle", "Lo que se hundió entre los dos."]
    ));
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

const VOICE: &str = "---\nname: voz-noria\ndescription: La voz de Noria\n---\n\n# La voz de Noria\n\nFrases cortas y sal.\n\n## Registro\n\n- **1 dic.** Primera prueba ciega.\n- **2 dic.** Prefiere el cuerpo a la emoción dicha.\n";

#[test]
fn the_voice_and_the_guide_have_one_source_and_the_originals_go_to_the_archive() -> Test {
    let files = converted(&[("skills/voz-noria/SKILL.md", VOICE)])?;
    let voice = text(&files, "voice/current/narrative.md")?;
    assert!(voice.contains("Frases cortas y sal.") && !voice.contains("Registro"));
    let log = text(&files, "voice/log.md")?;
    assert!(says(
        &log,
        &["# Registro", "Primera prueba ciega.", "Prefiere el cuerpo"]
    ));
    assert!(!files.contains_key("skills/voz-noria/SKILL.md"));
    assert!(!files.contains_key("escritura/guia-narrativa.md"));
    assert!(files.contains_key("archive/skills/voz-noria/SKILL.md"));
    assert!(files.contains_key("archive/escritura/guia-narrativa.md"));
    assert!(files.contains_key("practice/narrative-guide.md"));
    Ok(())
}

#[test]
fn texts_nothing_recognizes_are_references_and_a_readme_is_archived() -> Test {
    let files = converted(&[
        (
            "noria/mood-boards.md",
            "# Mood boards\n\nImágenes del puerto.\n",
        ),
        ("noria/README.md", "# Léeme\n\nCarpeta del puerto.\n"),
    ])?;
    let board = text(&files, "noria/roots/references/mood-boards.md")?;
    assert!(board.contains("type: Reference") && board.contains("Imágenes del puerto."));
    assert!(files.contains_key("noria/archive/mood-boards.md"));
    assert!(files.contains_key("noria/archive/README.md"));
    assert!(
        !files
            .keys()
            .any(|path| path.contains("roots/references/readme"))
    );
    Ok(())
}

#[test]
fn the_space_tracks_every_file_of_the_author_and_leaves_empty_folders_behind() -> Test {
    let (_dir, space) = brought_with(
        &[],
        &[
            ("noria/.continuidad/lock", "1"),
            ("noria/.continuidad/estado.txt", "ok"),
        ],
    )?;
    let ignore = fs::read_to_string(space.join(".gitignore"))?;
    assert!(ignore.contains(".DS_Store") && ignore.contains("lock"));
    // What lives under `.vivarium/` is hers: only the caches it can rebuild are ignored.
    assert!(!ignore.contains(".vivarium"));
    let tracked = git(&space, &["ls-files"])?;
    for kept in ["AGENTS.md", "marca/guia.md", "redes/plan.md", ".gitignore"] {
        assert!(
            tracked.lines().any(|line| line == kept),
            "{kept} is not tracked"
        );
    }
    assert!(!tracked.contains(".continuidad/lock"));
    assert!(tracked.contains("noria/.continuidad/estado.txt"));
    let empty = git(&space, &["status", "--porcelain", "--", ".", ":!.vivarium"])?;
    assert_eq!(empty.trim(), "");
    assert!(!space.join("noria/manuscrito").exists() && !space.join("noria/grafo").exists());
    Ok(())
}

const SAUL_NOTE: &str = "---\ntype: Personaje\ntitle: \"Saúl Roca\"\ndescription: \"Llegó con la marea.\"\nvivarium:\n  alias: [Saúl, el hermano]\n---\n\n# Saúl Roca\n\nPrimera línea del nodo.\n\nSegunda línea del nodo, más larga que la descripción.\n";

const CAST_WITH_SAUL: &str = "# Reparto\n\n## Saúl Roca\n\nLo que dice el reparto de Saúl.\n";

#[test]
fn every_source_of_a_character_is_one_root_and_a_graph_note_brings_its_whole_text() -> Test {
    let files = converted(&[
        ("noria/grafo/personajes/saul.md", SAUL_NOTE),
        ("noria/biblia/08-reparto.md", CAST_WITH_SAUL),
    ])?;
    let characters: Vec<&String> = files
        .keys()
        .filter(|path| path.starts_with("noria/roots/characters/saul"))
        .collect();
    assert_eq!(characters.len(), 1, "{characters:?}");
    let saul = text(&files, "noria/roots/characters/saul-roca.md")?;
    assert!(says(
        &saul,
        &[
            "Su hermano. Llegó con la marea y no dice por qué.",
            "Lo que dice el reparto de Saúl.",
            "Llegó con la marea.",
            "Segunda línea del nodo",
        ]
    ));
    // Each other source comes after the first, under the name of its file, and is a source of the root.
    assert!(says(
        &saul,
        &[
            "**Del archivo «biblia/08-reparto.md»**",
            "**Del archivo «grafo/personajes/saul.md»**"
        ]
    ));
    assert_eq!(saul.matches("- resource:").count(), 3);
    assert!(says(&saul, &["el hermano"]));
    Ok(())
}

const RELATIONS: &str = "---\ntype: Relaciones\ntitle: \"Relaciones\"\n---\n\n# Relaciones\n\n## Las parejas\n\n### Lena y Marta\n\nSe conocen de niñas y no se lo dicen.\n\n### Lena, Marta y Saúl\n\nLos tres, en la barca.\n\n### Lena y Saúl\n\nHermanos.\n\n## Quién sabe qué, hoy\n\n| Secreto | Lo saben | No lo saben |\n| --- | --- | --- |\n| La deuda de la barca | Lena | Saúl y Marta |\n| El nombre de la barca | Todos | Nadie |\n";

#[test]
fn the_sections_of_a_file_of_relationships_are_each_pair_once_and_its_table_is_secrets() -> Test {
    let files = converted(&[
        ("noria/biblia/07-apuntes.md", "# Apuntes\n"),
        ("noria/biblia/12-relaciones.md", RELATIONS),
    ])?;
    let pairs: Vec<&String> = files
        .keys()
        .filter(|path| {
            path.starts_with("noria/roots/relationships/") && path.contains("lena-y-marta")
        })
        .collect();
    assert_eq!(pairs.len(), 1, "one relationship for the pair: {pairs:?}");
    let pair = text(&files, pairs[0])?;
    assert!(says(
        &pair,
        &[
            "Se conocen de niñas y no se lo dicen.",
            "Se conocen de niñas."
        ]
    ));
    // Three names are not a relationship: a reference, and no person.
    assert!(files.contains_key("noria/roots/references/lena-marta-y-saul.md"));
    assert!(
        !files
            .keys()
            .any(|path| path.starts_with("noria/roots/characters/lena-marta"))
    );
    // The table is not copied to the notebook: each row is a Secret root, and the view of who knows what is
    // computed from them.
    assert!(!files.contains_key("noria/notebook/knowledge/la-deuda-de-la-barca.md"));
    let debt = text(&files, "noria/roots/secrets/la-deuda-de-la-barca.md")?;
    assert!(
        says(
            &debt,
            &[
                "type: Secret",
                "holds: who-knows",
                "value: knows",
                "value: not-yet"
            ]
        ),
        "{debt}"
    );
    assert!(files.contains_key("noria/roots/secrets/el-nombre-de-la-barca.md"));
    // The file is archived whole, and nothing is lost of it.
    assert!(files.contains_key("noria/archive/biblia/12-relaciones.md"));
    Ok(())
}

const KNOWING: &str = "---\ntype: Relaciones\ntitle: \"Relaciones\"\n---\n\n# Relaciones\n\n## Las parejas\n\n### Lena y Saúl\n\nHermanos.\n\n## Quién sabe qué, hoy\n\n| Secreto | Lo saben | No lo saben |\n| --- | --- | --- |\n| La llave del faro | Lena, desde el capítulo 2. Se lo calla a Marta y Saúl | Marta; Saúl lo sospecha |\n| La carta del farero | Lena y Saúl | Marta |\n";

#[test]
fn a_cell_that_says_more_than_names_keeps_its_words_and_makes_nobody_know() -> Test {
    let files = converted(&[
        ("noria/biblia/07-apuntes.md", "# Apuntes\n"),
        ("noria/biblia/12-relaciones.md", KNOWING),
    ])?;
    let key = text(&files, "noria/roots/secrets/la-llave-del-faro.md")?;
    assert!(
        !key.contains("known-by"),
        "a sentence is not a list of who knows: {key}"
    );
    assert!(says(
        &key,
        &[
            "**Lo saben.** Lena, desde el capítulo 2. Se lo calla a Marta y Saúl",
            "**No lo saben.** Marta; Saúl lo sospecha",
        ]
    ));
    let letter = text(&files, "noria/roots/secrets/la-carta-del-farero.md")?;
    assert!(says(
        &letter,
        &[
            "- who: ../characters/lena-vidal.md\n        value: knows\n",
            "- who: ../characters/saul-roca.md\n        value: knows\n",
            "- who: ../characters/marta-beltran.md\n        value: not-yet\n",
        ]
    ));
    assert!(
        !letter.contains("**Lo saben.**"),
        "what the fields say is not said twice: {letter}"
    );
    Ok(())
}

const RULES_GUIDE: &str = "# Noria: manuscrito\n\n## Reglas ya decididas\n\n| Regla | Decisión |\n| --- | --- |\n| Narrador | Tercera persona, desde Lena (decidido el 11 de diciembre de 2026) |\n| Agua | Motivo de firma |\n";

#[test]
fn the_rules_a_guide_says_are_decided_are_the_works_decisions() -> Test {
    let files = converted(&[("noria/manuscrito/00-guia-y-estado.md", RULES_GUIDE)])?;
    let narrator = text(&files, "noria/notebook/decisions/narrador.md")?;
    assert!(says(
        &narrator,
        &[
            "type: Decision",
            "Tercera persona, desde Lena",
            "2026-12-11",
            "decidida"
        ]
    ));
    assert!(files.contains_key("noria/notebook/decisions/agua.md"));
    Ok(())
}

const NESTED: &str = "# Reparto\n\n## Los vecinos\n<!-- vivarium: personajes -->\n\n| Nombre | Oficio |\n| --- | --- |\n| Don Ezequiel | Prestamista |\n\n### Los sitios que pisan\n<!-- vivarium: referencia -->\n\n| Sitio | Quién |\n| --- | --- |\n| La lonja | Pili |\n\nDonde se juntan por la tarde.\n";

#[test]
fn a_labelled_section_inside_a_labelled_section_is_honoured_and_is_not_part_of_the_outer_one()
-> Test {
    let files = converted(&[("noria/biblia/08-reparto.md", NESTED)])?;
    let characters: Vec<&String> = files
        .keys()
        .filter(|path| path.starts_with("noria/roots/characters/"))
        .collect();
    assert!(
        characters
            .iter()
            .any(|path| path.ends_with("/don-ezequiel.md"))
    );
    assert!(
        !characters.iter().any(|path| path.ends_with("/la-lonja.md")),
        "{characters:?}"
    );
    let sites = text(&files, "noria/roots/references/los-sitios-que-pisan.md")?;
    assert!(says(
        &sites,
        &[
            "type: Reference",
            "Donde se juntan por la tarde.",
            "La lonja"
        ]
    ));
    Ok(())
}

const LENA_WITH_LINKS: &str = "---\nvivarium:\n  vinculos: [\"Saúl Roca: su hermano\", \"Marta: la ve a diario\", \"Nadie Conocido: no existe\"]\n---\n\n# Lena Vidal\n\nPatrona de la barca.\n";

#[test]
fn the_links_a_root_declares_go_to_the_roots_they_name_and_what_nothing_answers_to_is_reported()
-> Test {
    let (_dir, space) = prepared(&[("noria/biblia/01-lena-vidal.md", LENA_WITH_LINKS)])?;
    let (events, _inbox) = mpsc::channel();
    let engine = Engine::start(events, || "2026-12-11T10:00:00+01:00".to_owned())?;
    engine.open_space(&space);
    accepted(&engine, &space)?;
    assert_eq!(engine.apply_migration(FOLDER)?, None);
    wait_until_done(&engine, FOLDER)?;
    let files = files(&space)?;
    let lena = text(&files, "noria/roots/characters/lena-vidal.md")?;
    assert!(says(
        &lena,
        &[
            "with: /roots/characters/saul-roca.md\n    labels:\n      - value: su hermano\n",
            "with: /roots/characters/marta-beltran.md\n    labels:\n      - value: la ve a diario\n",
        ]
    ));
    assert!(!lena.contains("Nadie Conocido"));
    let report = engine.migration(FOLDER)?.report.ok_or("a report")?;
    assert_eq!(report.unresolved_links, ["Lena Vidal: Nadie Conocido"]);
    Ok(())
}

const LENA_WITH_LABELS: &str = "---\nvivarium:\n  Visitantes: [Saúl Roca, Nadie Conocido]\n  dueña: Marta\n---\n\n# Lena Vidal\n\nPatrona de la barca.\n";

#[test]
fn a_label_of_the_old_folder_that_lists_people_becomes_their_labelled_links() -> Test {
    let (_dir, space) = prepared(&[("noria/biblia/01-lena-vidal.md", LENA_WITH_LABELS)])?;
    let (events, _inbox) = mpsc::channel();
    let engine = Engine::start(events, || "2026-12-11T10:00:00+01:00".to_owned())?;
    engine.open_space(&space);
    accepted(&engine, &space)?;
    assert_eq!(engine.apply_migration(FOLDER)?, None);
    wait_until_done(&engine, FOLDER)?;
    let files = files(&space)?;
    let lena = text(&files, "noria/roots/characters/lena-vidal.md")?;
    assert!(
        says(
            &lena,
            &[
                "with: /roots/characters/saul-roca.md\n    labels:\n      - value: visita\n",
                "with: /roots/characters/marta-beltran.md\n    labels:\n      - value: dueño o dueña\n",
            ]
        ),
        "{lena}"
    );
    let report = engine.migration(FOLDER)?.report.ok_or("a report")?;
    assert_eq!(report.unresolved_links, ["Lena Vidal: Nadie Conocido"]);
    Ok(())
}

/// The path a relative link of a file names, inside the space, or none when it names no file.
fn link_target(file: &str, target: &str) -> Option<String> {
    let path = target.split(['#', '?']).next().unwrap_or_default();
    if path.is_empty() || path.contains(':') || path.starts_with('/') {
        return None;
    }
    let dir = file.rsplit_once('/').map_or("", |(dir, _)| dir);
    let mut parts: Vec<&str> = dir.split('/').filter(|part| !part.is_empty()).collect();
    for step in path.split('/') {
        match step {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            name => parts.push(name),
        }
    }
    Some(parts.join("/"))
}

/// The relative links of the Markdown files of a space that point at nothing that is in it, as `file -> link`.
fn broken_links(files: &BTreeMap<String, Vec<u8>>) -> Vec<String> {
    let mut broken = Vec::new();
    for (file, bytes) in files.iter().filter(|(file, _)| file.ends_with(".md")) {
        let text = String::from_utf8_lossy(bytes);
        for part in text.split("](").skip(1) {
            let target = part.split([')', ' ', '\n']).next().unwrap_or_default();
            let Some(there) = link_target(file, target) else {
                continue;
            };
            let found = files.contains_key(&there)
                || files
                    .keys()
                    .any(|key| key.starts_with(&format!("{there}/")));
            if !found {
                broken.push(format!("{file} -> {target}"));
            }
        }
    }
    broken
}

const GUIDE_WITH_LINKS: &str = "# Noria: manuscrito\n\n## Dónde estamos\n\nMira a [Lena](../biblia/01-lena-vidal.md), [el faro](../biblia/06-el-faro.md) y la [guía](../../escritura/guia-narrativa.md#que-es).\n";

#[test]
fn the_links_of_what_is_written_follow_what_moved_and_nothing_that_worked_breaks() -> Test {
    let edits = [
        ("noria/manuscrito/00-guia-y-estado.md", GUIDE_WITH_LINKS),
        (
            "skills/otra/SKILL.md",
            "# Otra\n\nVer a [Lena](../../noria/biblia/01-lena-vidal.md).\n",
        ),
    ];
    let (_dir, before_space) = prepared(&edits)?;
    let before = broken_links(&files(&before_space)?);
    let (_dir, space) = brought(&edits)?;
    let files = files(&space)?;
    // A file of hers that points at what moved follows it, and the version after holds it so.
    let skill = text(&files, "skills/otra/SKILL.md")?;
    assert!(
        skill.contains("(../../noria/roots/characters/lena-vidal.md)"),
        "{skill}"
    );
    assert_eq!(
        git(&space, &["status", "--porcelain", "--", ".", ":!.vivarium"])?.trim(),
        ""
    );
    let state = text(&files, "noria/where-we-are.md")?;
    assert!(says(
        &state,
        &[
            "(roots/characters/lena-vidal.md)",
            "(roots/places/el-faro.md)"
        ]
    ));
    // The guide moved to the practice guide: its link goes there, with the place in it.
    assert!(
        state.contains("(../practice/narrative-guide.md#que-es)"),
        "{state}"
    );
    // Whatever worked before still works: the only broken links are the ones there already were.
    let after: Vec<String> = broken_links(&files)
        .into_iter()
        .filter(|link| !link.starts_with("noria/archive/"))
        .collect();
    assert_eq!(after, before, "new broken links");
    Ok(())
}

#[test]
fn the_automatic_versions_go_on_recording_the_settings_and_the_comment_leaves_after_a_bring_in()
-> Test {
    let (_dir, space) = brought(&[])?;
    let (events, _inbox) = mpsc::channel();
    let engine = Engine::start(events, || "2026-12-11T10:00:00+01:00".to_owned())?;
    engine.open_space(&space);
    let text = engine.text_settings(None)?;
    engine.text_settings(Some(TextSettings {
        size: if text.size == 20 { 17 } else { 20 },
        ..text
    }))?;
    let leaf = space.join("noria/.vivarium/leaves/branches/ep1/part-1.md.json");
    {
        let mut state = engine.state();
        store::create_dir(leaf.parent().ok_or("a folder")?)?;
        state.store.create(&leaf, b"{\"leaves\":[]}")?;
    }
    assert!(engine.version(Moment::Now).is_recorded());
    let tracked = git(&space, &["ls-files", "--", ".vivarium", "noria/.vivarium"])?;
    assert!(
        says(
            &tracked,
            &[".vivarium/space.json", "leaves/branches/ep1/part-1.md.json"]
        ),
        "{tracked}"
    );
    Ok(())
}

#[test]
fn undoing_the_only_conversion_leaves_no_gitignore_it_made_and_the_space_clean() -> Test {
    let (_dir, space) = brought(&[])?;
    assert!(space.join(".gitignore").exists());
    let (events, _inbox) = mpsc::channel();
    let engine = Engine::start(events, || "2026-12-11T10:00:00+01:00".to_owned())?;
    engine.open_space(&space);
    engine.undo_migration(FOLDER)?;
    assert!(!space.join(".gitignore").exists());
    let status = git(&space, &["status", "--porcelain", "--", ".", ":!.vivarium"])?;
    assert_eq!(status.trim(), "");
    Ok(())
}

#[test]
fn the_rows_of_who_knows_what_become_secret_roots_and_not_notebook_entries() -> Test {
    let files = converted(&[
        ("noria/biblia/12-relaciones.md", RELATIONS),
        ("noria/biblia/08-reparto.md", CAST_WITH_SAUL),
    ])?;
    let secrets: Vec<&String> = files
        .keys()
        .filter(|path| path.starts_with("noria/roots/secrets/"))
        .collect();
    let debt = secrets
        .iter()
        .find(|path| path.contains("la-deuda-de-la-barca"))
        .ok_or_else(|| format!("a secret for the first row: {secrets:?}"))?;
    let debt = text(&files, debt)?;
    assert!(
        says(
            &debt,
            &[
                "type: Secret",
                "holds: who-knows",
                "value: knows",
                "value: not-yet"
            ]
        ),
        "{debt}"
    );
    // «Marta» has no root here: Saúl is linked, and the author's list stays whole in the text.
    assert!(debt.contains("**No lo saben.** Saúl y Marta"), "{debt}");
    assert!(!files.contains_key("noria/notebook/knowledge/la-deuda-de-la-barca.md"));
    Ok(())
}

const SHEET_PROFILE: &str = "# Lena Vidal\n\nLlegó con la marea.\n\n## Ficha\n\n| Campo | Dato |\n| --- | --- |\n| Edad y curso | 18 años, último curso |\n| Rol | Quien busca |\n| Barca | La [Gaviota](../02-gaviota.md), azul |\n\nViste de azul.\n\n## Por dentro\n\nQuiere volver.\n\n| Clave | En Lena |\n| --- | --- |\n| Lo que quiere | Volver a casa |\n| Lo que teme | El mar |\n";

/// The owner's decision of 13 December («Los campos de una raíz viven solo en su ficha»; «llenar la ficha de las
/// raíces y quitar la tabla que la repite dentro del texto»): a data table in a profile goes to the card's fields,
/// the rows no field of the kit answers to are her own fields, and the «Ficha» heading goes with its table. Her
/// decision of 20 December 2026 corrects fix pass S17: a person's second «Por dentro» table («Clave | En Lena») is an
/// analysis, so it stays in the text and fills no field. Fix pass T19: a row fills a kit field only under the kit's
/// own name; «Rol» keeps the author's words.
#[test]
fn a_profile_with_a_data_table_fills_its_card_and_keeps_a_second_analysis_table_in_the_text() -> Test
{
    let files = converted(&[("noria/biblia/01-lena-vidal.md", SHEET_PROFILE)])?;
    let lena = text(&files, "noria/roots/characters/lena-vidal.md")?;
    assert!(
        says(
            &lena,
            &[
                "- name: Edad\n    holds: text\n    values:\n      - value: 18 años, último curso\n",
                "- name: Rol\n    holds: text\n    values:\n      - value: Quien busca\n  - name: Barca\n    holds: text\n    values:\n      - value: La [Gaviota]",
                "Llegó con la marea.\n\nViste de azul.\n\n## Por dentro\n\nQuiere volver.\n\n| Clave | En Lena |\n| --- | --- |\n| Lo que quiere | Volver a casa |\n| Lo que teme | El mar |\n",
            ]
        ),
        "{lena}"
    );
    assert!(
        !lena.contains("## Ficha") && !lena.contains("Campo"),
        "{lena}"
    );
    // The analysis fills no field: its rows are not the card's.
    assert!(
        !lena.contains("name: Lo que quiere") && !lena.contains("name: Deseo"),
        "{lena}"
    );
    Ok(())
}

const UNEVEN_PROFILE: &str = "# Lena Vidal\n\nLlegó con la marea.\n\n## Ficha\n\n| Nombre | Lena |\n| --- | --- |\n| Papel | Quien busca |\n| | y quien espera |\n| Lo que nadie debe saber de su hermana mayor | Que volvió |\n| Barca | |\n| Papel | La que se queda |\n| Apodo | Leni |\n| Apodo | Nita |\n";

#[test]
fn every_row_of_a_data_sheet_is_a_field_or_stays_in_the_text() -> Test {
    let files = converted(&[("noria/biblia/01-lena-vidal.md", UNEVEN_PROFILE)])?;
    let lena = text(&files, "noria/roots/characters/lena-vidal.md")?;
    for (name, value) in [
        ("Nombre", "Lena"),
        ("Papel", "Quien busca"),
        ("Papel (2)", "La que se queda"),
        ("Apodo", "Leni"),
        ("Apodo (2)", "Nita"),
    ] {
        let field =
            format!("- name: {name}\n    holds: text\n    values:\n      - value: {value}\n");
        assert!(lena.contains(&field), "{name}: {lena}");
    }
    assert!(
        lena.ends_with("Llegó con la marea.\n\n## Ficha\n\n| | |\n| --- | --- |\n| | y quien espera |\n| Lo que nadie debe saber de su hermana mayor | Que volvió |\n| Barca | |\n"),
        "{lena}"
    );
    Ok(())
}

#[test]
fn bringing_a_folder_into_a_space_leaves_the_roots_of_its_other_works_byte_for_byte() -> Test {
    let kept = [
        (
            "otra/index.md",
            "---\nokf_version: \"0.3\"\ntitle: Otra\n---\n",
        ),
        (
            "otra/roots/characters/turned.md",
            "---\r\ntype: Character\r\n# hers\r\ntitle: Nora\r\nx-other: {a: 1}\r\nx-vivarium-properties: []\r\n---\r\n\r\nNora mira el agua.\r\n",
        ),
        (
            "otra/roots/characters/old.md",
            "---\ntype: Character\ntitle: Iris\nx-vivarium-role: Vigía\n---\n\nIris espera.\n",
        ),
    ];
    let mut edits = kept.to_vec();
    edits.push(("noria/biblia/07-apuntes.md", "# Apuntes\n"));
    let (_dir, space) = brought(&edits)?;
    for (path, text) in kept {
        assert_eq!(fs::read_to_string(space.join(path))?, text, "{path}");
    }
    Ok(())
}
