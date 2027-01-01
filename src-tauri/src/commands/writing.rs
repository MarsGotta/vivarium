//! The open text: reading it, saving it, its pictures, its scenes and its versions.

use super::{Reply, blocking};
use crate::clipboard;
use tauri::State;
use tauri::ipc::{InvokeBody, Request};
use vivarium_engine::{
    ApiError, BlockEdit, BranchView, CommentAction, CommentCard, CommentEditState, CommentReceipt,
    CopyReceipt, Engine, ErrorCode, MAX_MEDIA_BYTES, NamedOutcome, OutsidePassage,
    PartCoverReceipt, PartCoverView, Resume, SaveReceipt, SceneAction, SceneList, SceneReceipt,
    TreeEdit, VersionList, VersionText,
};

area! {
    approved_changes,
    copy_part,
    import_media,
    import_attachment,
    attachment_size,
    import_part_cover,
    set_part_cover,
    restore_part_cover,
    describe_part_cover,
    work_scenes,
    scene_action,
    move_blocks,
    undo_block_move,
    resume,
    open_branch,
    open_text,
    peek_branch,
    branch_comments,
    save_branch,
    still_typing,
    comment_action,
    branch_versions,
    version_text,
    restore_version,
    save_named_version,
    keep_unsaved_text,
    branch_point_of_view,
    set_branch_point_of_view,
    outside_passages,
    take_back_outside,
    outside_seen,
    tree_on_disk,
}

/// The header that names the work the document is in; absent for a document of the space itself.
pub(super) const WORK_HEADER: &str = "x-vivarium-work";

/// The header that names the document, relative to the work or the space.
const OWNER_HEADER: &str = "x-vivarium-owner";

/// The header that names the file, percent-encoded.
const NAME_HEADER: &str = "x-vivarium-name";

/// A file over the limit is refused as soon as its size is known, before a copy of its body is made.
pub(super) fn within(size: usize, most: usize) -> Result<(), ApiError> {
    if size > most {
        return Err(ApiError {
            code: ErrorCode::MediaTooBig,
            detail: None,
        });
    }
    Ok(())
}

