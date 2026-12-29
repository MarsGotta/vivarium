//! The open work, its tree of branches and their versions.

use super::{Reply, blocking};
use crate::{
    clock,
    shell::{self, Closing},
};
use std::collections::HashMap;
use tauri::{AppHandle, State};
use vivarium_engine::{
    AddOption, AddedBranch, BlockEdit, BranchMove, BranchView, CommentAction, CommentCard,
    CommentEditState, CommentReceipt, DeletedFile, Engine, MovedBranch, NamedOutcome,
    OutsidePassage, PlannedReceipt, PracticeGuide, Preparation, Resume, SaveReceipt, SpaceDocument,
    SpaceDocumentView, TreeEdit, TypeInfo, VersionList, VersionText, WhereWeAreView, WorkTypes,
    WorkView, WorkViews,
};

area! {
    open_work,
    serve_work,
    resume,
    where_we_are_view,
    work_views,
    remember_views,
    remember_route,
    clock_now,
    close_work,
    open_branch,
    peek_branch,
    branch_comments,
    save_branch,
    still_typing,
    comment_action,
    add_options,
    add_branch,
    move_branch,
    rename_branch,
    set_branch_type,
    work_types,
    save_work_type,
    remove_work_type,
    archive_branch,
    delete_branch,
    restore_branch,
    deleted_files,
    restore_deleted,
    branch_preparation,
    confirm_close,
    branch_versions,
    version_text,
    restore_version,
    save_named_version,
    keep_unsaved_text,
    outside_passages,
    take_back_outside,
    outside_seen,
    tree_on_disk,
    set_menu_state,
    menu_state,
    practice_guide,
    open_space_document,
    peek_space_document,
    save_space_document,
    save_space_document_edits,
    create_space_document,
    set_branch_planned,
    branch_point_of_view,
    set_branch_point_of_view,
}

/// The views of «Vistas» that have something to show in the work.
#[tauri::command]
async fn work_views(engine: State<'_, Engine>, work_id: String) -> Reply<WorkViews> {
    blocking(&engine, move |engine| engine.work_views(&work_id)).await
}

/// Keeps the way Descubrimientos was last looked at.
#[tauri::command]
async fn remember_route(engine: State<'_, Engine>, work_id: String, route: bool) -> Reply<()> {
    blocking(&engine, move |engine| {
        engine.remember_route(&work_id, route)
    })
    .await
}

/// Keeps whether «Vistas» stands open, and that the view that appeared was told.
#[tauri::command]
async fn remember_views(
    engine: State<'_, Engine>,
    work_id: String,
    open: Option<bool>,
    told: bool,
) -> Reply<()> {
    blocking(&engine, move |engine| {
        engine.remember_views(&work_id, open, told)
    })
    .await
}

#[tauri::command]
async fn open_work(engine: State<'_, Engine>, work_id: String) -> Reply<WorkView> {
    blocking(&engine, move |engine| engine.open_work(&work_id)).await
}

#[tauri::command]
async fn serve_work(engine: State<'_, Engine>, work_id: String) -> Reply<()> {
    blocking(&engine, move |engine| {
        engine.serve_work(&work_id);
        Ok(())
    })
    .await
}

#[tauri::command]
async fn resume(engine: State<'_, Engine>, work_id: String) -> Reply<Resume> {
    blocking(&engine, move |engine| engine.resume(&work_id)).await
}

/// «Dónde estamos» as its view draws it, on the author's own clock.
#[tauri::command]
async fn where_we_are_view(engine: State<'_, Engine>, work_id: String) -> Reply<WhereWeAreView> {
    blocking(&engine, move |engine| {
        engine.where_we_are_view(&work_id, clock::now(), &clock::offset_at)
    })
    .await
}

/// What moment it is for the app, in seconds since 1970: the system's, or the one the debug build
/// was told to read.
#[tauri::command]
fn clock_now() -> u32 {
    clock::now()
}

