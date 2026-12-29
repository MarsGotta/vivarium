//! The page of a root (P6): what it asks for beyond its properties.

use tauri::State;
use vivarium_engine::{Engine, RemovedProperty, RootPageData, UsedProperty};

use super::{Reply, blocking};

area!(
    root_page,
    used_properties,
    describe_root,
    remove_root_property,
    undo_root_removal,
);

/// The line of a root and its sources.
#[tauri::command]
async fn root_page(
    engine: State<'_, Engine>,
    work_id: String,
    root_id: String,
) -> Reply<RootPageData> {
    blocking(&engine, move |engine| engine.root_page(&work_id, &root_id)).await
}

/// The properties the roots of a work use.
#[tauri::command]
async fn used_properties(engine: State<'_, Engine>, work_id: String) -> Reply<Vec<UsedProperty>> {
    blocking(&engine, move |engine| engine.used_properties(&work_id)).await
}

/// Writes the line of a root.
#[tauri::command]
async fn describe_root(
    engine: State<'_, Engine>,
    work_id: String,
    root_id: String,
    base: String,
    words: String,
) -> Reply<String> {
    blocking(&engine, move |engine| {
        engine.describe_root(&work_id, &root_id, &base, &words)
    })
    .await
}

/// Takes a property out of a root.
#[tauri::command]
async fn remove_root_property(
    engine: State<'_, Engine>,
    work_id: String,
    root_id: String,
    base: String,
    name: String,
) -> Reply<RemovedProperty> {
    blocking(&engine, move |engine| {
        engine.remove_root_property(&work_id, &root_id, &base, &name)
    })
    .await
}

/// Takes a removal back.
#[tauri::command]
async fn undo_root_removal(engine: State<'_, Engine>, work_id: String, undo: String) -> Reply<()> {
    blocking(&engine, move |engine| {
        engine.undo_root_removal(&work_id, &undo)
    })
    .await
}
