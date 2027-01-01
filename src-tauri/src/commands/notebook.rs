//! The Cuaderno: its notes and the decisions of the plot.

use super::{Reply, blocking};
use tauri::State;
use vivarium_engine::{
    BlockEdit, DecisionMark, DecisionReport, Engine, MarkedEntry, NoteDraft, NotePage, Notebook,
    NotebookEdit, NotebookEntry, RetiredFinding, RetiredPlace,
};

area! {
    notebook,
    knowledge_view,
    delete_notebook_entry,
    create_notebook_entry,
    read_note,
    create_note,
    save_note,
    keep_both_notes,
    decision_report,
    branch_retired,
    retired_everywhere,
    edit_notebook_entry,
    mark_decision,
    write_down_decision,
}

#[tauri::command]
async fn notebook(engine: State<'_, Engine>, work_id: String) -> Reply<Notebook> {
    blocking(&engine, move |engine| engine.notebook(&work_id)).await
}

/// Who knows what, computed from the roots that declare it.
#[tauri::command]
async fn knowledge_view(engine: State<'_, Engine>, work_id: String) -> Reply<Vec<NotebookEntry>> {
    blocking(&engine, move |engine| engine.knowledge_view(&work_id)).await
}

/// Takes an old note of the notebook out; a copy stays in the versions.
#[tauri::command]
async fn delete_notebook_entry(
    engine: State<'_, Engine>,
    work_id: String,
    id: String,
    base: String,
) -> Reply<()> {
    blocking(&engine, move |engine| {
        engine.delete_notebook_entry(&work_id, &id, &base)
    })
    .await
}

#[tauri::command]
async fn create_notebook_entry(
    engine: State<'_, Engine>,
    work_id: String,
    kind: String,
    title: String,
    about: Option<String>,
) -> Reply<NotebookEntry> {
    blocking(&engine, move |engine| {
        engine.create_notebook_entry(&work_id, &kind, &title, about.as_deref())
    })
    .await
}

/// A note of the notebook as its page writes it.
#[tauri::command]
async fn read_note(engine: State<'_, Engine>, work_id: String, id: String) -> Reply<NotePage> {
    blocking(&engine, move |engine| engine.read_note(&work_id, &id)).await
}

#[tauri::command]
async fn create_note(
    engine: State<'_, Engine>,
    work_id: String,
    title: String,
    edits: Vec<BlockEdit>,
) -> Reply<NotePage> {
    blocking(&engine, move |engine| {
        engine.create_note(&work_id, &title, edits)
    })
    .await
}

#[tauri::command]
async fn save_note(
    engine: State<'_, Engine>,
    work_id: String,
    id: String,
    draft: NoteDraft,
) -> Reply<NotebookEntry> {
    blocking(&engine, move |engine| {
        engine.save_note(&work_id, &id, draft)
    })
    .await
}

/// Both texts of a note another program changed, each in a version.
#[tauri::command]
async fn keep_both_notes(
    engine: State<'_, Engine>,
    work_id: String,
    id: String,
    draft: NoteDraft,
) -> Reply<bool> {
    blocking(&engine, move |engine| {
        engine.keep_both_notes(&work_id, &id, draft)
    })
    .await
}

#[tauri::command]
async fn decision_report(
    engine: State<'_, Engine>,
    work_id: String,
    decision_id: String,
) -> Reply<DecisionReport> {
    blocking(&engine, move |engine| {
        engine.decision_report(&work_id, &decision_id)
    })
    .await
}

#[tauri::command]
async fn branch_retired(
    engine: State<'_, Engine>,
    work_id: String,
    branch_id: String,
) -> Reply<Vec<RetiredFinding>> {
    blocking(&engine, move |engine| {
        engine.branch_retired(&work_id, &branch_id)
    })
    .await
}

/// Every text of a work that still tells a version a decision replaced, by document.
#[tauri::command]
async fn retired_everywhere(
    engine: State<'_, Engine>,
    work_id: String,
) -> Reply<Vec<RetiredPlace>> {
    blocking(&engine, move |engine| engine.retired_everywhere(&work_id)).await
}

/// Saves an entry's changes so that they can be taken back.
#[tauri::command]
async fn edit_notebook_entry(
    engine: State<'_, Engine>,
    work_id: String,
    id: String,
    base: String,
    edit: NotebookEdit,
) -> Reply<MarkedEntry> {
    blocking(&engine, move |engine| {
        engine.edit_notebook_entry(&work_id, &id, &base, &edit)
    })
    .await
}

/// Does one of a decision's actions.
#[tauri::command]
async fn mark_decision(
    engine: State<'_, Engine>,
    work_id: String,
    id: String,
    base: String,
    mark: DecisionMark,
) -> Reply<MarkedEntry> {
    blocking(&engine, move |engine| {
        engine.mark_decision(&work_id, &id, &base, mark)
    })
    .await
}

/// Writes down a new decision.
#[tauri::command]
async fn write_down_decision(
    engine: State<'_, Engine>,
    work_id: String,
    text: String,
) -> Reply<MarkedEntry> {
    blocking(&engine, move |engine| {
        engine.write_down_decision(&work_id, &text)
    })
    .await
}