pub(super) fn invalid(why: &str) -> ApiError {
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

/// The bytes a request carries as its raw body.
pub(super) fn body<'a>(request: &'a Request<'_>) -> Result<&'a [u8], ApiError> {
    match request.body() {
        InvokeBody::Raw(bytes) => Ok(bytes),
        InvokeBody::Json(_) => Err(invalid("the file arrives as bytes")),
    }
}

/// What a header of a request says; the page encodes it, because a name has accents.
pub(super) fn header(request: &Request<'_>, name: &str) -> Option<String> {
    let value = request.headers().get(name)?.to_str().ok()?;
    crate::media::decode(value)
}

fn arrived(request: &Request<'_>) -> Result<Arrived, ApiError> {
    let bytes = body(request)?;
    within(bytes.len(), MAX_MEDIA_BYTES)?;
    Ok(Arrived {
        work: header(request, WORK_HEADER).filter(|work| !work.is_empty()),
        owner: header(request, OWNER_HEADER).ok_or_else(|| invalid("no document"))?,
        name: header(request, NAME_HEADER).ok_or_else(|| invalid("no file name"))?,
        bytes: bytes.to_vec(),
    })
}

/// What changed in the open part since the author approved it.
#[tauri::command]
async fn approved_changes(
    engine: State<'_, Engine>,
    work_id: String,
    branch_id: String,
) -> Reply<Option<Vec<OutsidePassage>>> {
    blocking(&engine, move |engine| {
        engine.approved_changes(&work_id, &branch_id)
    })
    .await
}

/// Puts a part's saved text on the clipboard from Entregas, without opening it.
#[tauri::command]
async fn copy_part(
    engine: State<'_, Engine>,
    work_id: String,
    branch_id: String,
) -> Reply<CopyReceipt> {
    blocking(&engine, move |engine| {
        engine.copy_part(&work_id, &branch_id, clipboard::write)
    })
    .await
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
    let file = arrived(&request)?;
    let work = file.work.ok_or_else(|| invalid("no work"))?;
    blocking(&engine, move |engine| {
        engine.import_part_cover(&work, &file.owner, &file.name, &file.bytes)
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

#[tauri::command]
async fn work_scenes(engine: State<'_, Engine>, work_id: String) -> Reply<SceneList> {
    blocking(&engine, move |engine| engine.work_scenes(&work_id)).await
}

/// Gives scenes an id, starts a scene, joins two, or writes what the author says about one.
#[tauri::command]
async fn scene_action(
    engine: State<'_, Engine>,
    work_id: String,
    branch_id: String,
    base: String,
    action: SceneAction,
) -> Reply<SceneReceipt> {
    blocking(&engine, move |engine| {
        engine.scene_action(&work_id, &branch_id, &base, action)
    })
    .await
}

/// Moves blocks of the open part to the end of another part or document, both files in one step.
#[tauri::command]
async fn move_blocks(
    engine: State<'_, Engine>,
    work_id: String,
    from: String,
    to: String,
    block_ids: Vec<String>,
    base: String,
) -> Reply<()> {
    blocking(&engine, move |engine| {
        engine.move_blocks(&work_id, &from, &to, &block_ids, &base)
    })
    .await
}

/// Takes back the move made last, while both files still hold what it wrote.
#[tauri::command]
async fn undo_block_move(
    engine: State<'_, Engine>,
    work_id: String,
    from: String,
    to: String,
) -> Reply<()> {
    blocking(&engine, move |engine| {
        engine.undo_block_move(&work_id, &from, &to)
    })
    .await
}

#[tauri::command]
async fn resume(engine: State<'_, Engine>, work_id: String) -> Reply<Resume> {
    blocking(&engine, move |engine| engine.resume(&work_id)).await
}

#[tauri::command]
async fn open_branch(
    engine: State<'_, Engine>,
    work_id: String,
    branch_id: String,
) -> Reply<BranchView> {
    blocking(&engine, move |engine| {
        engine.open_branch(&work_id, &branch_id)
    })
    .await
}

#[tauri::command]
async fn open_text(engine: State<'_, Engine>, work_id: String) -> Reply<Option<BranchView>> {
    blocking(&engine, move |engine| engine.open_text(&work_id)).await
}

#[tauri::command]
async fn peek_branch(
    engine: State<'_, Engine>,
    work_id: String,
    branch_id: String,
) -> Reply<BranchView> {
    blocking(&engine, move |engine| {
        engine.peek_branch(&work_id, &branch_id)
    })
    .await
}

#[tauri::command]
async fn branch_comments(
    engine: State<'_, Engine>,
    work_id: String,
    branch_id: String,
    revision: String,
) -> Reply<Vec<CommentCard>> {
    blocking(&engine, move |engine| {
        engine.branch_comments(&work_id, &branch_id, &revision)
    })
    .await
}

#[tauri::command]
async fn save_branch(
    engine: State<'_, Engine>,
    work_id: String,
    branch_id: String,
    blocks: Vec<BlockEdit>,
    base: String,
    keep_mine: bool,
    review: Option<CommentEditState>,
) -> Reply<SaveReceipt> {
    blocking(&engine, move |engine| {
        engine.save_branch(&work_id, &branch_id, blocks, &base, keep_mine, review)
    })
    .await
}

/// The author is typing: the pause before her saved text becomes a version counts from now.
#[tauri::command]
async fn still_typing(engine: State<'_, Engine>) -> Reply<()> {
    blocking(&engine, move |engine| {
        engine.still_typing();
        Ok(())
    })
    .await
}

#[tauri::command]
async fn comment_action(
    engine: State<'_, Engine>,
    work_id: String,
    branch_id: String,
    revision: String,
    action: CommentAction,
) -> Reply<CommentReceipt> {
    blocking(&engine, move |engine| {
        engine.comment_action(&work_id, &branch_id, &revision, action)
    })
    .await
}

/// What the Versions tab lists for a branch: when its file last changed, and the versions that
/// changed it, newest first. Nothing is written.
#[tauri::command]
async fn branch_versions(
    engine: State<'_, Engine>,
    work_id: String,
    branch_id: String,
) -> Reply<VersionList> {
    blocking(&engine, move |engine| {
        engine.branch_versions(&work_id, &branch_id)
    })
    .await
}

/// A version of a branch as blocks, to be read without editing. Nothing is written.
#[tauri::command]
async fn version_text(
    engine: State<'_, Engine>,
    work_id: String,
    branch_id: String,
    version_id: String,
) -> Reply<VersionText> {
    blocking(&engine, move |engine| {
        engine.version_text(&work_id, &branch_id, &version_id)
    })
    .await
}

/// Puts a version's exact bytes back into the open branch's file and records the result as a new
/// version.
#[tauri::command]
async fn restore_version(
    engine: State<'_, Engine>,
    work_id: String,
    branch_id: String,
    version_id: String,
) -> Reply<BranchView> {
    blocking(&engine, move |engine| {
        engine.restore_version(&work_id, &branch_id, &version_id)
    })
    .await
}

/// Records the branch as it is saved as a version with the author's name.
#[tauri::command]
async fn save_named_version(
    engine: State<'_, Engine>,
    work_id: String,
    branch_id: String,
    name: String,
) -> Reply<NamedOutcome> {
    blocking(&engine, move |engine| {
        engine.save_named_version(&work_id, &branch_id, &name)
    })
    .await
}

/// Keeps the text the author typed and has not saved as a version, without writing the file, while
/// they are asked which of two versions to keep.
#[tauri::command]
async fn keep_unsaved_text(
    engine: State<'_, Engine>,
    work_id: String,
    branch_id: String,
    blocks: Vec<BlockEdit>,
) -> Reply<bool> {
    blocking(&engine, move |engine| {
        engine.keep_unsaved_text(&work_id, &branch_id, blocks)
    })
    .await
}

/// Says who tells a branch, and whether that is its own point of view or its chapter's.
#[tauri::command]
async fn branch_point_of_view(
    engine: State<'_, Engine>,
    work_id: String,
    branch_id: String,
) -> Reply<vivarium_engine::PointOfView> {
    blocking(&engine, move |engine| {
        engine.branch_point_of_view(&work_id, &branch_id)
    })
    .await
}

/// Sets the point of view of the open branch to a character, or clears it when no root is given.
#[tauri::command]
async fn set_branch_point_of_view(
    engine: State<'_, Engine>,
    work_id: String,
    branch_id: String,
    root: Option<String>,
    base: String,
) -> Reply<vivarium_engine::PointOfViewReceipt> {
    blocking(&engine, move |engine| {
        engine.set_branch_point_of_view(&work_id, &branch_id, root.as_deref(), &base)
    })
    .await
}

/// The words another program changed in a text of the open work.
#[tauri::command]
async fn outside_passages(
    engine: State<'_, Engine>,
    work_id: String,
    id: String,
) -> Reply<Vec<OutsidePassage>> {
    blocking(&engine, move |engine| {
        engine.outside_passages(&work_id, &id)
    })
    .await
}

/// Puts back what a text said before another program changed it.
#[tauri::command]
async fn take_back_outside(engine: State<'_, Engine>, work_id: String, id: String) -> Reply<()> {
    blocking(&engine, move |engine| {
        engine.take_back_outside(&work_id, &id)
    })
    .await
}

/// The author looked at what other programs changed.
#[tauri::command]
async fn outside_seen(engine: State<'_, Engine>, work_id: String) -> Reply<()> {
    blocking(&engine, move |engine| {
        engine.outside_seen(&work_id);
        Ok(())
    })
    .await
}

/// The tree of a work as its folder is now.
#[tauri::command]
async fn tree_on_disk(engine: State<'_, Engine>, work_id: String) -> Reply<TreeEdit> {
    blocking(&engine, move |engine| engine.tree_on_disk(&work_id)).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_over_the_limit_is_refused_before_it_is_copied() {
        assert!(within(MAX_MEDIA_BYTES, MAX_MEDIA_BYTES).is_ok());
        let refused = within(MAX_MEDIA_BYTES + 1, MAX_MEDIA_BYTES);
        assert!(matches!(
            refused,
            Err(ApiError {
                code: ErrorCode::MediaTooBig,
                ..
            })
        ));
    }
}
