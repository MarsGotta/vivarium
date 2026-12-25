//! Copying a picture, sound or film in beside the document that shows it.

use super::{Reply, blocking};
use tauri::State;
use tauri::ipc::{InvokeBody, Request};
use vivarium_engine::{
    ApiError, Engine, ErrorCode, MAX_MEDIA_BYTES, PartCoverReceipt, PartCoverView,
};

area! {
    import_media,
    import_attachment,
    attachment_size,
    import_part_cover,
    set_part_cover,
    describe_part_cover,
    restore_part_cover,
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

/// A file that arrives as the raw body of a request, with the document it is for and what it was
/// called in headers, so that a film does not pass through JSON.
struct Arrived {
    work: Option<String>,
    owner: String,
    name: String,
    bytes: Vec<u8>,
}

fn arrived(request: &Request<'_>) -> Result<Arrived, ApiError> {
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
    Ok(Arrived {
        work: header(WORK_HEADER).filter(|work| !work.is_empty()),
        owner: header(OWNER_HEADER).ok_or_else(|| invalid("no document"))?,
        name: header(NAME_HEADER).ok_or_else(|| invalid("no file name"))?,
        bytes: bytes.clone(),
    })
}

#[tauri::command]
async fn import_media(engine: State<'_, Engine>, request: Request<'_>) -> Reply<String> {
    let file = arrived(&request)?;
    blocking(&engine, move |engine| {
        engine.import_media(file.work.as_deref(), &file.owner, &file.name, &file.bytes)
    })
    .await
}

/// A file of any format attached beside a document, sent as `import_media` is.
#[tauri::command]
async fn import_attachment(engine: State<'_, Engine>, request: Request<'_>) -> Reply<String> {
    let file = arrived(&request)?;
    blocking(&engine, move |engine| {
        engine.import_attachment(file.work.as_deref(), &file.owner, &file.name, &file.bytes)
    })
    .await
}

#[tauri::command]
async fn attachment_size(
    engine: State<'_, Engine>,
    work_id: Option<String>,
    owner: String,
    link: String,
) -> Reply<u64> {
    blocking(&engine, move |engine| {
        engine.attachment_size(work_id.as_deref(), &owner, &link)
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

/// Gives the open part back the header image it had before a change.
#[tauri::command]
async fn restore_part_cover(
    engine: State<'_, Engine>,
    work_id: String,
    branch_id: String,
    cover: Option<PartCoverView>,
    base: String,
) -> Reply<PartCoverReceipt> {
    blocking(&engine, move |engine| {
        engine.restore_part_cover(&work_id, &branch_id, cover.as_ref(), &base)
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