#[tauri::command]
async fn close_work(engine: State<'_, Engine>) -> Reply<()> {
    blocking(&engine, |engine| {
        engine.close_work();
        Ok(())
    })
    .await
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
        let at = chrono::DateTime::from_timestamp(i64::from(clock::now()), 0)
            .map_or_else(String::new, |time| time.to_rfc3339());
        engine.comment_action(
            &work_id,
            &branch_id,
            &revision,
            action,
            &shell::decision_date(),
            &at,
        )
    })
    .await
}

#[tauri::command]
async fn add_options(
    engine: State<'_, Engine>,
    work_id: String,
    around_id: Option<String>,
) -> Reply<Vec<AddOption>> {
    blocking(&engine, move |engine| {
        engine.add_options(&work_id, around_id.as_deref())
    })
    .await
}

#[tauri::command]
async fn add_branch(
    engine: State<'_, Engine>,
    work_id: String,
    parent_id: Option<String>,
    level: Option<String>,
) -> Reply<AddedBranch> {
    blocking(&engine, move |engine| {
        engine.add_branch(&work_id, parent_id.as_deref(), level.as_deref())
    })
    .await
}

#[tauri::command]
async fn move_branch(
    engine: State<'_, Engine>,
    work_id: String,
    branch_id: String,
    action: BranchMove,
) -> Reply<MovedBranch> {
    blocking(&engine, move |engine| {
        engine.move_branch(&work_id, &branch_id, &action)
    })
    .await
}

/// Gives a branch a name of the author's own, or takes it away when no name is given.
#[tauri::command]
async fn rename_branch(
    engine: State<'_, Engine>,
    work_id: String,
    branch_id: String,
    name: Option<String>,
) -> Reply<TreeEdit> {
    blocking(&engine, move |engine| {
        engine.rename_branch(&work_id, &branch_id, name.as_deref())
    })
    .await
}

/// Gives a branch another type, or none.
#[tauri::command]
async fn set_branch_type(
    engine: State<'_, Engine>,
    work_id: String,
    branch_id: String,
    type_id: Option<String>,
) -> Reply<TreeEdit> {
    blocking(&engine, move |engine| {
        engine.set_branch_type(&work_id, &branch_id, type_id.as_deref())
    })
    .await
}

/// The types the work's branches may have.
#[tauri::command]
async fn work_types(engine: State<'_, Engine>, work_id: String) -> Reply<WorkTypes> {
    blocking(&engine, move |engine| engine.work_types(&work_id)).await
}

/// Adds a type to the work or changes one: the answer is its identifier and the types after.
#[tauri::command]
async fn save_work_type(
    engine: State<'_, Engine>,
    work_id: String,
    info: TypeInfo,
) -> Reply<WorkTypes> {
    blocking(&engine, move |engine| {
        engine
            .save_work_type(&work_id, &info)
            .map(|(_, types)| types)
    })
    .await
}

/// Takes a type out of the work's settings.
#[tauri::command]
async fn remove_work_type(
    engine: State<'_, Engine>,
    work_id: String,
    type_id: String,
) -> Reply<WorkTypes> {
    blocking(&engine, move |engine| {
        engine.remove_work_type(&work_id, &type_id)
    })
    .await
}

/// Archives a branch that is not published: its file stays where it is, out of the tree.
#[tauri::command]
async fn archive_branch(
    engine: State<'_, Engine>,
    work_id: String,
    branch_id: String,
) -> Reply<TreeEdit> {
    blocking(&engine, move |engine| {
        engine.archive_branch(&work_id, &branch_id, &shell::decision_date())
    })
    .await
}

/// Deletes a branch that is not published, and all it holds; the version history keeps a copy.
#[tauri::command]
async fn delete_branch(
    engine: State<'_, Engine>,
    work_id: String,
    branch_id: String,
) -> Reply<TreeEdit> {
    blocking(&engine, move |engine| {
        engine.delete_branch(&work_id, &branch_id)
    })
    .await
}

/// Takes an archived branch back into the tree.
#[tauri::command]
async fn restore_branch(
    engine: State<'_, Engine>,
    work_id: String,
    branch_id: String,
) -> Reply<TreeEdit> {
    blocking(&engine, move |engine| {
        engine.restore_branch(&work_id, &branch_id)
    })
    .await
}

