//! The Vista of the work's documents and of the practice guide (P19): what each view shows, read from the text,
//! and the two changes a view makes to one paragraph.

use super::{Reply, blocking};
use crate::shell;
use tauri::State;
use vivarium_engine::{
    BranchMove, DocumentViewAction, DocumentViewData, DocumentViewReceipt, Engine, GuideViewAction,
    OutlineChange, OutlineMoveCheck, OutlineNaming, OutlineReceipt,
};

area! {
    document_view,
    guide_view,
    document_view_action,
    guide_view_action,
    outline_naming,
    set_outline_name,
    outline_move_check,
    outline_change,
    outline_undo,
    how_tos,
}

/// What the Vista of one of the work's documents shows. Nothing is written.
#[tauri::command]
async fn document_view(
    engine: State<'_, Engine>,
    work_id: String,
    document_id: String,
) -> Reply<DocumentViewData> {
    blocking(&engine, move |engine| {
        engine.document_view(&work_id, &document_id, &shell::decision_date())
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
        engine.document_view_action(
            &work_id,
            &document_id,
            &base,
            &action,
            &shell::decision_date(),
        )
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
        engine.guide_view_action(&base, &action, &shell::decision_date())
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

/// The views whose explanation the author has already seen; `seen` adds one and `again` takes one back.
#[tauri::command]
async fn how_tos(
    engine: State<'_, Engine>,
    seen: Option<String>,
    again: Option<String>,
) -> Reply<Vec<String>> {
    blocking(&engine, move |engine| {
        engine.how_tos(seen.as_deref(), again.as_deref())
    })
    .await
}
