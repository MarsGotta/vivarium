//! The publication state of a part, its calendar and its outputs.

use super::{Reply, blocking};
use crate::{author_folder, shell};
use tauri::{AppHandle, State};
use vivarium_engine::{
    Calendar, Deliveries, DeliveryMove, Engine, EngineError, OutputsReceipt, PublicationChange,
    StateReceipt, Undoable, UnlockReceipt,
};

area! {
    set_branch_state,
    unlock_branch,
    work_calendar,
    deliveries,
    change_deliveries,
    take_back,
    outputs_folder,
    choose_outputs_folder,
    write_outputs,
}

/// Changes the open part's state to draft, approved or scheduled for a day.
#[tauri::command]
async fn set_branch_state(
    engine: State<'_, Engine>,
    work_id: String,
    branch_id: String,
    change: PublicationChange,
    base: String,
) -> Reply<StateReceipt> {
    blocking(&engine, move |engine| {
        engine.set_branch_state(&work_id, &branch_id, &change, &base)
    })
    .await
}

/// Unlocks the open part's approved or published text, and records it.
#[tauri::command]
async fn unlock_branch(
    engine: State<'_, Engine>,
    work_id: String,
    branch_id: String,
) -> Reply<UnlockReceipt> {
    blocking(&engine, move |engine| {
        engine.unlock_branch(&work_id, &branch_id, &shell::decision_date())
    })
    .await
}

/// The approved, scheduled and published parts of a work, with their days.
#[tauri::command]
async fn work_calendar(engine: State<'_, Engine>, work_id: String) -> Reply<Calendar> {
    blocking(&engine, move |engine| engine.work_calendar(&work_id)).await
}

/// The publishable parts of a work as Entregas shows them.
#[tauri::command]
async fn deliveries(engine: State<'_, Engine>, work_id: String) -> Reply<Deliveries> {
    blocking(&engine, move |engine| engine.deliveries(&work_id)).await
}

/// Gives, moves or takes away days, approves or marks as published.
#[tauri::command]
async fn change_deliveries(
    engine: State<'_, Engine>,
    work_id: String,
    moves: Vec<DeliveryMove>,
) -> Reply<Undoable> {
    blocking(&engine, move |engine| {
        engine.change_deliveries(&work_id, &moves)
    })
    .await
}

/// Puts back the bytes there were before a change.
#[tauri::command]
async fn take_back(engine: State<'_, Engine>, work_id: String, token: String) -> Reply<()> {
    blocking(&engine, move |engine| engine.take_back(&work_id, &token)).await
}

/// The folder the author chose for the work's outputs, when she chose one.
#[tauri::command]
async fn outputs_folder(engine: State<'_, Engine>, work_id: String) -> Reply<Option<String>> {
    blocking(&engine, move |engine| engine.outputs_folder(&work_id)).await
}

/// Asks the author for the outputs folder, starting at the last one, and keeps it. `None` when she closed the panel.
#[tauri::command]
async fn choose_outputs_folder(
    app: AppHandle,
    engine: State<'_, Engine>,
    work_id: String,
) -> Reply<Option<String>> {
    let id = work_id.clone();
    let last = blocking(&engine, move |engine| engine.outputs_folder(&id)).await?;
    let picked = author_folder::pick_from(&app, "VIVARIUM_DEBUG_PICK_OUTPUTS", last)
        .await
        .map_err(|error| EngineError::Io(error.to_string()).to_api())?;
    let Some(folder) = picked else {
        return Ok(None);
    };
    blocking(&engine, move |engine| {
        engine
            .choose_outputs_folder(&work_id, std::path::Path::new(&folder))
            .map(Some)
    })
    .await
}

/// Writes the HTML and the PDF of the saved, open part to the outputs folder.
#[tauri::command]
async fn write_outputs(
    engine: State<'_, Engine>,
    work_id: String,
    branch_id: String,
    revision: String,
) -> Reply<OutputsReceipt> {
    blocking(&engine, move |engine| {
        engine.write_outputs(&work_id, &branch_id, &revision, &shell::decision_date())
    })
    .await
}
