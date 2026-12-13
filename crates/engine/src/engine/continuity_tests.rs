//! The check of what the author's files still tell or point at: a retired phrase in every text the team
//! reads, and links that lead nowhere. Both only read.

use std::fs;

use super::decisions_tests::{DECISION, decision, snapshot, told, write};
use super::tool_server_tests::{Test, WORK};
use crate::continuity::LinkProblemKind;
use crate::decisions::PlaceKind;

fn texts_that_tell_the_old_version(run: &super::tool_server_tests::Run) -> Test {
    write(
        run,
        "notebook/revisions/ensayo.md",
        "---\ntype: Revision\ntitle: Ensayo\n---\n\nIris esperaba con Nora en la cala.\n",
    )?;
    write(
        run,
        "archive/viejo.md",
        "Iris esperaba con Nora en el archivo.\n",
    )?;
    write(
        run,
        "canon/t1e01.md",
        "Iris esperaba con Nora, dice la serie.\n",
    )?;
    write(
        run,
        "branches/ep3-harvest-festival/notes.md",
        "---\ntype: Reference\ntitle: Notas\n---\n\nLas dos esperaban juntas.\n",
    )
}

#[test]
fn a_retired_phrase_is_found_in_every_text_the_team_reads_but_not_in_the_archive_or_the_canon()
-> Test {
    let run = told()?;
    texts_that_tell_the_old_version(&run)?;
    let before = snapshot(&run)?;
    let places = run.engine.retired_everywhere(WORK)?;
    let seen: Vec<_> = places.iter().map(|p| (p.kind, p.id.as_str())).collect();
    for wanted in [
        (PlaceKind::Entry, "notebook/revisions/ensayo.md"),
        (PlaceKind::Root, "roots/characters/iris.md"),
        (PlaceKind::Document, "outline.md"),
        (PlaceKind::Branch, "branches/ep3-harvest-festival/notes.md"),
    ] {
        assert!(seen.contains(&wanted), "{wanted:?} in {seen:?}");
    }
    assert!(
        seen.iter()
            .all(|(_, id)| !id.starts_with("archive") && !id.starts_with("canon"))
    );
    assert!(seen.iter().all(|(_, id)| *id != DECISION));
    let root = places
        .iter()
        .find(|place| place.id == "roots/characters/iris.md")
        .ok_or("no root")?;
    assert_eq!(
        root.hits[0].quote,
        "En el muelle, Iris esperaba con Nora hasta que salía el ferry."
    );
    assert_eq!(snapshot(&run)?, before, "the check changes no file");
    Ok(())
}

#[test]
fn a_retired_decision_has_no_phrases_to_look_for_everywhere() -> Test {
    let run = told()?;
    write(
        &run,
        DECISION,
        &decision(&["Iris esperaba con Nora"], "retirada"),
    )?;
    assert!(run.engine.retired_everywhere(WORK)?.is_empty());
    Ok(())
}

fn space_with_links(run: &super::tool_server_tests::Run) -> Test {
    let root = run.space.path();
    fs::create_dir_all(root.join("escritura"))?;
    fs::create_dir_all(root.join("archive"))?;
    fs::create_dir_all(root.join("output/versiones"))?;
    fs::write(
        root.join("escritura/oficio.md"),
        "# El oficio\n\n## Más allá del río\n\nTexto.\n",
    )?;
    fs::write(
        root.join("escritura/guia.md"),
        "# Guía\n\nVe a [el oficio](oficio.md#mas-alla-del-rio), a [otro](oficio.md#Más-allá-del-río), \
a [perdido](oficio.md#no-existe), a [nada](falta.md), a [web](https://example.org/x#y), \
a [aquí](#Guía) y a [allá](#sin-titulo).\n",
    )?;
    fs::write(root.join("archive/viejo.md"), "[roto](nada.md)\n")?;
    fs::write(root.join("output/versiones/v1.md"), "[roto](nada.md)\n")?;
    Ok(())
}

