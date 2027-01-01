//! The Vista of the work's documents through the engine, on a real author space: what the Semilla's view reads, the
//! ids its cards carry (the editor's), and «Decidir» and «Descartar», which change only the paragraph they name.

use std::fs;

use crate::base::error::EngineError;
use crate::documents::views::{
    DocumentView, DocumentViewAction, DocumentViewData, ZeedDecisionState, ZeedView,
};
use crate::store::{self, Directory};
use crate::team::api::tests::tool_server::{PART_2, Run, Test, WORK};
use crate::text::payload::{Block, BlockEdit, Run as TextRun};

const NOW: &str = "2026-12-19T12:00:00Z";

/// The space served on the day these views are read.
fn opened() -> Result<Run, Box<dyn std::error::Error>> {
    crate::team::api::tests::tool_server::opened_at(NOW)
}

const SEED: &str = "---\ntype: Zeed\n---\n\n# Temporada 1: lo que has decidido\n\nAquí queda lo que se decidió.\n\n**Título decidido: *Mareas de tinta*.** Nora guarda las cartas e Iris quiere leerlas. Lo demás va en el manuscrito.\n\n**Las cartas son de Nora (decidido).** Solo se cuenta lo que dicen las cartas. Lo que se guarda para el final es que Iris las queme.\n\n**Iris confía en el faro (propuesta).** Que sea Theo quien le cuente lo del naufragio.\n\n| Hilo | Estado |\n| --- | --- |\n| Nora | Decidido |\n";

fn write(run: &Run, file: &str, text: &str) -> Result<(), Box<dyn std::error::Error>> {
    Ok(fs::write(run.space.path().join(WORK).join(file), text)?)
}

fn read(run: &Run, file: &str) -> Result<String, Box<dyn std::error::Error>> {
    Ok(fs::read_to_string(run.space.path().join(WORK).join(file))?)
}

/// A work with the long-form kit, two characters, the Semilla, the Tono and the Escaleta.
fn seeded() -> Result<Run, Box<dyn std::error::Error>> {
    let run = opened()?;
    let work = run.space.path().join(WORK);
    write(
        &run,
        "index.md",
        "---\nokf_version: \"0.3\"\ntitle: Tidewater\nx-vivarium-kit: long-form-narrative\n---\n",
    )?;
    fs::create_dir_all(work.join("roots/characters"))?;
    write(
        &run,
        "roots/characters/nora.md",
        "---\ntype: Character\ntitle: Nora\n---\n\nVigila el puerto.\n",
    )?;
    write(
        &run,
        "roots/characters/iris.md",
        "---\ntype: Character\ntitle: Iris\n---\n\nLee lo que no debe.\n",
    )?;
    write(&run, "zeed.md", SEED)?;
    write(
        &run,
        "tone.md",
        "---\ntype: Tone\n---\n\n**Con Nora.** Frases cortas.\n\nSin adverbios.\n",
    )?;
    write(
        &run,
        "outline.md",
        "---\ntype: Outline\n---\n\n## 4 · La carta perdida\n\nEmpieza el 11 de octubre. Iris vuelve en 8 (II).\n",
    )?;
    Ok(run)
}

fn zeed_of(data: DocumentViewData) -> Result<ZeedView, Box<dyn std::error::Error>> {
    match data.view {
        DocumentView::Zeed { zeed } => Ok(*zeed),
        _ => Err("not the Semilla's view".into()),
    }
}

