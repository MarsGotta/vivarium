//! The check of what the author's files still tell or point at: a retired phrase in every text the team
//! reads, and links that lead nowhere. Both only read.

use std::fs;
use std::path::Path;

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
fn one_search_serves_every_watched_decision_and_leaves_out_the_retired_ones() -> Test {
    let run = told()?;
    write(
        &run,
        "roots/decisions/faro.md",
        &decision(&["El faro se apaga"], "decidida"),
    )?;
    write(
        &run,
        "roots/decisions/viejo.md",
        &decision(&["hasta que salía el ferry"], "retirada"),
    )?;
    let before = snapshot(&run)?;
    let places = run.engine.retired_everywhere(WORK)?;
    let outline: Vec<_> = places
        .iter()
        .filter(|place| place.id == "outline.md")
        .collect();
    assert_eq!(
        outline.len(),
        1,
        "a text is one place, however many decisions tell it: {places:?}"
    );
    let phrases: Vec<_> = outline[0]
        .hits
        .iter()
        .map(|hit| hit.phrase.as_str())
        .collect();
    assert!(
        phrases.contains(&"esperaban juntas") && phrases.contains(&"El faro se apaga"),
        "the phrases of both watched decisions, found in one pass: {phrases:?}"
    );
    assert!(
        places
            .iter()
            .flat_map(|place| &place.hits)
            .all(|hit| hit.phrase != "hasta que salía el ferry"),
        "a retired decision is not looked for"
    );
    assert!(
        places
            .iter()
            .all(|place| place.id != "roots/decisions/faro.md" && place.id != DECISION),
        "the decisions themselves are not places"
    );
    assert_eq!(snapshot(&run)?, before, "the search changes no file");
    Ok(())
}

#[test]
fn the_notes_beside_the_branches_open_as_a_document_named_after_their_episode() -> Test {
    let run = told()?;
    texts_that_tell_the_old_version(&run)?;
    write(
        &run,
        "branches/archive/viejo.md",
        "---\ntype: Reference\n---\n\nUna nota archivada.\n",
    )?;
    let before = snapshot(&run)?;
    let notes = "branches/ep3-harvest-festival/notes.md";
    let view = run.engine.open_branch(WORK, notes)?;
    assert!(
        view.label.starts_with("Notas") && !view.label.contains('/'),
        "named after the episode, never by its path: {}",
        view.label
    );
    assert!(view.status.is_none() && !view.locked && !view.blocks.is_empty());
    assert!(
        run.engine
            .open_branch(WORK, "branches/archive/viejo.md")
            .is_err(),
        "an archive is not opened"
    );
    assert_eq!(snapshot(&run)?, before, "looking changes no file");
    Ok(())
}

