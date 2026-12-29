//! Material: what the author consults to write. A PDF's words and pages are read here, with macOS's own
//! reader; everything else is the engine's.

use super::{Reply, blocking};
use crate::{finder, pdf};
use tauri::State;
use vivarium_engine::{Engine, EngineError, MaterialPreview, MaterialUse};

area! {
    preview_material,
    add_material,
    add_material_pictures,
    add_material_link,
    keep_material_again,
    underline_material,
    material_usage,
    remove_material,
    restore_material,
    material_page,
    open_material_page,
}

fn pdf_pages(name: &str, bytes: &[u8]) -> Option<Vec<String>> {
    let is_pdf = name.to_ascii_lowercase().ends_with(".pdf");
    is_pdf.then(|| pdf::pages(bytes)).flatten()
}

#[tauri::command]
async fn preview_material(
    engine: State<'_, Engine>,
    name: String,
    bytes: Vec<u8>,
) -> Reply<MaterialPreview> {
    blocking(&engine, move |engine| {
        let pages = pdf_pages(&name, &bytes);
        engine.material_preview(&name, &bytes, pages.as_deref())
    })
    .await
}

#[tauri::command]
async fn add_material(
    engine: State<'_, Engine>,
    work_id: String,
    name: String,
    bytes: Vec<u8>,
) -> Reply<String> {
    blocking(&engine, move |engine| {
        let pages = pdf_pages(&name, &bytes);
        engine.add_material_file(&work_id, &name, &bytes, pages.as_deref())
    })
    .await
}

#[tauri::command]
async fn add_material_pictures(
    engine: State<'_, Engine>,
    work_id: String,
    title: String,
    files: Vec<(String, Vec<u8>)>,
) -> Reply<String> {
    blocking(&engine, move |engine| {
        engine.add_material_pictures(&work_id, &title, &files)
    })
    .await
}

#[tauri::command]
async fn add_material_link(
    engine: State<'_, Engine>,
    work_id: String,
    link: String,
) -> Reply<String> {
    blocking(&engine, move |engine| {
        engine.add_material_link(&work_id, &link)
    })
    .await
}

#[tauri::command]
async fn keep_material_again(
    engine: State<'_, Engine>,
    work_id: String,
    id: String,
) -> Reply<bool> {
    blocking(&engine, move |engine| {
        engine.keep_material_again(&work_id, &id)
    })
    .await
}

#[tauri::command]
async fn underline_material(
    engine: State<'_, Engine>,
    work_id: String,
    id: String,
    line: String,
    on: bool,
) -> Reply<()> {
    blocking(&engine, move |engine| {
        engine.underline_material(&work_id, &id, &line, on)
    })
    .await
}

#[tauri::command]
async fn material_usage(
    engine: State<'_, Engine>,
    work_id: String,
    id: String,
) -> Reply<Vec<MaterialUse>> {
    blocking(&engine, move |engine| engine.material_usage(&work_id, &id)).await
}

#[tauri::command]
async fn remove_material(engine: State<'_, Engine>, work_id: String, id: String) -> Reply<()> {
    blocking(&engine, move |engine| engine.remove_material(&work_id, &id)).await
}

#[tauri::command]
async fn restore_material(engine: State<'_, Engine>, work_id: String, id: String) -> Reply<()> {
    blocking(&engine, move |engine| {
        engine.restore_material(&work_id, &id)
    })
    .await
}

#[tauri::command]
async fn material_page(
    engine: State<'_, Engine>,
    work_id: String,
    id: String,
    page: usize,
) -> Reply<String> {
    blocking(&engine, move |engine| {
        let bytes = engine.material_bytes(&work_id, &id)?;
        pdf::drawn(&bytes, page).ok_or(EngineError::NotFound(id))
    })
    .await
}

#[tauri::command]
async fn open_material_page(engine: State<'_, Engine>, work_id: String, id: String) -> Reply<()> {
    blocking(&engine, move |engine| {
        finder::url(&engine.material_address(&work_id, &id)?)
    })
    .await
}