#[test]
fn a_link_to_a_missing_file_or_heading_is_listed_by_file_and_a_good_one_with_accents_is_not() -> Test
{
    let run = told()?;
    space_with_links(&run)?;
    write(
        &run,
        "branches/ep3-harvest-festival/notes.md",
        "---\ntype: Reference\ntitle: Notas\n---\n\nVer [la guía](../../../escritura/guia.md#falta) y [Nora](/roots/characters/iris.md).\n",
    )?;
    let before = snapshot(&run)?;
    let files = run.engine.broken_links()?;
    let names: Vec<_> = files.iter().map(|file| file.name.as_str()).collect();
    assert_eq!(
        names,
        [
            "escritura/guia.md",
            "tidewater/branches/ep3-harvest-festival/notes.md"
        ]
    );
    let guide = &files[0];
    assert_eq!(guide.kind, PlaceKind::File);
    let found: Vec<_> = guide
        .problems
        .iter()
        .map(|link| (link.text.as_str(), link.kind))
        .collect();
    assert_eq!(
        found,
        [
            ("perdido", LinkProblemKind::MissingHeading),
            ("nada", LinkProblemKind::MissingFile),
            ("allá", LinkProblemKind::MissingHeading),
        ]
    );
    let notes = &files[1];
    assert_eq!(notes.work_id.as_deref(), Some(WORK));
    assert_eq!(notes.kind, PlaceKind::Branch);
    assert_eq!(notes.id, "branches/ep3-harvest-festival/notes.md");
    assert_eq!(notes.problems.len(), 1);
    assert_eq!(notes.problems[0].target, "../../../escritura/guia.md#falta");
    assert_eq!(snapshot(&run)?, before, "the check changes no file");
    Ok(())
}

const VOICE_BODY: &str =
    "# La voz de Nora\n\nNora narra en frases largas.\n\n## Su ritmo\n\nSe desborda.\n";

#[test]
fn the_voice_is_written_as_a_skill_outside_the_space_with_its_log_as_the_registro() -> Test {
    let run = told()?;
    write_voice(&run)?;
    let out = tempfile::tempdir()?;
    let target = out.path().join("SKILL.md");
    let before = snapshot(&run)?;
    run.engine.export_voice_skill(&target)?;
    let text = fs::read_to_string(&target)?;
    assert!(text.starts_with("---\nname: \"voz-"), "{text}");
    assert!(text.contains("\ndescription: \"Úsala siempre que se escriba"));
    let (_, after) = text.split_once("\n---\n\n").ok_or("no front matter")?;
    let (body, registro) = after.split_once("\n## Registro\n\n").ok_or("no registro")?;
    assert_eq!(body.trim_end(), VOICE_BODY.trim_end());
    assert_eq!(
        registro.trim_end(),
        "Una línea por hito.\n\n- **1 dic.** Primera prueba ciega."
    );
    assert_eq!(snapshot(&run)?, before, "the space is left as it was");
    // The author's save panel can only choose a place of her own: never one inside the space.
    let inside = run.space.path().join("skill.md");
    assert!(run.engine.export_voice_skill(&inside).is_err());
    assert!(!inside.exists());
    Ok(())
}

#[test]
fn a_space_without_a_voice_has_no_skill_to_write() -> Test {
    let run = told()?;
    let out = tempfile::tempdir()?;
    assert!(
        run.engine
            .export_voice_skill(&out.path().join("SKILL.md"))
            .is_err()
    );
    Ok(())
}

fn write_voice(run: &super::tool_server_tests::Run) -> Test {
    let voice = run.space.path().join("voice");
    fs::create_dir_all(voice.join("current"))?;
    fs::write(voice.join("index.md"), "---\ntype: Voice\n---\n")?;
    fs::write(
        voice.join("current/narrative.md"),
        format!("---\ntype: Voice\nx-vivarium-voice: current\n---\n\n{VOICE_BODY}"),
    )?;
    fs::write(
        voice.join("log.md"),
        "---\ntype: Voice\nx-vivarium-voice: log\n---\n\n# Registro\nUna línea por hito.\n\n- **1 dic.** Primera prueba ciega.\n",
    )?;
    Ok(())
}
