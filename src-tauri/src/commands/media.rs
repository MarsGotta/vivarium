//! Copying a picture, sound or film in beside the document that shows it.

use super::{Reply, blocking};
use tauri::State;
use tauri::ipc::{InvokeBody, Request};
use vivarium_engine::{ApiError, Engine, ErrorCode, MAX_MEDIA_BYTES, PartCoverReceipt};

area! {
    import_media,
    import_part_cover,
    set_part_cover,
    describe_part_cover,
}

/// The header that names the work the document is in; absent for a document of the space itself.
const WORK_HEADER: &str = "x-vivarium-work";
/// The header that names the document, relative to the work or the space.
const OWNER_HEADER: &str = "x-vivarium-owner";
/// The header that names the file, percent-encoded.
const NAME_HEADER: &str = "x-vivarium-name";

/// A file over the limit is refused as soon as its size is known, before a copy of its body is made.
fn within_limit(size: usize) -> Result<(), ApiError> {
    if size > MAX_MEDIA_BYTES {
        return Err(ApiError {
            code: ErrorCode::MediaTooBig,
            detail: None,
        });
    }
    Ok(())
}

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
    within_limit(bytes.len())?;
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

/// The picture of a part's header arrives as `import_media` does: its bytes as the raw body, the part and the file's name in headers.
#[tauri::command]
async fn import_part_cover(engine: State<'_, Engine>, request: Request<'_>) -> Reply<String> {
    let InvokeBody::Raw(bytes) = request.body() else {
        return Err(invalid("the file arrives as bytes"));
    };
    within_limit(bytes.len())?;
    let header = |name: &str| {
        request
            .headers()
            .get(name)
            .and_then(|value| value.to_str().ok())
            .and_then(crate::media::decode)
    };
    let work = header(WORK_HEADER).ok_or_else(|| invalid("no work"))?;
    let part = header(OWNER_HEADER).ok_or_else(|| invalid("no part"))?;
    let name = header(NAME_HEADER).ok_or_else(|| invalid("no file name"))?;
    let bytes = bytes.clone();
    blocking(&engine, move |engine| {
        engine.import_part_cover(&work, &part, &name, &bytes)
    })
    .await
}

#[tauri::command]
async fn set_part_cover(
    engine: State<'_, Engine>,
    work_id: String,
    branch_id: String,
    path: Option<String>,
    base: String,
) -> Reply<PartCoverReceipt> {
    blocking(&engine, move |engine| {
        engine.set_part_cover(&work_id, &branch_id, path.as_deref(), &base)
    })
    .await
}

#[tauri::command]
async fn describe_part_cover(
    engine: State<'_, Engine>,
    work_id: String,
    branch_id: String,
    alt: String,
    base: String,
) -> Reply<PartCoverReceipt> {
    blocking(&engine, move |engine| {
        engine.describe_part_cover(&work_id, &branch_id, &alt, &base)
    })
    .await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_over_the_limit_is_refused_before_it_is_copied() {
        assert!(within_limit(MAX_MEDIA_BYTES).is_ok());
        let refused = within_limit(MAX_MEDIA_BYTES + 1);
        assert!(matches!(
            refused,
            Err(ApiError {
                code: ErrorCode::MediaTooBig,
                ..
            })
        ));
    }
}
