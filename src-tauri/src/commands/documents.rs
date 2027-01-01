//! The documents of the space and of a work, the tone guide and the outline.

use super::{Reply, blocking};
use tauri::State;
use vivarium_engine::{
    BlockEdit, BranchMove, DocumentViewAction, DocumentViewData, DocumentViewReceipt, Engine,
    GuideViewAction, OutlineChange, OutlineMoveCheck, OutlineNaming, OutlinePerson, OutlineReceipt,
    OutlineReference, OutlineStructure, PracticeGuide, SaveReceipt, SpaceDocument,
    SpaceDocumentView,
};

area! {
    outline_structure,
    outline_references,
    outline_people,
    document_view,
    guide_view,
    document_view_action,
    guide_view_action,
    outline_naming,
    set_outline_name,
    outline_move_check,
    outline_change,
    outline_undo,
    practice_guide,
    open_space_document,
    peek_space_document,
    save_space_document_edits,
    create_space_document,
}

/// The work in reading order, section by section, for the outline's view.
#[tauri::command]
async fn outline_structure(engine: State<'_, Engine>, work_id: String) -> Reply<OutlineStructure> {
    blocking(&engine, move |engine| engine.outline_structure(&work_id)).await
}

/// The words of the outline's texts that name a branch, for the links it shows.
#[tauri::command]
async fn outline_references(
    engine: State<'_, Engine>,
    work_id: String,
    texts: Vec<String>,
) -> Reply<Vec<Vec<OutlineReference>>> {
    blocking(&engine, move |engine| {
        engine.outline_references(&work_id, &texts)
    })
    .await
}

/// The names of the people a table cell of the outline lists, for the links it shows.
#[tauri::command]
async fn outline_people(
    engine: State<'_, Engine>,
    work_id: String,
    texts: Vec<String>,
) -> Reply<Vec<Vec<OutlinePerson>>> {
    blocking(&engine, move |engine| {
        engine.outline_people(&work_id, &texts)
    })
    .await
}

/// What the Vista of one of the work's documents shows. Nothing is written.
#[tauri::command]
async fn document_view(
    engine: State<'_, Engine>,
    work_id: String,
    document_id: String,
) -> Reply<DocumentViewData> {
    blocking(&engine, move |engine| {
        engine.document_view(&work_id, &document_id)
    })
    .await
}

/// What the Vista of the practice guide shows. Nothing is written.
#[tauri::command]
async fn guide_view(engine: State<'_, Engine>) -> Reply<DocumentViewData> {
    blocking(&engine, move |engine| engine.guide_view()).await
}

/// «Decidir» or «Descartar» on one paragraph of the open document, over the bytes the editor was based on.
#[tauri::command]
async fn document_view_action(
    engine: State<'_, Engine>,
    work_id: String,
    document_id: String,
    base: String,
    action: DocumentViewAction,
) -> Reply<DocumentViewReceipt> {
    blocking(&engine, move |engine| {
        engine.document_view_action(&work_id, &document_id, &base, &action)
    })
    .await
}

/// «Dar por asentado» or ticking an item of the list before publishing, on the practice guide, over the bytes its view
/// was read from.
#[tauri::command]
async fn guide_view_action(
    engine: State<'_, Engine>,
    base: String,
    action: GuideViewAction,
) -> Reply<DocumentViewReceipt> {
    blocking(&engine, move |engine| {
        engine.guide_view_action(&base, &action)
    })
    .await
}

/// What the work calls its outline, and what its kit calls it; none when its kit has no outline.
#[tauri::command]
async fn outline_naming(
    engine: State<'_, Engine>,
    work_id: String,
) -> Reply<Option<OutlineNaming>> {
    blocking(&engine, move |engine| engine.outline_naming(&work_id)).await
}

/// Gives the work's outline the author's own name, or its kit's back when the name is empty.
#[tauri::command]
async fn set_outline_name(
    engine: State<'_, Engine>,
    work_id: String,
    name: Option<String>,
) -> Reply<OutlineNaming> {
    blocking(&engine, move |engine| {
        engine.set_outline_name(&work_id, name.as_deref())
    })
    .await
}

/// Whether a move on the Escaleta's Tablero would break the story's chronology. Nothing is written.
#[tauri::command]
async fn outline_move_check(
    engine: State<'_, Engine>,
    work_id: String,
    branch_id: String,
    action: BranchMove,
) -> Reply<OutlineMoveCheck> {
    blocking(&engine, move |engine| {
        engine.outline_move_check(&work_id, &branch_id, &action)
    })
    .await
}

/// Makes one change the Escaleta's views ask for.
#[tauri::command]
async fn outline_change(
    engine: State<'_, Engine>,
    work_id: String,
    change: OutlineChange,
) -> Reply<OutlineReceipt> {
    blocking(&engine, move |engine| {
        engine.outline_change(&work_id, &change)
    })
    .await
}

/// «Deshacer» on the last move of the Escaleta.
#[tauri::command]
async fn outline_undo(engine: State<'_, Engine>, work_id: String, token: String) -> Reply<()> {
    blocking(&engine, move |engine| engine.outline_undo(&work_id, &token)).await
}

/// What the author practises now, read from the practice guide.
#[tauri::command]
async fn practice_guide(engine: State<'_, Engine>) -> Reply<PracticeGuide> {
    blocking(&engine, |engine| engine.practice_guide()).await
}

/// Reads a document the author keeps in the space itself: the practice guide or its log.
#[tauri::command]
async fn open_space_document(
    engine: State<'_, Engine>,
    document: SpaceDocument,
) -> Reply<SpaceDocumentView> {
    blocking(&engine, move |engine| engine.open_space_document(document)).await
}

/// Reads a document of the space as the file holds it now, while the author's own text still waits to be saved over it.
#[tauri::command]
async fn peek_space_document(
    engine: State<'_, Engine>,
    document: SpaceDocument,
) -> Reply<SpaceDocumentView> {
    blocking(&engine, move |engine| engine.peek_space_document(document)).await
}

/// Saves what the editor holds for the open document of the space, over the blocks it was read as.
#[tauri::command]
async fn save_space_document_edits(
    engine: State<'_, Engine>,
    document: SpaceDocument,
    edits: Vec<BlockEdit>,
    base: String,
    keep_mine: bool,
) -> Reply<SaveReceipt> {
    blocking(&engine, move |engine| {
        engine.save_space_document_edits(document, edits, &base, keep_mine)
    })
    .await
}

/// Creates a document of the space from the kit's starting text, unless it exists.
#[tauri::command]
async fn create_space_document(
    engine: State<'_, Engine>,
    document: SpaceDocument,
) -> Reply<SpaceDocumentView> {
    blocking(&engine, move |engine| {
        engine.create_space_document(document)
    })
    .await
}
