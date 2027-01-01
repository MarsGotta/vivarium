//! The inventory, the plan and the proposal, before anything is written.

use super::*;

#[test]
fn a_folder_whose_index_is_okf_but_not_vivariums_is_offered() -> Test {
    let (_dir, _space, engine) = started()?;
    let offers = engine.migration_offers();
    assert_eq!(offers.len(), 1);
    assert_eq!(offers[0].folder, FOLDER);
    assert_eq!(offers[0].title, "Las luces del muelle");
    Ok(())
}

#[test]
fn the_inventory_and_the_plan_read_the_folder_without_writing() -> Test {
    let (_dir, space, engine) = started()?;
    let before = files(&space)?;
    let view = engine.migration(FOLDER)?;
    assert_eq!(view.title, "Las luces del muelle");
    // The nine numbered files, and six notes of the graph the kit maps to roots.
    assert_eq!(view.inventory.bible, 9 + 6);
    // Three episode files and two guides.
    assert_eq!(view.inventory.manuscript, 5);
    let to = |from: &str| {
        view.plan
            .iter()
            .find(|row| row.from == from)
            .map(|row| row.to.clone())
    };
    assert_eq!(
        to("manuscrito/ep1-la-llegada.md").as_deref(),
        Some(
            "Episodio 1 · La llegada · 1 víspera, 2 capítulos, 3 partes · 5 notas editoriales aparte, en notes.md"
        )
    );
    assert_eq!(
        to("manuscrito/00-guia-y-estado.md").as_deref(),
        Some("Guía del manuscrito")
    );
    assert_eq!(to("biblia/03-escaleta.md").as_deref(), Some("outline.md"));
    assert_eq!(to("biblia/02-temporada-2.md").as_deref(), Some("zeed.md"));
    assert_eq!(to("biblia/08-reparto.md").as_deref(), Some("4 secciones"));
    assert!(
        view.plan
            .iter()
            .any(|row| row.from == "voice/" || row.to == "voice/")
    );
    assert_eq!(files(&space)?, before);
    assert!(!space.join(".vivarium").exists());
    Ok(())
}

/// What the Bible group of the proposal says each item of it becomes.
fn bible_kind(engine: &Engine, id: &str) -> Result<Option<BibleKind>, Box<dyn Error>> {
    let view = engine.migration(FOLDER)?;
    Ok(view.groups[0]
        .items
        .iter()
        .find(|item| item.id == id)
        .and_then(|item| item.kind))
}

#[test]
fn the_proposal_asks_about_the_bible_the_graph_and_the_documents_as_well() -> Test {
    let (_dir, space, engine) = started()?;
    propose(&engine, &space)?;
    let view = engine.migration(FOLDER)?;
    let kinds: Vec<GroupKind> = view.groups.iter().map(|group| group.kind).collect();
    assert_eq!(
        kinds,
        [
            GroupKind::Bible,
            GroupKind::Graph,
            GroupKind::Characters,
            GroupKind::Relationships,
            GroupKind::Secrets,
            GroupKind::Branches,
            GroupKind::Documents
        ]
    );
    Ok(())
}

#[test]
fn each_file_of_the_bible_starts_as_what_the_kit_says_it_is() -> Test {
    let (_dir, space, engine) = started()?;
    propose(&engine, &space)?;
    let guesses = [
        ("01-punto-de-partida.md", BibleKind::Reference),
        ("02-temporada-2.md", BibleKind::Seed),
        ("03-escaleta.md", BibleKind::Outline),
        ("04-ines-moreno.md", BibleKind::Character),
        ("07-relaciones.md", BibleKind::Relationship),
        ("08-reparto.md", BibleKind::Cast),
        ("08-reparto.md#0", BibleKind::Character),
    ];
    for (file, kind) in guesses {
        let id = format!("bible:biblia/{file}");
        assert_eq!(bible_kind(&engine, &id)?, Some(kind), "{file}");
    }
    Ok(())
}

#[test]
fn the_author_chooses_another_kind_and_cannot_choose_one_the_item_does_not_offer() -> Test {
    let (_dir, space, engine) = started()?;
    propose(&engine, &space)?;
    let pair = "bible:biblia/06-ines-y-teo.md";
    engine.set_migration_kind(FOLDER, pair, BibleKind::Reference)?;
    assert_eq!(bible_kind(&engine, pair)?, Some(BibleKind::Reference));
    let nope = engine.set_migration_kind(FOLDER, "bible:biblia/nope.md", BibleKind::Place);
    assert!(nope.is_err());
    let section = "bible:biblia/08-reparto.md#0";
    assert!(
        engine
            .set_migration_kind(FOLDER, section, BibleKind::Seed)
            .is_err()
    );
    Ok(())
}

/// The day the proposal gives the branch `id`, when it gives one.
fn day_of(engine: &Engine, id: &str) -> Result<Option<String>, Box<dyn Error>> {
    let view = engine.migration(FOLDER)?;
    let item = view.groups.iter().flat_map(|group| &group.items);
    let found = item.into_iter().find(|item| item.id == id);
    Ok(found.ok_or("no such branch")?.published.clone())
}

#[test]
fn an_empty_day_says_a_branch_is_a_draft_and_none_takes_the_word_back() -> Test {
    let (_dir, space, engine) = started()?;
    propose(&engine, &space)?;
    let id = "branches:manuscrito/ep1-la-llegada.md#0";
    let before = day_of(&engine, id)?;
    engine.set_migration_published(FOLDER, id, Some("2026-11-27".to_owned()))?;
    assert_eq!(day_of(&engine, id)?.as_deref(), Some("2026-11-27"));
    engine.set_migration_published(FOLDER, id, Some("  ".to_owned()))?;
    assert_eq!(day_of(&engine, id)?, None);
    engine.set_migration_published(FOLDER, id, None)?;
    assert_eq!(day_of(&engine, id)?, before);
    Ok(())
}

#[test]
fn nothing_converts_before_every_group_that_is_asked_has_an_answer() -> Test {
    let (_dir, space, engine) = started()?;
    propose(&engine, &space)?;
    for kind in [
        GroupKind::Characters,
        GroupKind::Relationships,
        GroupKind::Secrets,
        GroupKind::Branches,
    ] {
        engine.decide_migration_group(FOLDER, kind, GroupDecision::Accepted)?;
    }
    // The bible, the graph and the documents are still to decide.
    assert!(engine.apply_migration(FOLDER).is_err());
    Ok(())
}
