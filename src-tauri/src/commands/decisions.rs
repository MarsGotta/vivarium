//! What the author decided about the plot, and where the replaced version is still told.

use super::{Reply, blocking};
use tauri::State;
use vivarium_engine::{
    CloseDecision, CloseProposal, DecisionReport, Engine, PlotDecision, RetiredFinding, ReviewStage,
};

area! {
    plot_decisions,
    decision_report,
    branch_retired,
    propagation,
    run_propagation,
    decide_propagation,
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