/// The branches and roots the author deleted, which the version history can give back. Nothing is written.
#[tauri::command]
async fn deleted_files(engine: State<'_, Engine>, work_id: String) -> Reply<Vec<DeletedFile>> {
    blocking(&engine, move |engine| engine.deleted_files(&work_id)).await
}

/// Brings a deleted branch or root back to its old path, as a new file.
#[tauri::command]
async fn restore_deleted(
    engine: State<'_, Engine>,
    work_id: String,
    id: String,
) -> Reply<TreeEdit> {
    blocking(&engine, move |engine| engine.restore_deleted(&work_id, &id)).await
}

#[tauri::command]
async fn branch_preparation(
    engine: State<'_, Engine>,
    work_id: String,
    branch_id: String,
) -> Reply<Option<Preparation>> {
    blocking(&engine, move |engine| {
        engine.branch_preparation(&work_id, &branch_id)
    })
    .await
}

/// The UI has saved what the author typed, or had nothing to save. What was saved and is in no
/// version yet goes into one, and then the app may close.
#[tauri::command]
async fn confirm_close(
    app: AppHandle,
    engine: State<'_, Engine>,
    closing: State<'_, Closing>,
) -> Reply<()> {
    blocking(&engine, |engine| {
        engine.shutdown();
        Ok(())
    })
    .await?;
    closing.allow();
    app.exit(0);
    Ok(())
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

/// Tells the macOS menu which of its actions the screen can do now (the rest are unavailable), and the words of the items that
/// name a level of the open work.
#[tauri::command]
fn set_menu_state(app: AppHandle, enabled: Vec<String>, words: HashMap<String, String>) {
    crate::menu::enable(&app, &enabled, &words);
}

/// The items of the macOS menu with whether each is available now.
#[tauri::command]
fn menu_state(app: AppHandle) -> Vec<(String, bool)> {
    crate::menu::state(&app)
}

/// What the author practises now, read from the practice guide.
#[tauri::command]
async fn practice_guide(engine: State<'_, Engine>) -> Reply<PracticeGuide> {
    blocking(&engine, |engine| engine.practice_guide()).await
}

/// Reads a document the author keeps in the space itself: the practice guide or its log.
#[tauri::command]
async fn open_space_document(
    engine: State<'_, Engine>,
    document: SpaceDocument,
) -> Reply<SpaceDocumentView> {
    blocking(&engine, move |engine| engine.open_space_document(document)).await
}

/// Reads a document of the space as the file holds it now, while the author's own text still waits to be saved over it.
#[tauri::command]
async fn peek_space_document(
    engine: State<'_, Engine>,
    document: SpaceDocument,
) -> Reply<SpaceDocumentView> {
    blocking(&engine, move |engine| engine.peek_space_document(document)).await
}

/// Saves the text of a document of the space, only over the bytes it was read from.
#[tauri::command]
async fn save_space_document(
    engine: State<'_, Engine>,
    document: SpaceDocument,
    text: String,
    base: String,
) -> Reply<SpaceDocumentView> {
    blocking(&engine, move |engine| {
        engine.save_space_document(document, &text, &base)
    })
    .await
}

/// Saves what the editor holds for the open document of the space, over the blocks it was read as.
#[tauri::command]
async fn save_space_document_edits(
    engine: State<'_, Engine>,
    document: SpaceDocument,
    edits: Vec<BlockEdit>,
    base: String,
    keep_mine: bool,
) -> Reply<SaveReceipt> {
    blocking(&engine, move |engine| {
        engine.save_space_document_edits(document, edits, &base, keep_mine)
    })
    .await
}

/// Creates a document of the space from the kit's starting text, unless it exists.
#[tauri::command]
async fn create_space_document(
    engine: State<'_, Engine>,
    document: SpaceDocument,
) -> Reply<SpaceDocumentView> {
    blocking(&engine, move |engine| {
        engine.create_space_document(document)
    })
    .await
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
