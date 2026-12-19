//! The Vista of the work's documents through the engine, on a real author space: what the Semilla's view reads, the
//! ids its cards carry (the editor's), and «Decidir» and «Descartar», which change only the paragraph they name.

use std::fs;

use super::tool_server_tests::{Run, Test, WORK, opened};
use crate::document_views::{
    DocumentView, DocumentViewAction, DocumentViewData, ZeedDecisionState, ZeedView,
};
use crate::error::EngineError;
use crate::payload::{Block, BlockEdit, Run as TextRun};

const TODAY: &str = "2026-12-19";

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
    let data = run.engine.document_view(WORK, "zeed.md", TODAY)?;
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
    let zeed = zeed_of(run.engine.document_view(WORK, "zeed.md", TODAY)?)?;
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
        TODAY,
    )?;
    assert_ne!(receipt.revision, opened.revision);
    let expected = SEED.replacen("(propuesta)", "(decidido el 19 de diciembre de 2026)", 1);
    assert_eq!(read(&run, "zeed.md")?, expected);
    let zeed = zeed_of(run.engine.document_view(WORK, "zeed.md", TODAY)?)?;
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
        TODAY,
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
        TODAY,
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
    let tone = run.engine.document_view(WORK, "tone.md", TODAY)?;
    let DocumentView::Tone { tone } = tone.view else {
        return Err("not the Tono's view".into());
    };
    assert!(tone.heads.is_empty() && tone.dials.iter().all(|dial| dial.block_id.is_none()));
    assert_eq!(tone.notes.len(), 2);
    let outline = run.engine.document_view(WORK, "outline.md", TODAY)?;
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
        run.engine.document_view(WORK, "branches/nope.md", TODAY),
        Err(EngineError::NotFound(_))
    ));
    Ok(())
}
