//! What the episodes and their guides become.

use super::*;

#[test]
fn the_conversion_finishes_with_an_index_of_its_own_beside_the_legacy_one() -> Test {
    let (_dir, space, engine) = started()?;
    let before = files(&space)?;
    converted(&engine, &space)?;
    let after = files(&space)?;
    assert_eq!(engine.migration(FOLDER)?.problem, None);
    assert_eq!(
        after["faro/archive/legacy-index.md"],
        before["faro/index.md"]
    );
    holds(&after, "faro/archive/index.md", &["legacy-index.md"], &[])?;
    holds(
        &after,
        "faro/index.md",
        &[
            "x-vivarium-kit: long-form-narrative",
            "title: \"Las luces del muelle (primera edición)\"",
        ],
        &[],
    )
}

/// The voice skill and the practice guide are moved to the archive: they have one source now.
fn moved_beside(path: &str) -> bool {
    path == "escritura/guia-narrativa.md" || path == "skills/voz-faro/SKILL.md"
}

#[test]
fn every_original_is_kept_byte_for_byte_and_nothing_outside_the_folder_changes() -> Test {
    let (_dir, space, engine) = started()?;
    let before = files(&space)?;
    converted(&engine, &space)?;
    let after = files(&space)?;
    for (path, bytes) in &before {
        let now = if moved_beside(path) {
            after.get(&format!("archive/{path}"))
        } else if path.starts_with("faro/") {
            kept(&after, path)
        } else {
            after.get(path)
        };
        assert_eq!(now, Some(bytes), "{path} is not kept as it was");
    }
    Ok(())
}

#[test]
fn an_episode_file_becomes_an_episode_an_eve_chapters_and_parts() -> Test {
    let after = converted_files()?;
    let episode = format!("{EPISODE_1}/branch.md");
    holds(
        &after,
        &episode,
        &[
            "x-vivarium-level: episode",
            "title: \"La llegada\"",
            "x-vivarium-order: 1",
            "Inés llega al muelle; Teo ya está allí",
        ],
        &[],
    )?;
    let eve = format!("{EPISODE_1}/eve-marta.md");
    holds(
        &after,
        &eve,
        &["title: \"Víspera · Marta\"", "Marta barría"],
        &["Guía."],
    )?;
    let part = format!("{EPISODE_1}/ch-01-ines/part-1.md");
    holds(
        &after,
        &part,
        &["El agua estaba quieta.", "Nadie salió"],
        &["Propuesta"],
    )?;
    let lone = format!("{EPISODE_1}/ch-02-teo/part-1.md");
    holds(&after, &lone, &["Las gaviotas seguían"], &["Retocado"])?;
    holds(
        &after,
        "faro/branches/ep3-el-aviso/branch.md",
        &["Plan: llega un aviso"],
        &[],
    )
}

#[test]
fn a_chapter_titled_with_one_character_takes_them_as_its_point_of_view() -> Test {
    let after = converted_files()?;
    holds(
        &after,
        &format!("{EPISODE_1}/ch-01-ines/branch.md"),
        &["x-vivarium-point-of-view: \"/roots/characters/ines-moreno.md\""],
        &[],
    )?;
    holds(
        &after,
        &format!("{EPISODE_1}/ch-02-teo/branch.md"),
        &["x-vivarium-point-of-view: \"/roots/characters/teo-ramos.md\""],
        &[],
    )?;
    // The episode and its eve say nobody tells them.
    holds(
        &after,
        &format!("{EPISODE_1}/branch.md"),
        &[],
        &["x-vivarium-point-of-view"],
    )
}

#[test]
fn editorial_notes_are_kept_aside_and_a_quotation_of_the_author_stays() -> Test {
    let after = converted_files()?;
    let second = format!("{EPISODE_1}/ch-01-ines/part-2.md");
    holds(
        &after,
        &second,
        &["> Decía la carta: «Vuelve cuando quieras, pero vuelve»."],
        &[],
    )?;
    let notes = format!("{EPISODE_1}/notes.md");
    holds(
        &after,
        &notes,
        &[
            "**Guía.** Que Marta no sepa",
            "**Propuesta.** Cortar aquí",
            "**Retocado el 11 de diciembre.**",
        ],
        &[],
    )
}

#[test]
fn status_and_dates_come_from_the_table_of_the_guide_or_from_the_author() -> Test {
    let after = converted_files()?;
    let published = &["status: stable", "x-vivarium-published: 2026-11-27"];
    for part in [
        "ch-01-ines/part-1.md",
        "ch-02-teo/part-1.md",
        "eve-marta.md",
    ] {
        holds(&after, &format!("{EPISODE_1}/{part}"), published, &[])?;
    }
    let third = "faro/branches/ep2-la-tormenta/ch-03-ines/part-1.md";
    holds(
        &after,
        third,
        &["status: stable", "x-vivarium-published: 2026-11-20"],
        &[],
    )?;
    let fourth = "faro/branches/ep2-la-tormenta/ch-04-teo/part-1.md";
    holds(
        &after,
        fourth,
        &["status: draft"],
        &["x-vivarium-published"],
    )
}

#[test]
fn guides_at_chapter_and_episode_level_go_to_the_notes_and_the_prose_stays() -> Test {
    let after = converted_files()?;
    let notes = text(&after, &format!("{EPISODE_1}/notes.md"))?;
    for word in [
        "**Guía del episodio.** Que el faro pese",
        "**Guía.** Que Inés no llore todavía.",
    ] {
        assert!(notes.contains(word), "{word}");
    }
    holds(
        &after,
        &format!("{EPISODE_1}/branch.md"),
        &["Inés llega al muelle; Teo ya está allí."],
        &["Guía del episodio"],
    )?;
    let chapter = text(&after, &format!("{EPISODE_1}/ch-01-ines/branch.md"))?;
    assert!(!chapter.contains("Que Inés no llore"), "{chapter}");
    let lone = text(&after, &format!("{EPISODE_1}/ch-01-ines/part-1.md"))?;
    assert!(lone.contains("El agua estaba quieta."), "{lone}");
    Ok(())
}
