//! Canon: the work's transcripts and sources, searched by who said what to whom.

use super::{Reply, blocking};
use tauri::State;
use vivarium_engine::{
    CanonDocument, CanonDocumentView, CanonImport, CanonSearch, CanonSearchQuery, Engine,
    ReviewStage, VersionList,
};

area! {
    canon_documents,
    canon_document,
    canon_search,
    root_canon,
    import_canon,
    confirm_canon_line,
    dismiss_canon_proposal,
    attribute_canon,
    canon_versions,
    canon_version_text,
    restore_canon_version,
}

#[tauri::command]
async fn canon_documents(engine: State<'_, Engine>, work_id: String) -> Reply<Vec<CanonDocument>> {
    blocking(&engine, move |engine| engine.canon_documents(&work_id)).await
}

#[tauri::command]
async fn canon_document(
    engine: State<'_, Engine>,
    work_id: String,
    document: String,
) -> Reply<CanonDocumentView> {
    blocking(&engine, move |engine| {
        engine.canon_document(&work_id, &document)
    })
    .await
}

#[tauri::command]
async fn canon_search(
    engine: State<'_, Engine>,
    work_id: String,
    query: CanonSearchQuery,
) -> Reply<CanonSearch> {
    blocking(&engine, move |engine| engine.canon_search(&work_id, &query)).await
}

#[tauri::command]
async fn root_canon(
    engine: State<'_, Engine>,
    work_id: String,
    root_id: String,
) -> Reply<CanonSearch> {
    blocking(&engine, move |engine| engine.root_canon(&work_id, &root_id)).await
}

#[tauri::command]
async fn import_canon(
    engine: State<'_, Engine>,
    work_id: String,
    name: String,
    bytes: Vec<u8>,
) -> Reply<CanonImport> {
    blocking(&engine, move |engine| {
        engine.import_canon(&work_id, &name, &bytes)
    })
    .await
}

#[tauri::command]
async fn confirm_canon_line(
    engine: State<'_, Engine>,
    work_id: String,
    document: String,
    line: String,
    speaker: Option<String>,
    addressee: Option<String>,
) -> Reply<CanonDocumentView> {
    blocking(&engine, move |engine| {
        engine.confirm_canon_line(
            &work_id,
            &document,
            &line,
            speaker.as_deref(),
            addressee.as_deref(),
        )
    })
    .await
}

#[tauri::command]
async fn dismiss_canon_proposal(
    engine: State<'_, Engine>,
    work_id: String,
    document: String,
    line: String,
) -> Reply<CanonDocumentView> {
    blocking(&engine, move |engine| {
        engine.dismiss_canon_proposal(&work_id, &document, &line)
    })
    .await
}

#[tauri::command]
async fn attribute_canon(
    engine: State<'_, Engine>,
    work_id: String,
    document: String,
) -> Reply<ReviewStage> {
    blocking(&engine, move |engine| {
        engine.attribute_canon(&work_id, &document)
    })
    .await
}

#[tauri::command]
async fn canon_versions(
    engine: State<'_, Engine>,
    work_id: String,
    document: String,
) -> Reply<VersionList> {
    blocking(&engine, move |engine| {
        engine.canon_versions(&work_id, &document)
    })
    .await
}

#[tauri::command]
async fn canon_version_text(
    engine: State<'_, Engine>,
    work_id: String,
    document: String,
    version_id: String,
) -> Reply<String> {
    blocking(&engine, move |engine| {
        engine.canon_version_text(&work_id, &document, &version_id)
    })
    .await
}

#[tauri::command]
async fn restore_canon_version(
    engine: State<'_, Engine>,
    work_id: String,
    document: String,
    version_id: String,
) -> Reply<CanonDocumentView> {
    blocking(&engine, move |engine| {
        engine.restore_canon_version(&work_id, &document, &version_id)
    })
    .await
}
