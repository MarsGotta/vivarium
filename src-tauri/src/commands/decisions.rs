//! What the author decided about the plot, and where the replaced version is still told.

use super::{Reply, blocking};
use tauri::State;
use vivarium_engine::BlockEdit;
use vivarium_engine::{
    CloseDecision, CloseProposal, DecisionMark, DecisionReport, Engine, KnowledgeView, MarkedEntry,
    NoteDraft, NotePage, Notebook, NotebookEdit, NotebookEntry, OutlinePerson, OutlineReference,
    OutlineStructure, PlotDecision, RetiredFinding, RetiredPlace, ReviewStage,
};

area! {
    notebook,
    knowledge_view,
    outline_structure,
    outline_references,
    outline_people,
    create_notebook_entry,
    delete_notebook_entry,
    save_notebook_entry,
    edit_notebook_entry,
    read_note,
    create_note,
    save_note,
    keep_both_notes,
    mark_decision,
    write_down_decision,
    plot_decisions,
    decision_report,
    branch_retired,
    retired_everywhere,
    broken_links,
    propagation,
    run_propagation,
    decide_propagation,
}

#[tauri::command]
async fn notebook(engine: State<'_, Engine>, work_id: String) -> Reply<Notebook> {
    blocking(&engine, move |engine| engine.notebook(&work_id)).await
}

/// Who knows what, computed from the roots that declare it.
#[tauri::command]
async fn knowledge_view(engine: State<'_, Engine>, work_id: String) -> Reply<KnowledgeView> {
    blocking(&engine, move |engine| engine.knowledge_view(&work_id)).await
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

#[tauri::command]
async fn save_notebook_entry(
    engine: State<'_, Engine>,
    work_id: String,
    id: String,
    base: String,
    edit: NotebookEdit,
) -> Reply<NotebookEntry> {
    blocking(&engine, move |engine| {
        engine.save_notebook_entry(&work_id, &id, &base, &edit)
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
async fn plot_decisions(engine: State<'_, Engine>, work_id: String) -> Reply<Vec<PlotDecision>> {
    blocking(&engine, move |engine| engine.plot_decisions(&work_id)).await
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

/// Every file of the space with a link to a file or a heading that is not there.
#[tauri::command]
async fn broken_links(engine: State<'_, Engine>) -> Reply<Vec<vivarium_engine::LinkFile>> {
    blocking(&engine, |engine| engine.broken_links()).await
}

#[tauri::command]
async fn propagation(
    engine: State<'_, Engine>,
    work_id: String,
    decision_id: String,
) -> Reply<Vec<CloseProposal>> {
    blocking(&engine, move |engine| {
        engine.propagation(&work_id, &decision_id)
    })
    .await
}

#[tauri::command]
async fn run_propagation(
    engine: State<'_, Engine>,
    work_id: String,
    decision_id: String,
) -> Reply<ReviewStage> {
    blocking(&engine, move |engine| {
        engine.run_propagation(&work_id, &decision_id)
    })
    .await
}

#[tauri::command]
async fn decide_propagation(
    engine: State<'_, Engine>,
    work_id: String,
    decision_id: String,
    id: String,
    choice: CloseDecision,
) -> Reply<()> {
    blocking(&engine, move |engine| {
        engine.decide_propagation(&work_id, &decision_id, &id, choice)
    })
    .await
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