#[test]
fn the_seed_view_reads_its_parts_with_the_ids_the_editor_holds() -> Test {
    let run = seeded()?;
    let opened = run.engine.open_branch(WORK, "zeed.md")?;
    let data = run.engine.document_view(WORK, "zeed.md")?;
    assert_eq!(data.revision, opened.revision);
    let zeed = zeed_of(data)?;
    assert_eq!(zeed.label.as_deref(), Some("Temporada 1"));
    assert_eq!(zeed.title.as_deref(), Some("Mareas de tinta"));
    let premise: String = zeed
        .premise
        .iter()
        .map(|segment| segment.text.as_str())
        .collect();
    assert_eq!(premise, "Nora guarda las cartas e Iris quiere leerlas.");
    let named: Vec<_> = zeed
        .premise
        .iter()
        .filter_map(|segment| segment.root.as_deref())
        .collect();
    assert_eq!(named.len(), 2, "both names are mentions: {named:?}");
    let ids: Vec<&str> = opened.blocks.iter().map(Block::id).collect();
    let cards: Vec<_> = zeed
        .decisions
        .iter()
        .map(|card| (card.block_id.as_str(), card.state.clone()))
        .collect();
    assert_eq!(
        cards,
        [
            (ids[3], ZeedDecisionState::Decided { on: None }),
            (ids[3], ZeedDecisionState::KeptForEnd),
            (ids[4], ZeedDecisionState::Proposed),
        ]
    );
    assert_eq!(zeed.new_decision, "(decidido el 19 de diciembre de 2026)");
    assert_eq!(zeed.decisions_end.as_deref(), Some(ids[4]));
    // The heading's section holds notes: the heading, the first paragraph and the table stay, as the author wrote them.
    let notes: Vec<&str> = zeed.notes.iter().map(Block::id).collect();
    assert_eq!(notes, [ids[0], ids[1], ids[5]]);
    assert_eq!(zeed.links.outline.as_deref(), Some("outline.md"));
    assert_eq!(zeed.links.tone.as_deref(), Some("tone.md"));
    assert_eq!(zeed.links.people, 2);
    assert_eq!(zeed.links.people_label.as_deref(), Some("Personajes"));
    Ok(())
}

#[test]
fn a_card_names_the_paragraph_by_the_id_the_editor_gave_it() -> Test {
    let run = seeded()?;
    let opened = run.engine.open_branch(WORK, "zeed.md")?;
    let mut edits: Vec<BlockEdit> = opened
        .blocks
        .iter()
        .cloned()
        .map(Block::unchanged_edit)
        .collect();
    edits.push(BlockEdit::Paragraph {
        id: Some("nueva-1".to_owned()),
        runs: vec![TextRun {
            text: "Nora vuelve al faro (decidido el 2 de enero).".to_owned(),
            bold: false,
            italic: false,
            strike: false,
            code: false,
            link: None,
        }],
    });
    run.engine
        .save_branch(WORK, "zeed.md", edits, &opened.revision, false, None)?;
    let zeed = zeed_of(run.engine.document_view(WORK, "zeed.md")?)?;
    let last = zeed.decisions.last().ok_or("no card")?;
    assert_eq!(last.block_id, "nueva-1");
    // With no lead of its own, the card takes the heading it stands under.
    assert_eq!(last.title, "Temporada 1: lo que has decidido");
    Ok(())
}

#[test]
fn deciding_rewrites_only_that_paragraphs_marker_through_the_store() -> Test {
    let run = seeded()?;
    let opened = run.engine.open_branch(WORK, "zeed.md")?;
    let proposal = opened.blocks[4].id().to_owned();
    let receipt = run.engine.document_view_action(
        WORK,
        "zeed.md",
        &opened.revision,
        &DocumentViewAction::Decide { block_id: proposal },
    )?;
    assert_ne!(receipt.revision, opened.revision);
    let expected = SEED.replacen("(propuesta)", "(decidido el 19 de diciembre de 2026)", 1);
    assert_eq!(read(&run, "zeed.md")?, expected);
    let zeed = zeed_of(run.engine.document_view(WORK, "zeed.md")?)?;
    assert!(
        zeed.decisions
            .iter()
            .all(|card| card.state != ZeedDecisionState::Proposed)
    );
    Ok(())
}

#[test]
fn discarding_takes_only_that_paragraph_out_of_the_file() -> Test {
    let run = seeded()?;
    let opened = run.engine.open_branch(WORK, "zeed.md")?;
    let proposal = opened.blocks[4].id().to_owned();
    run.engine.document_view_action(
        WORK,
        "zeed.md",
        &opened.revision,
        &DocumentViewAction::Discard { block_id: proposal },
    )?;
    let paragraph = "**Iris confía en el faro (propuesta).** Que sea Theo quien le cuente lo del naufragio.\n\n";
    assert_eq!(read(&run, "zeed.md")?, SEED.replacen(paragraph, "", 1));
    Ok(())
}

#[test]
fn a_view_change_over_a_file_changed_outside_writes_nothing() -> Test {
    let run = seeded()?;
    let opened = run.engine.open_branch(WORK, "zeed.md")?;
    let outside = format!("{SEED}\nOtra mano escribió esto.\n");
    write(&run, "zeed.md", &outside)?;
    let proposal = opened.blocks[4].id().to_owned();
    let refused = run.engine.document_view_action(
        WORK,
        "zeed.md",
        &opened.revision,
        &DocumentViewAction::Decide { block_id: proposal },
    );
    assert!(
        matches!(refused, Err(EngineError::ExternalEditConflict)),
        "{refused:?}"
    );
    assert_eq!(read(&run, "zeed.md")?, outside);
    Ok(())
}

