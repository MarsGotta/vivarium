//! The Material and the canon.

use super::writing::{WORK_HEADER, body, header, invalid, within};
use super::{Reply, blocking};
use crate::mac::finder;
use crate::pdf;
use tauri::State;
use tauri::ipc::Request;
use vivarium_engine::{
    ApiError, CanonDocument, CanonDocumentView, CanonSearch, CanonSearchQuery, Engine, EngineError,
    MAX_MATERIAL_BYTES, MaterialPreview, MaterialUse, ReviewStage, VersionList,
};

area! {
    canon_documents,
    canon_document,
    canon_search,
    root_canon,
    confirm_canon_line,
    dismiss_canon_proposal,
    attribute_canon,
    canon_versions,
    canon_version_text,
    restore_canon_version,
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

/// The header that says what several pictures are called together.
const TITLE_HEADER: &str = "x-vivarium-title";

/// The header that lists the files of the body, each with its name and its length.
const FILES_HEADER: &str = "x-vivarium-files";

/// A file of a request: its name and its bytes.
type Named = (String, Vec<u8>);

/// The files of a request, which come one after another in its raw body: in JSON each byte would be a number.
fn files(request: &Request<'_>) -> Result<Vec<Named>, ApiError> {
    let list = header(request, FILES_HEADER).ok_or_else(|| invalid("no files"))?;
    split(&list, body(request)?)
}

fn file(request: &Request<'_>) -> Result<Named, ApiError> {
    files(request)?.pop().ok_or_else(|| invalid("no files"))
}

fn split(list: &str, mut bytes: &[u8]) -> Result<Vec<Named>, ApiError> {
    let list: Vec<(String, usize)> =
        serde_json::from_str(list).map_err(|_| invalid("the files are not listed"))?;
    let mut found = Vec::new();
    for (name, length) in list {
        within(length, MAX_MATERIAL_BYTES)?;
        let (one, rest) = bytes
            .split_at_checked(length)
            .ok_or_else(|| invalid("a file came cut"))?;
        found.push((name, one.to_vec()));
        bytes = rest;
    }
    if bytes.is_empty() {
        Ok(found)
    } else {
        Err(invalid("a file came that is not listed"))
    }
}

fn work(request: &Request<'_>) -> Result<String, ApiError> {
    header(request, WORK_HEADER).ok_or_else(|| invalid("no work"))
}

fn pdf_pages(name: &str, bytes: &[u8]) -> Option<Vec<String>> {
    let is_pdf = name.to_ascii_lowercase().ends_with(".pdf");
    is_pdf.then(|| pdf::pages(bytes)).flatten()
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

#[tauri::command]
async fn preview_material(
    engine: State<'_, Engine>,
    request: Request<'_>,
) -> Reply<MaterialPreview> {
    let (name, bytes) = file(&request)?;
    blocking(&engine, move |engine| {
        let pages = pdf_pages(&name, &bytes);
        engine.material_preview(&name, &bytes, pages.as_deref())
    })
    .await
}

#[tauri::command]
async fn add_material(engine: State<'_, Engine>, request: Request<'_>) -> Reply<String> {
    let work_id = work(&request)?;
    let (name, bytes) = file(&request)?;
    blocking(&engine, move |engine| {
        let pages = pdf_pages(&name, &bytes);
        engine.add_material_file(&work_id, &name, &bytes, pages.as_deref())
    })
    .await
}

#[tauri::command]
async fn add_material_pictures(engine: State<'_, Engine>, request: Request<'_>) -> Reply<String> {
    let work_id = work(&request)?;
    let title = header(&request, TITLE_HEADER).ok_or_else(|| invalid("no title"))?;
    let files = files(&request)?;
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

#[cfg(test)]
mod tests {
    use super::*;
    use vivarium_engine::ErrorCode;

    #[test]
    fn several_files_come_in_one_body_and_none_is_taken_cut() -> Result<(), String> {
        let list = r#"[["Faro.png",3],["Año de mareas.png",2]]"#;
        let said = |error: ApiError| error.detail.unwrap_or_default();
        assert_eq!(
            split(list, b"abcde").map_err(said)?,
            [
                ("Faro.png".to_owned(), b"abc".to_vec()),
                ("Año de mareas.png".to_owned(), b"de".to_vec())
            ]
        );
        assert!(split(list, b"abcd").is_err());
        assert!(split(list, b"abcdef").is_err());
        Ok(())
    }

    #[test]
    fn a_file_over_the_limit_is_refused_by_its_length() {
        let refused = split(
            &format!(r#"[["Escaneo.pdf",{}]]"#, MAX_MATERIAL_BYTES + 1),
            b"",
        );
        assert!(matches!(
            refused,
            Err(ApiError {
                code: ErrorCode::MediaTooBig,
                ..
            })
        ));
    }
}