#[test]
fn an_identifier_that_is_not_a_markdown_file_of_the_branches_is_not_opened_as_notes() -> Test {
    let run = told()?;
    for refused in [
        "branches/../where-we-are.md",
        "branches/ep3-harvest-festival/nada.md",
        "branches/.oculta.md",
        "/etc/hosts",
    ] {
        assert!(run.engine.open_branch(WORK, refused).is_err(), "{refused}");
    }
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

/// The author's social-media and brand folders stay outside Vivarium: their links are not looked at.
fn folders_outside_vivarium(root: &std::path::Path) -> Test {
    for outside in ["redes", "marca"] {
        fs::create_dir_all(root.join(outside))?;
        fs::write(
            root.join(outside).join("hilo.md"),
            "[roto](../../../nada.md)\n",
        )?;
    }
    Ok(())
}

fn space_with_links(run: &super::tool_server_tests::Run) -> Test {
    let root = run.space.path();
    fs::create_dir_all(root.join("escritura"))?;
    fs::create_dir_all(root.join("archive"))?;
    exports(root)?;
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
    folders_outside_vivarium(root)?;
    Ok(())
}

/// What the app exports under `output/`, with links that lead nowhere: it is not the author's own file.
fn exports(root: &Path) -> Test {
    for file in ["output/versiones/v1.md", "output/wattpad/parte.md"] {
        fs::create_dir_all(root.join(file).parent().unwrap_or(root))?;
        fs::write(root.join(file), "[roto](nada.md)\n")?;
    }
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
    assert_eq!(
        (guide.title.as_str(), notes.title.as_str()),
        ("Guía", "Notas"),
        "each file is called by its title or its first heading, never by its path"
    );
    assert_eq!(snapshot(&run)?, before, "the check changes no file");
    Ok(())
}

#[test]
fn the_health_of_a_tree_names_its_files_with_links_that_lead_nowhere_once_and_by_title() -> Test {
    let run = told()?;
    space_with_links(&run)?;
    write(
        &run,
        "branches/ep3-harvest-festival/notes.md",
        "---\ntype: Reference\ntitle: Notas\n---\n\nVer [la guía](../../../escritura/guia.md#falta) y [otra](nada.md).\n",
    )?;
    write(
        &run,
        "roots/characters/iris.md",
        "---\ntype: Character\ntitle: Iris\n---\n\nVer [Nora](nora.md).\n",
    )?;
    let findings = run.engine.project_health(WORK)?;
    let nowhere: Vec<_> = findings
        .iter()
        .filter_map(|finding| match finding {
            crate::HealthFinding::LinksNowhere {
                place,
                id,
                title,
                links,
                ..
            } => Some((*place, id.as_str(), title.as_str(), *links)),
            _ => None,
        })
        .collect();
    assert_eq!(
        nowhere,
        [(
            PlaceKind::Branch,
            "branches/ep3-harvest-festival/notes.md",
            "Notas",
            2
        )],
        "the guide is the space's, not this tree's, and the root's link is said by its own check"
    );
    assert!(findings.iter().any(|finding| matches!(
        finding,
        crate::HealthFinding::BrokenLink { root_name, .. } if root_name == "Iris"
    )));
    Ok(())
}

#[test]
fn a_tree_that_is_not_open_is_checked_as_it_is_on_disk() -> Test {
    let run = told()?;
    write(
        &run,
        "branches/ep3-harvest-festival/notes.md",
        "---\ntype: Reference\ntitle: Notas\n---\n\nVer [nada](nada.md).\n",
    )?;
    run.engine.close_work();
    let findings = run.engine.project_health(WORK)?;
    assert!(findings.iter().any(|finding| matches!(
        finding,
        crate::HealthFinding::LinksNowhere { title, .. } if title == "Notas"
    )));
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

#[test]
fn a_space_with_several_voices_writes_one_skill_file_for_each() -> Test {
    let run = told()?;
    write_voice(&run)?;
    fs::write(
        run.space.path().join("voice/current/poetry.md"),
        "---\ntype: Voice\nx-vivarium-voice: current\n---\n\n# La voz en verso\n\nVersos cortos.\n",
    )?;
    let out = tempfile::tempdir()?;
    let receipt = run
        .engine
        .export_voice_skill(&out.path().join("SKILL.md"))?;
    assert_eq!(receipt.paths.len(), 2, "{:?}", receipt.paths);
    let narrative = fs::read_to_string(out.path().join("SKILL-narrative.md"))?;
    let poetry = fs::read_to_string(out.path().join("SKILL-poetry.md"))?;
    assert!(
        narrative.contains("Nora narra en frases largas."),
        "{narrative}"
    );
    assert!(!narrative.contains("Versos cortos."));
    assert!(poetry.contains("Versos cortos."), "{poetry}");
    assert!(!poetry.contains("Nora narra"));
    // Each says which kind it is, so two skills never share a name.
    assert!(narrative.contains("-narrative\""), "{narrative}");
    assert!(poetry.contains("-poetry\""), "{poetry}");
    assert!(
        !out.path().join("SKILL.md").exists(),
        "with several voices the chosen name is only the base"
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

#[test]
fn a_link_mended_in_a_file_leaves_the_health_of_the_open_tree() -> Test {
    let run = told()?;
    let notes = "branches/ep3-harvest-festival/notes.md";
    write(
        &run,
        notes,
        "---\ntype: Reference\ntitle: Notas\n---\n\nVer [nada](nada.md).\n",
    )?;
    let nowhere = |findings: &[crate::HealthFinding]| {
        findings
            .iter()
            .any(|finding| matches!(finding, crate::HealthFinding::LinksNowhere { .. }))
    };
    assert!(nowhere(&run.engine.project_health(WORK)?));
    write(
        &run,
        notes,
        "---\ntype: Reference\ntitle: Notas\n---\n\nSin enlaces.\n",
    )?;
    assert!(!nowhere(&run.engine.project_health(WORK)?));
    Ok(())
}

#[test]
fn a_tree_that_keeps_no_documents_is_not_told_it_misses_them_and_one_that_keeps_some_is() -> Test {
    let run = told()?;
    let missing = |findings: &[crate::HealthFinding]| -> Vec<String> {
        findings
            .iter()
            .filter_map(|finding| match finding {
                crate::HealthFinding::MissingFile { path } => Some(path.clone()),
                _ => None,
            })
            .collect()
    };
    let work = run.space.path().join(WORK);
    for name in ["zeed.md", "tone.md", "outline.md", "where-we-are.md"] {
        let _ = fs::remove_file(work.join(name));
    }
    assert!(missing(&run.engine.project_health(WORK)?).is_empty());
    fs::write(work.join("zeed.md"), "---\ntype: Zeed\n---\n")?;
    assert_eq!(
        missing(&run.engine.project_health(WORK)?),
        ["tone.md", "outline.md", "where-we-are.md"]
    );
    Ok(())
}

#[test]
fn a_file_of_a_tree_that_is_not_one_of_its_branches_is_named_for_the_finder_by_salud() -> Test {
    let run = told()?;
    write(
        &run,
        "branches/ep3-harvest-festival/notes.md",
        "---\ntype: Reference\ntitle: Notas\n---\n\nVer [nada](nada.md).\n",
    )?;
    write(
        &run,
        "outline.md",
        "---\ntype: Outline\n---\n\nVer [el plan](plan.md).\n",
    )?;
    let opens: Vec<(String, bool)> = run
        .engine
        .project_health(WORK)?
        .into_iter()
        .filter_map(|finding| match finding {
            crate::HealthFinding::LinksNowhere { id, opens, .. } => Some((id, opens)),
            _ => None,
        })
        .collect();
    assert!(
        opens.contains(&("outline.md".to_owned(), true)),
        "{opens:?}"
    );
    assert!(
        opens.contains(&("branches/ep3-harvest-festival/notes.md".to_owned(), false)),
        "{opens:?}"
    );
    // Salud keeps naming such a file for the Finder; the Cuaderno's «Ir a la frase» opens it as a document.
    assert!(
        run.engine
            .open_branch(WORK, "branches/ep3-harvest-festival/notes.md")
            .is_ok(),
        "the editor shows it as a document"
    );
    Ok(())
}

/// An alias that is part of other names, as Salud says it: the alias, its root and the names.
type Clash = (String, String, Vec<String>);

/// The alias that is part of other names Salud finds, if any.
fn alias_in_name(
    run: &super::tool_server_tests::Run,
) -> Result<Option<Clash>, Box<dyn std::error::Error>> {
    let findings = run.engine.project_health(WORK)?;
    Ok(findings.into_iter().find_map(|finding| match finding {
        crate::HealthFinding::AliasInName {
            alias, root, names, ..
        } => Some((alias, root, names)),
        _ => None,
    }))
}

/// A told work where the house «Casa de los Anderson» has the alias «Anderson», a word of «Catherine Anderson».
fn anderson() -> Result<super::tool_server_tests::Run, Box<dyn std::error::Error>> {
    // The kit says who is a person: the house is not one, Catherine is.
    let run = super::tool_server_tests::started()?;
    let index =
        "---\nokf_version: \"0.3\"\ntitle: Tidewater\nx-vivarium-kit: long-form-narrative\n---\n";
    write(&run, "index.md", index)?;
    let house =
        "---\ntype: Place\ntitle: Casa de los Anderson\nx-vivarium-alias:\n  - Anderson\n---\n";
    write(&run, "roots/places/casa.md", house)?;
    write(
        &run,
        "roots/characters/catherine.md",
        "---\ntype: Character\ntitle: Catherine Anderson\n---\n",
    )?;
    run.open_work()?;
    Ok(run)
}

#[test]
fn an_alias_that_is_part_of_other_names_is_said_and_kept_where_it_is() -> Test {
    let run = anderson()?;
    let said = (
        "Anderson".to_owned(),
        "Casa de los Anderson".to_owned(),
        vec!["Catherine Anderson".to_owned()],
    );
    assert_eq!(alias_in_name(&run)?, Some(said));
    run.engine.keep_alias(WORK, "Anderson")?;
    assert_eq!(alias_in_name(&run)?, None, "kept, it is said no more");
    let house = fs::read_to_string(run.space.path().join(WORK).join("roots/places/casa.md"))?;
    assert!(house.contains("- Anderson\n"), "keeping touches no root");
    Ok(())
}

#[test]
fn an_alias_that_is_part_of_other_names_counts_no_mentions_until_the_author_keeps_it() -> Test {
    let run = anderson()?;
    write(
        &run,
        super::tool_server_tests::PART_1.trim_start_matches("tidewater/"),
        "---\ntype: Branch\nx-vivarium-level: part\nstatus: draft\nx-vivarium-order: 1\n---\n\nLa señora Anderson sigue ingresada.\n",
    )?;
    let house = "roots/places/casa.md";
    let counted =
        |run: &super::tool_server_tests::Run| -> Result<usize, Box<dyn std::error::Error>> {
            Ok(run.engine.root_mentions(WORK, house, None)?.rows.len())
        };
    assert_eq!(counted(&run)?, 0, "a family name is not the house");
    let catalogue = run.engine.list_roots(WORK)?;
    let root = catalogue
        .roots
        .iter()
        .find(|root| root.id == house)
        .ok_or("the house")?;
    assert_eq!(root.uncounted_aliases, ["Anderson"], "the page can say why");
    run.engine.keep_alias(WORK, "Anderson")?;
    assert_eq!(counted(&run)?, 1, "kept, it counts as it did");
    Ok(())
}

#[test]
fn an_alias_that_is_part_of_other_names_can_be_dropped_from_its_root() -> Test {
    let run = anderson()?;
    run.engine.drop_alias(WORK, "Anderson")?;
    let house = fs::read_to_string(run.space.path().join(WORK).join("roots/places/casa.md"))?;
    assert!(!house.contains("Anderson\n---"), "dropped from the house");
    assert_eq!(alias_in_name(&run)?, None);
    Ok(())
}
