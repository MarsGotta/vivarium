//! What goes out, when, and as what files.

use super::{Reply, blocking, failed};
use crate::{author_folder, clipboard};
use tauri::{AppHandle, State};
use vivarium_engine::{
    BlockEdit, BookChange, BookChoice, BookReceipt, BookSummary, CommentEditState, CopyReceipt,
    Deliveries, DeliveryMove, Engine, OutputsReceipt, PlannedReceipt, PublicationChange,
    PublishInfo, PublishReceipt, StateReceipt, Undoable, UnlockReceipt,
};

area! {
    copy_for_publishing,
    publish_info,
    publish_branch,
    set_branch_state,
    unlock_branch,
    deliveries,
    change_deliveries,
    take_back,
    outputs_folder,
    choose_outputs_folder,
    write_outputs,
    book_summary,
    book_changes,
    save_book,
    cancel_book,
    mark_book_published,
    set_branch_planned,
}

#[tauri::command]
async fn copy_for_publishing(
    engine: State<'_, Engine>,
    work_id: String,
    branch_id: String,
    revision: String,
) -> Reply<CopyReceipt> {
    blocking(&engine, move |engine| {
        engine.copy_for_publishing(&work_id, &branch_id, &revision, clipboard::write)
    })
    .await
}

#[tauri::command]
async fn publish_info(
    engine: State<'_, Engine>,
    work_id: String,
    branch_id: String,
) -> Reply<PublishInfo> {
    blocking(&engine, move |engine| {
        engine.publish_info(&work_id, &branch_id)
    })
    .await
}

#[tauri::command]
async fn publish_branch(
    engine: State<'_, Engine>,
    work_id: String,
    branch_id: String,
    blocks: Option<Vec<BlockEdit>>,
    base: String,
    review: Option<CommentEditState>,
) -> Reply<PublishReceipt> {
    blocking(&engine, move |engine| {
        engine.publish_branch(&work_id, &branch_id, blocks, &base, review)
    })
    .await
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
        engine.unlock_branch(&work_id, &branch_id)
    })
    .await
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
    let picked = author_folder::pick_from(&app, "PICK_OUTPUTS", last)
        .await
        .map_err(failed)?;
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
        engine.write_outputs(&work_id, &branch_id, &revision)
    })
    .await
}

/// What publishing the whole work would take and leave.
#[tauri::command]
async fn book_summary(engine: State<'_, Engine>, work_id: String) -> Reply<BookSummary> {
    blocking(&engine, move |engine| engine.book_summary(&work_id)).await
}

/// What publishing the whole work would take and leave.
#[tauri::command]
async fn book_changes(engine: State<'_, Engine>, work_id: String) -> Reply<Vec<BookChange>> {
    blocking(&engine, move |engine| engine.book_changes(&work_id)).await
}

/// Writes the HTML and the PDF of the whole work to the outputs folder.
#[tauri::command]
async fn save_book(
    engine: State<'_, Engine>,
    work_id: String,
    choice: BookChoice,
) -> Reply<BookReceipt> {
    blocking(&engine, move |engine| engine.save_book(&work_id, &choice)).await
}

/// Stops the saving of the whole work that is under way.
#[tauri::command]
fn cancel_book(engine: State<'_, Engine>) {
    engine.cancel_book();
}

/// Records that the author published the work today.
#[tauri::command]
async fn mark_book_published(engine: State<'_, Engine>, work_id: String) -> Reply<()> {
    blocking(&engine, move |engine| engine.mark_book_published(&work_id)).await
}

/// Sets the planned delivery date of the open branch, or clears it when no date is given.
#[tauri::command]
async fn set_branch_planned(
    engine: State<'_, Engine>,
    work_id: String,
    branch_id: String,
    planned: Option<String>,
    base: String,
) -> Reply<PlannedReceipt> {
    blocking(&engine, move |engine| {
        engine.set_branch_planned(&work_id, &branch_id, planned.as_deref(), &base)
    })
    .await
}
