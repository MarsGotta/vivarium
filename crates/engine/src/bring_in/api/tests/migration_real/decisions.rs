//! The list of retired phrases becomes entries of the notebook.

use super::*;

const RETIRED_LIST: &str = "- frase: Ines le pide a Teo otra barca\n  motivo: La barca se hundió en el episodio 2\n  desde: 2026-11-20\n  ahora: Ines ya no tiene barca\n- frase: la barca roja\n  motivo: La barca se hundió en el episodio 2\n- farol apagado en la verbena\n";

/// The folder with the author's list of retired phrases in a hidden folder of its own, as the owner keeps theirs.
fn started_with_retired() -> Result<(tempfile::TempDir, PathBuf, Engine), Box<dyn Error>> {
    let (dir, space, engine) = started()?;
    fs::create_dir_all(space.join("faro/.continuidad"))?;
    fs::write(space.join("faro/.continuidad/retirado.yml"), RETIRED_LIST)?;
    Ok((dir, space, engine))
}

#[test]
fn the_list_of_retired_phrases_is_offered_as_the_decisions_of_the_plot() -> Test {
    let (_dir, space, engine) = started_with_retired()?;
    propose(&engine, &space)?;
    let view = engine.migration(FOLDER)?;
    let row = view
        .plan
        .iter()
        .find(|row| row.kind == PlanKind::Decisions)
        .ok_or("the plan has no row for the list")?;
    assert_eq!(row.from, "faro/.continuidad/retirado.yml");
    assert!(row.detail.starts_with("Decisiones de la trama"));
    Ok(())
}

#[test]
fn each_decision_of_the_list_is_a_notebook_entry_with_its_phrases_and_the_list_stays_as_it_was()
-> Test {
    let (_dir, space, engine) = started_with_retired()?;
    let before = files(&space)?;
    converted(&engine, &space)?;
    let after = files(&space)?;
    assert_eq!(
        after["faro/.continuidad/retirado.yml"], before["faro/.continuidad/retirado.yml"],
        "the author's list is not touched"
    );
    let decisions = notebook_files(&after, "decisions");
    assert_eq!(
        decisions.len(),
        2,
        "two reasons, two decisions: {decisions:?}"
    );
    let first = text(&after, "faro/notebook/decisions/ines-ya-no-tiene-barca.md")?;
    for wanted in [
        "type: Decision",
        "x-vivarium-decided-on: \"2026-11-20\"",
        "x-vivarium-decision: \"Ines ya no tiene barca\"",
        "  - \"Ines le pide a Teo otra barca\"",
        "x-vivarium-state: decidida",
    ] {
        assert!(first.contains(wanted), "{wanted} is missing from {first}");
    }
    let rest = text(&after, "faro/notebook/decisions/frases-retiradas.md")?;
    assert!(
        first.contains("  - \"la barca roja\""),
        "a shared reason is one decision"
    );
    assert!(rest.contains("farol apagado en la verbena"));
    assert!(rest.contains("x-vivarium-origin: \"faro/.continuidad/retirado.yml\""));
    assert!(
        !rest.contains("Traída"),
        "the origin is a field, not text: {rest}"
    );
    // The work reads them as its own decisions.
    // Two of the list, and the two rules the guide says are decided.
    let found = engine.plot_decisions(FOLDER)?;
    assert_eq!(found.len(), 4);
    assert!(found.iter().any(|decision| {
        decision
            .retired_phrases
            .contains(&"la barca roja".to_owned())
    }));
    Ok(())
}

const CLASSIFIED_LIST: &str = "- frase: Ines le pide a Teo otra barca\n  motivo: La barca se hundió en el episodio 2 (11 de diciembre de 2026)\n- frase: la barca roja\n  motivo: 7 (II) rehecha por densidad (11 de diciembre de 2026)\n- frase: el farol azul\n  motivo: Teo no sabe nada hasta que Ines se lo cuenta\n- frase: la verja abierta\n  motivo: Cambio sin palabras de la lista\n  tipo: saber\n- frase: el muelle sur\n  motivo: Teo no sabe del muelle\n  tipo: decisión\n  excepto: [roots/places/muelle.md]\n";

/// The files of the work's notebook folder `folder`.
fn notebook_files<'a>(
    after: &'a std::collections::BTreeMap<String, Vec<u8>>,
    folder: &str,
) -> Vec<&'a String> {
    let prefix = format!("faro/notebook/{folder}/");
    after
        .iter()
        .filter(|(path, bytes)| path.starts_with(&prefix) && !from_the_rules(bytes))
        .map(|(path, _)| path)
        .collect()
}

/// Whether a notebook entry is one of the rules the guide says are decided, and not of the retired list.
fn from_the_rules(bytes: &[u8]) -> bool {
    String::from_utf8_lossy(bytes).contains("manuscrito/00-guia-y-estado.md")
}