#[test]
fn the_other_documents_show_their_recognised_blocks_and_their_notes() -> Test {
    let run = seeded()?;
    // The Tono draws its own view (tone_guide_tests): a lead that is no head and no dial is a note.
    let tone = run.engine.document_view(WORK, "tone.md")?;
    let DocumentView::Tone { tone } = tone.view else {
        return Err("not the Tono's view".into());
    };
    assert!(tone.heads.is_empty() && tone.dials.iter().all(|dial| dial.block_id.is_none()));
    assert_eq!(tone.notes.len(), 2);
    let outline = run.engine.document_view(WORK, "outline.md")?;
    // P19: the Escaleta draws its own views (Recorrido and Tablero) and leaves the rest as notes.
    let DocumentView::Outline { view, outline } = outline.view else {
        return Err("not the Escaleta's view".into());
    };
    assert!(outline.is_some(), "the kit's outline is drawn");
    assert!(view.cards.is_empty());
    assert_eq!(
        view.notes.len(),
        2,
        "the heading and its paragraph are notes"
    );
    assert!(matches!(
        run.engine.document_view(WORK, "branches/nope.md"),
        Err(EngineError::NotFound(_))
    ));
    Ok(())
}

/// The Semilla at three moments of its history: the decision is proposed, then decided with no day, then said again.
fn history_of(decided: &str) -> [(String, &'static str); 3] {
    let proposed = SEED.replace("(decidido)", "(propuesta)");
    [
        (proposed, "2026-10-03T12:00:00Z"),
        (SEED.to_owned(), "2026-11-14T12:00:00Z"),
        (decided.to_owned(), "2026-12-01T12:00:00Z"),
    ]
}

fn seeded_with_versions(texts: &[(String, &str)]) -> Result<Run, Box<dyn std::error::Error>> {
    let run = crate::team::api::tests::tool_server::started_at(NOW)?;
    let init = std::process::Command::new("git")
        .args(["init", "-q"])
        .current_dir(run.space.path())
        .status()?;
    assert!(init.success());
    run.open_work()?;
    let work = run.space.path().join(WORK);
    for (text, date) in texts {
        write(&run, "zeed.md", text)?;
        let directory = Directory::open(&work)?;
        assert!(
            store::record_with(
                run.space.path(),
                &directory,
                std::path::Path::new("zeed.md"),
                "Una versión",
                date,
                None,
            )
            .is_some(),
            "the version is recorded"
        );
    }
    Ok(run)
}

fn day_of_card(zeed: &ZeedView, title: &str) -> Option<u32> {
    zeed.decisions
        .iter()
        .find(|card| card.title == title)
        .and_then(|card| card.decided_in_history)
}

// scenario: docview-8
#[test]
fn a_decision_with_no_day_gets_the_day_its_marker_first_appeared_in_the_versions() -> Test {
    let later = SEED.replace("Solo se cuenta", "Se cuenta solo");
    let run = seeded_with_versions(&history_of(&later))?;
    let zeed = zeed_of(run.engine.document_view(WORK, "zeed.md")?)?;
    let first = day_of_card(&zeed, "Las cartas son de Nora").ok_or("a day from the history")?;
    // 14 November 2026, noon UTC: the version that first has it decided, not the one that proposed it nor the last.
    assert_eq!(first, 1_794_657_600, "the day the marker first appeared");
    assert_eq!(
        day_of_card(&zeed, "Iris confía en el faro"),
        None,
        "a proposal has no day"
    );
    Ok(())
}

// scenario: docview-8
#[test]
fn the_days_are_read_from_the_versions_once_for_each_revision_of_the_file() -> Test {
    let run = seeded_with_versions(&history_of(SEED))?;
    let first = zeed_of(run.engine.document_view(WORK, "zeed.md")?)?;
    let kept = run.space.path().join(".vivarium/cache/decided-days");
    let files: Vec<_> = fs::read_dir(&kept)?.collect::<Result<_, _>>()?;
    assert_eq!(files.len(), 1, "the answer is kept under .vivarium/cache");
    // Another view of the same bytes reads the cache, not the versions: they can be gone.
    fs::remove_dir_all(run.space.path().join(".git"))?;
    let again = zeed_of(run.engine.document_view(WORK, "zeed.md")?)?;
    assert_eq!(
        day_of_card(&again, "Las cartas son de Nora"),
        day_of_card(&first, "Las cartas son de Nora")
    );
    assert!(day_of_card(&again, "Las cartas son de Nora").is_some());
    Ok(())
}

// scenario: docview-8
#[test]
fn a_decision_not_yet_in_any_version_shows_no_day_and_nothing_is_kept() -> Test {
    let run = seeded_with_versions(&history_of(SEED)[..1])?;
    write(&run, "zeed.md", SEED)?;
    let zeed = zeed_of(run.engine.document_view(WORK, "zeed.md")?)?;
    assert_eq!(day_of_card(&zeed, "Las cartas son de Nora"), None);
    assert!(
        !run.space
            .path()
            .join(".vivarium/cache/decided-days")
            .exists(),
        "an answer read before the versions caught up is not kept"
    );
    Ok(())
}

// scenario: docview-8
#[test]
fn a_decision_whose_marker_says_its_day_asks_no_version() -> Test {
    let dated = SEED.replace("(decidido)", "(decidido el 2 de octubre de 2026)");
    let run = seeded_with_versions(&[(dated, "2026-10-03T12:00:00Z")])?;
    let zeed = zeed_of(run.engine.document_view(WORK, "zeed.md")?)?;
    assert_eq!(day_of_card(&zeed, "Las cartas son de Nora"), None);
    assert!(
        !run.space
            .path()
            .join(".vivarium/cache/decided-days")
            .exists()
    );
    Ok(())
}

// scenario: order-11
#[test]
fn the_plans_item_for_the_open_part_is_found_by_the_name_the_outlines_reader_recognises() -> Test {
    let run = seeded()?;
    write(
        &run,
        "branches/ep3-harvest-festival/branch.md",
        "---\ntype: Branch\nx-vivarium-level: episode\nstatus: stable\nx-vivarium-order: 3\n---\n\nUn plan.\n\n**Cuándo.** El 3 de octubre.\n\n- **Parte (I).** Nora vuelve sola.\n- **Parte (II).** Iris descubre el hueco en la pared y lo calla. Nadie lo sabe.\n",
    )?;
    let part = PART_2;
    run.engine.open_branch(WORK, part)?;
    let prepared = run
        .engine
        .branch_preparation(WORK, part)?
        .ok_or("a preparation")?;
    assert_eq!(
        prepared.part_item.as_deref(),
        Some("Iris descubre el hueco en la pared y lo calla. Nadie lo sabe."),
        "«Parte (II)» names this part inside the episode's plan"
    );
    write(
        &run,
        "branches/ep3-harvest-festival/branch.md",
        "---\ntype: Branch\nx-vivarium-level: episode\nstatus: stable\nx-vivarium-order: 3\n---\n\nUn plan sin nombres de parte.\n\nOtra cosa.\n",
    )?;
    let named_nothing = run
        .engine
        .branch_preparation(WORK, part)?
        .ok_or("a preparation")?;
    assert_eq!(named_nothing.part_item, None);
    assert!(
        named_nothing.plan.is_some(),
        "the plan itself is still there"
    );
    Ok(())
}

// scenario: docview-9
#[test]
fn the_seed_gives_the_sign_between_the_two_people_and_the_root_the_people_chip_opens() -> Test {
    let run = seeded()?;
    write(
        &run,
        "zeed.md",
        "---\ntype: Zeed\n---\n\n## Las dos\n\n**Nora.** La que guarda. Quiere que nadie lea las cartas.\n\nEn la temporada 1 era al revés. Iris guardaba.\n\n**Iris.** La que pregunta. Quiere leerlas.\n",
    )?;
    let opened = run.engine.open_branch(WORK, "zeed.md")?;
    let zeed = zeed_of(run.engine.document_view(WORK, "zeed.md")?)?;
    let swap = zeed.swap.ok_or("the sign between the people")?;
    assert_eq!(swap.text, "En la temporada 1 era al revés");
    assert_eq!(swap.block_id, opened.blocks[2].id());
    assert!(
        !zeed.notes.iter().any(|note| note.id() == swap.block_id),
        "the sign is no note"
    );
    assert_eq!(zeed.people.len(), 2);
    assert!(
        zeed.links.watches_decisions,
        "the kit watches its decisions"
    );
    assert_eq!(
        zeed.links.people_root.as_deref(),
        Some("roots/characters/iris.md"),
        "the chip opens the first of the people, in the order of the roots"
    );
    Ok(())
}
