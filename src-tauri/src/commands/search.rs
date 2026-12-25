//! «Buscar en toda la obra»: what the author's own files say, with no AI and no network.

use super::{Reply, blocking};
use tauri::State;
use vivarium_engine::{Engine, SearchArea, SearchPage, SearchRecheck, SearchReport, SearchResult};

area! {
    search_work,
    search_page,
    search_recheck,
    recent_searches,
    remember_search,
    forget_searches,
}

/// Every place of the work that says `text`, counted and in order; null when a newer search started.
#[tauri::command]
async fn search_work(
    engine: State<'_, Engine>,
    work_id: String,
    text: String,
) -> Reply<Option<SearchReport>> {
    blocking(&engine, move |engine| engine.search_work(&work_id, &text)).await
}

/// Fifty results of a search from `offset`: of one place or of all, and of one of its groups.
#[tauri::command]
async fn search_page(
    engine: State<'_, Engine>,
    work_id: String,
    text: String,
    area: Option<SearchArea>,
    group: Option<String>,
    offset: u32,
) -> Reply<SearchPage> {
    blocking(&engine, move |engine| {
        engine.search_page(&work_id, &text, area, group.as_deref(), offset)
    })
    .await
}

/// What became of one result since the search: the same, changed, silent or gone.
#[tauri::command]
async fn search_recheck(
    engine: State<'_, Engine>,
    work_id: String,
    text: String,
    result: SearchResult,
) -> Reply<SearchRecheck> {
    blocking(&engine, move |engine| {
        engine.search_recheck(&work_id, &text, &result)
    })
    .await
}

/// The last five searches of a tree on this computer, the newest first.
#[tauri::command]
async fn recent_searches(engine: State<'_, Engine>, work_id: String) -> Reply<Vec<String>> {
    blocking(&engine, move |engine| engine.recent_searches(&work_id)).await
}

#[tauri::command]
async fn remember_search(
    engine: State<'_, Engine>,
    work_id: String,
    text: String,
) -> Reply<Vec<String>> {
    blocking(&engine, move |engine| {
        engine.remember_search(&work_id, &text)
    })
    .await
}

#[tauri::command]
async fn forget_searches(engine: State<'_, Engine>, work_id: String) -> Reply<()> {
    blocking(&engine, move |engine| engine.forget_searches(&work_id)).await
}
