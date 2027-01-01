//! The tree of a work: its branches, its levels and its folders.

use super::{Reply, blocking};
use tauri::State;
use vivarium_engine::{
    AddOption, AddedBranch, BranchMove, DeletedFile, Engine, MovedBranch, Preparation,
    SpeciesLevel, SpeciesView, TreeEdit, TypeInfo, WorkTypes,
};

area! {
    add_level,
    undo_level,
    remove_level,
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
}

/// Names a level above the others.
#[tauri::command]
async fn add_level(
    engine: State<'_, Engine>,
    work_id: String,
    level: SpeciesLevel,
) -> Reply<SpeciesView> {
    blocking(&engine, move |engine| engine.add_level(&work_id, &level)).await
}

/// Takes back the last level put on top or taken away.
#[tauri::command]
async fn undo_level(engine: State<'_, Engine>, work_id: String) -> Reply<SpeciesView> {
    blocking(&engine, move |engine| engine.undo_level(&work_id)).await
}

/// Takes a level away.
#[tauri::command]
async fn remove_level(
    engine: State<'_, Engine>,
    work_id: String,
    level_id: String,
    note_title: String,
) -> Reply<SpeciesView> {
    blocking(&engine, move |engine| {
        engine.remove_level(&work_id, &level_id, &note_title)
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
        engine.archive_branch(&work_id, &branch_id)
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
