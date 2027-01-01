//! What the bible, the cast and the notes of the graph become.

use super::*;

#[test]
fn the_bible_is_classified_by_file() -> Test {
    let after = converted_files()?;
    holds(&after, "faro/zeed.md", &["type: Zeed"], &[])?;
    holds(&after, "faro/outline.md", &["La tormenta."], &[])?;
    assert!(after.contains_key("faro/roots/references/punto-de-partida.md"));
    assert!(after.contains_key("faro/roots/references/ines-y-teo.md"));
    holds(
        &after,
        "faro/roots/characters/ines-moreno.md",
        &["Vuelve al muelle"],
        &[],
    )
}

#[test]
fn the_cast_is_split_by_section_and_the_section_left_out_stays_in_the_archive() -> Test {
    let before = files(&started()?.1)?;
    let after = converted_files()?;
    let diego = "faro/roots/characters/diego-y-lola.md";
    holds(
        &after,
        diego,
        &[
            "type: Character",
            "Pescadores.",
            "archive/biblia/08-reparto.md",
        ],
        &[],
    )?;
    let left_out = "faro/roots/characters/lo-que-ha-hecho-cada-uno-en-la-temporada-2.md";
    assert!(!after.contains_key(left_out));
    assert_eq!(
        after["faro/archive/biblia/08-reparto.md"],
        before["faro/biblia/08-reparto.md"]
    );
    Ok(())
}

#[test]
fn a_note_of_the_graph_gives_its_file_name_as_an_alias_to_the_root_of_the_bible() -> Test {
    let after = converted_files()?;
    holds(
        &after,
        "faro/roots/characters/ines-moreno.md",
        &["x-vivarium-alias:", "\"Ines\""],
        &[],
    )?;
    holds(
        &after,
        "faro/roots/characters/teo-ramos.md",
        &["\"Teo\""],
        &[],
    )?;
    holds(
        &after,
        "faro/roots/characters/marta-ibanez.md",
        &["\"Marta\""],
        &[],
    )
}

#[test]
fn the_other_notes_of_the_graph_are_roots_and_the_deliveries_are_archived() -> Test {
    let after = converted_files()?;
    let muelle = "faro/roots/places/el-muelle.md";
    holds(
        &after,
        muelle,
        &["type: Place", "Madera, sal y una caseta de guardia."],
        &[],
    )?;
    let pair = "faro/roots/relationships/ines-y-teo-2.md";
    holds(
        &after,
        pair,
        &[
            "x-vivarium-between:",
            "../characters/ines-moreno.md",
            "../characters/teo-ramos.md",
        ],
        &[],
    )?;
    assert!(after.contains_key("faro/roots/references/t1e01-el-primer-aviso.md"));
    assert!(after.contains_key("faro/archive/grafo/entregas/01.md"));
    assert!(!after.keys().any(|path| path.starts_with("faro/grafo/")));
    Ok(())
}

#[test]
fn a_link_of_a_converted_root_to_an_archived_note_still_resolves_and_a_missing_file_stays_a_warning()
-> Test {
    let (_dir, space, engine) = started()?;
    converted(&engine, &space)?;
    let after = files(&space)?;
    holds(
        &after,
        "faro/roots/characters/ines-moreno.md",
        &[
            "](../../archive/grafo/entregas/01.md)",
            "](../grafo/entregas/99.md)",
        ],
        &["](../grafo/entregas/01.md)"],
    )?;
    engine.open_work(FOLDER)?;
    let broken: Vec<String> = engine
        .project_health(FOLDER)?
        .iter()
        .filter_map(|finding| match finding {
            HealthFinding::BrokenLink { target, .. } => Some(target.clone()),
            _ => None,
        })
        .collect();
    assert!(
        broken.iter().all(|target| target.ends_with("99.md")),
        "{broken:?}"
    );
    assert!(!broken.is_empty(), "the missing file is still a warning");
    Ok(())
}
