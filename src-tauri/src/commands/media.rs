//! Copying a picture, sound or film in beside the document that shows it.

use super::{Reply, blocking};
use tauri::State;
use tauri::ipc::{InvokeBody, Request};
use vivarium_engine::{ApiError, Engine, ErrorCode};

area! {
    import_media,
}

/// The header that names the work the document is in; absent for a document of the space itself.
const WORK_HEADER: &str = "x-vivarium-work";
/// The header that names the document, relative to the work or the space.
const OWNER_HEADER: &str = "x-vivarium-owner";
/// The header that names the file, percent-encoded.
const NAME_HEADER: &str = "x-vivarium-name";

fn invalid(why: &str) -> ApiError {
    ApiError {
        code: ErrorCode::Invalid,
        detail: Some(why.to_owned()),
    }
}

/// The bytes of the file travel as the raw body of the request; who it is for and what it was called
/// travel in headers, so that a film does not pass through JSON.
#[tauri::command]
async fn import_media(engine: State<'_, Engine>, request: Request<'_>) -> Reply<String> {
    let InvokeBody::Raw(bytes) = request.body() else {
        return Err(invalid("the file arrives as bytes"));
    };
    let header = |name: &str| {
        request
            .headers()
            .get(name)
            .and_then(|value| value.to_str().ok())
            .and_then(crate::media::decode)
    };
    let work = header(WORK_HEADER).filter(|work| !work.is_empty());
    let owner = header(OWNER_HEADER).ok_or_else(|| invalid("no document"))?;
    let name = header(NAME_HEADER).ok_or_else(|| invalid("no file name"))?;
    let bytes = bytes.clone();
    blocking(&engine, move |engine| {
        engine.import_media(work.as_deref(), &owner, &name, &bytes)
    })
    .await
}