#[test]
fn each_entry_of_the_list_becomes_the_kind_of_notebook_entry_it_says_or_its_reason_tells() -> Test {
    let (_dir, space, engine) = started()?;
    fs::create_dir_all(space.join("faro/.continuidad"))?;
    fs::write(
        space.join("faro/.continuidad/retirado.yml"),
        CLASSIFIED_LIST,
    )?;
    converted(&engine, &space)?;
    let after = files(&space)?;
    assert_eq!(notebook_files(&after, "decisions").len(), 2);
    assert_eq!(notebook_files(&after, "revisions").len(), 1);
    assert_eq!(notebook_files(&after, "knowledge").len(), 2);
    assert!(
        after
            .keys()
            .all(|path| !path.starts_with("faro/roots/decisions/")),
        "nothing goes to the roots any more"
    );
    // Every phrase is still watched, whatever the kind of its entry.
    let watched: Vec<String> = engine
        .plot_decisions(FOLDER)?
        .into_iter()
        .flat_map(|decision| decision.retired_phrases)
        .collect();
    for phrase in [
        "Ines le pide a Teo otra barca",
        "la barca roja",
        "el farol azul",
        "la verja abierta",
        "el muelle sur",
    ] {
        assert!(
            watched.iter().any(|told| told == phrase),
            "{phrase}: {watched:?}"
        );
    }
    Ok(())
}

#[test]
fn an_entry_that_is_a_revision_keeps_its_day_and_its_phrase_and_has_no_state() -> Test {
    let (_dir, space, engine) = started()?;
    fs::create_dir_all(space.join("faro/.continuidad"))?;
    fs::write(
        space.join("faro/.continuidad/retirado.yml"),
        CLASSIFIED_LIST,
    )?;
    converted(&engine, &space)?;
    let after = files(&space)?;
    let revision = text(&after, notebook_files(&after, "revisions")[0])?;
    assert!(revision.contains("type: Revision"), "{revision}");
    assert!(
        revision.contains("x-vivarium-date: \"2026-12-11\""),
        "{revision}"
    );
    assert!(revision.contains("  - \"la barca roja\""));
    assert!(
        !revision.contains("x-vivarium-state"),
        "only a decision has a state"
    );
    let decision = text(&after, notebook_files(&after, "decisions")[0])?;
    assert!(
        decision.contains("x-vivarium-state: decidida"),
        "{decision}"
    );
    Ok(())
}

#[test]
fn a_folder_without_a_list_gets_no_decision() -> Test {
    let after = converted_files()?;
    assert!(notebook_files(&after, "decisions").is_empty());
    Ok(())
}

const SHORT_LIST: &str = "- frase: la llave del faro\n  motivo: \"Teo ya no guarda la llave del faro, que ahora tiene Ines desde el principio de la segunda temporada (Ria, 11 de diciembre de 2026).\"\n- frase: el cerrojo del faro\n  motivo: \"Teo ya no guarda la llave del faro, que ahora tiene Ines desde el principio de la segunda temporada (Ria, 12 de diciembre de 2026).\"\n- frase: el farol azul\n  motivo: \"El farol azul se apaga (11 de diciembre de 2026).\"\n- frase: la verja cerrada\n  motivo: La verja nunca estuvo cerrada\n";

fn short_list_files() -> Result<std::collections::BTreeMap<String, Vec<u8>>, Box<dyn Error>> {
    let (_dir, space, engine) = started()?;
    fs::create_dir_all(space.join("faro/.continuidad"))?;
    fs::write(space.join("faro/.continuidad/retirado.yml"), SHORT_LIST)?;
    converted(&engine, &space)?;
    files(&space)
}

#[test]
fn entries_whose_reason_differs_only_in_its_date_are_one_with_a_short_whole_title() -> Test {
    let after = short_list_files()?;
    let entries = notebook_files(&after, "decisions");
    assert_eq!(entries.len(), 3, "the first two are one entry: {entries:?}");
    let long = text(
        &after,
        "faro/notebook/decisions/teo-ya-no-guarda-la-llave-del-faro-que-ahora-tiene-ines-desde.md",
    )?;
    assert!(
        long.contains("title: \"Teo ya no guarda la llave del faro, que ahora tiene Ines desde…\""),
        "a whole word, then an ellipsis: {long}"
    );
    assert!(
        long.contains("  - \"la llave del faro\"") && long.contains("  - \"el cerrojo del faro\"")
    );
    assert!(
        long.contains("x-vivarium-decided-on: \"2026-12-11\""),
        "{long}"
    );
    Ok(())
}

#[test]
fn the_origin_is_a_field_the_body_does_not_repeat_the_title_and_no_day_is_made_up() -> Test {
    let after = short_list_files()?;
    let long = text(
        &after,
        "faro/notebook/decisions/teo-ya-no-guarda-la-llave-del-faro-que-ahora-tiene-ines-desde.md",
    )?;
    assert!(long.contains("x-vivarium-origin: \"faro/.continuidad/retirado.yml\""));
    assert!(
        !long.contains("Traída") && !long.contains("\n\nfaro/"),
        "{long}"
    );
    let short = text(&after, "faro/notebook/decisions/el-farol-azul-se-apaga.md")?;
    assert!(short.trim_end().ends_with("---"), "an empty body: {short}");
    let undated = text(
        &after,
        "faro/notebook/decisions/la-verja-nunca-estuvo-cerrada.md",
    )?;
    assert!(!undated.contains("x-vivarium-decided-on"), "{undated}");
    Ok(())
}
