//! «Preparar para la vista»: the AI proposes the marks a document's view recognises, and the author
//! accepts or sets aside each paragraph it proposes.

use super::{Reply, blocking};
use tauri::State;
use vivarium_engine::{
    Engine, ParagraphProposal, ViewDocument, ViewMarksOutcome, ViewMarksReading,
};

area! {
    view_marks_reading,
    run_view_marks,
    run_head_example,
    stop_view_marks,
    paragraph_proposals,
    accept_paragraph_proposal,
    dismiss_paragraph_proposal,
}

/// How many paragraphs of a document carry no mark its view recognises. Nothing is asked of the AI.
#[tauri::command]
async fn view_marks_reading(
    engine: State<'_, Engine>,
    document: ViewDocument,
) -> Reply<ViewMarksReading> {
    blocking(&engine, move |engine| engine.view_marks_reading(&document)).await
}

/// Asks the AI for the marks a document's paragraphs lack, and waits for it.
#[tauri::command]
async fn run_view_marks(
    engine: State<'_, Engine>,
    document: ViewDocument,
) -> Reply<ViewMarksOutcome> {
    blocking(&engine, move |engine| engine.run_view_marks(&document)).await
}

/// Asks the AI for one example paragraph of the head of the Tono at `block`, and waits for it.
#[tauri::command]
async fn run_head_example(
    engine: State<'_, Engine>,
    document: ViewDocument,
    block: u32,
) -> Reply<ViewMarksOutcome> {
    blocking(&engine, move |engine| {
        engine.run_head_example(&document, block)
    })
    .await
}

/// Stops the run that is proposing marks.
#[tauri::command]
async fn stop_view_marks(engine: State<'_, Engine>) -> Reply<()> {
    blocking(&engine, move |engine| {
        engine.stop_view_marks();
        Ok(())
    })
    .await
}

/// The paragraphs the AI proposed for a document and the author has not decided.
#[tauri::command]
async fn paragraph_proposals(
    engine: State<'_, Engine>,
    document: ViewDocument,
) -> Reply<Vec<ParagraphProposal>> {
    blocking(&engine, move |engine| engine.paragraph_proposals(&document)).await
}

/// Writes a proposed paragraph in its document, over the revision it was read at.
#[tauri::command]
async fn accept_paragraph_proposal(
    engine: State<'_, Engine>,
    document: ViewDocument,
    id: String,
) -> Reply<()> {
    blocking(&engine, move |engine| {
        engine.accept_paragraph_proposal(&document, &id)
    })
    .await
}

/// Sets a proposed paragraph aside: nothing of the document changes.
#[tauri::command]
async fn dismiss_paragraph_proposal(
    engine: State<'_, Engine>,
    document: ViewDocument,
    id: String,
) -> Reply<()> {
    blocking(&engine, move |engine| {
        engine.dismiss_paragraph_proposal(&document, &id)
    })
    .await
}
