//! Bringing in a folder the author already has.

use super::{Reply, blocking};
use tauri::State;
use vivarium_engine::{
    BibleKind, ConflictChoice, ConflictTexts, Engine, FileDecision, GroupDecision, GroupKind,
    Migration, MigrationOffer, MigrationProblem, ReviewStage, SpacePlan,
};

area! {
    migration_offers,
    migration,
    run_migration_proposal,
    decide_migration_group,
    correct_migration_item,
    decide_migration_file,
    decide_migration_conflict,
    set_migration_kind,
    set_migration_published,
    set_migration_title,
    migration_conflict_texts,
    apply_migration,
    undo_migration,
    space_plan,
    set_space_name,
    set_work_kit,
    set_work_title,
    set_work_included,
    decide_duplicate,
    bring_in_space,
}

#[tauri::command]
async fn migration_offers(engine: State<'_, Engine>) -> Reply<Vec<MigrationOffer>> {
    blocking(&engine, |engine| Ok(engine.migration_offers())).await
}

#[tauri::command]
async fn migration(engine: State<'_, Engine>, folder: String) -> Reply<Migration> {
    blocking(&engine, move |engine| engine.migration(&folder)).await
}

#[tauri::command]
async fn run_migration_proposal(engine: State<'_, Engine>, folder: String) -> Reply<ReviewStage> {
    blocking(&engine, move |engine| {
        engine.run_migration_proposal(&folder)
    })
    .await
}

#[tauri::command]
async fn decide_migration_group(
    engine: State<'_, Engine>,
    folder: String,
    kind: GroupKind,
    decision: GroupDecision,
) -> Reply<()> {
    blocking(&engine, move |engine| {
        engine.decide_migration_group(&folder, kind, decision)
    })
    .await
}

#[tauri::command]
async fn correct_migration_item(
    engine: State<'_, Engine>,
    folder: String,
    id: String,
    name: String,
    label: Option<String>,
) -> Reply<()> {
    blocking(&engine, move |engine| {
        engine.correct_migration_item(&folder, &id, &name, label)
    })
    .await
}

/// Says what happens to a file that cannot be read; `None` takes the decision back.
#[tauri::command]
async fn decide_migration_file(
    engine: State<'_, Engine>,
    folder: String,
    path: String,
    decision: Option<FileDecision>,
) -> Reply<()> {
    blocking(&engine, move |engine| {
        engine.decide_migration_file(&folder, &path, decision)
    })
    .await
}

/// Says what happens to a file that is already in the tree; `None` takes the decision back.
#[tauri::command]
async fn decide_migration_conflict(
    engine: State<'_, Engine>,
    folder: String,
    path: String,
    choice: Option<ConflictChoice>,
) -> Reply<()> {
    blocking(&engine, move |engine| {
        engine.decide_migration_conflict(&folder, &path, choice)
    })
    .await
}

/// Says what a file of the bible, a section of a cast or a type of graph notes becomes.
#[tauri::command]
async fn set_migration_kind(
    engine: State<'_, Engine>,
    folder: String,
    id: String,
    kind: BibleKind,
) -> Reply<()> {
    blocking(&engine, move |engine| {
        engine.set_migration_kind(&folder, &id, kind)
    })
    .await
}

/// Says the day a branch was published; an empty day says it is a draft, and none takes the word back.
#[tauri::command]
async fn set_migration_published(
    engine: State<'_, Engine>,
    folder: String,
    id: String,
    day: Option<String>,
) -> Reply<()> {
    blocking(&engine, move |engine| {
        engine.set_migration_published(&folder, &id, day)
    })
    .await
}

/// Names the work.
#[tauri::command]
async fn set_migration_title(
    engine: State<'_, Engine>,
    folder: String,
    title: String,
) -> Reply<()> {
    blocking(&engine, move |engine| {
        engine.set_migration_title(&folder, &title)
    })
    .await
}

/// The file in the tree and what the conversion would make in its place.
#[tauri::command]
async fn migration_conflict_texts(
    engine: State<'_, Engine>,
    folder: String,
    path: String,
) -> Reply<ConflictTexts> {
    blocking(&engine, move |engine| {
        engine.migration_conflict_texts(&folder, &path)
    })
    .await
}

#[tauri::command]
async fn apply_migration(
    engine: State<'_, Engine>,
    folder: String,
) -> Reply<Option<MigrationProblem>> {
    blocking(&engine, move |engine| engine.apply_migration(&folder)).await
}

#[tauri::command]
async fn undo_migration(engine: State<'_, Engine>, folder: String) -> Reply<Vec<String>> {
    blocking(&engine, move |engine| engine.undo_migration(&folder)).await
}

/// What the whole space holds that can be brought in, and what the author is asked before it is.
#[tauri::command]
async fn space_plan(engine: State<'_, Engine>) -> Reply<SpacePlan> {
    blocking(&engine, |engine| engine.space_plan()).await
}

#[tauri::command]
async fn set_space_name(engine: State<'_, Engine>, name: String) -> Reply<()> {
    blocking(&engine, move |engine| engine.set_space_name(&name)).await
}

#[tauri::command]
async fn set_work_kit(engine: State<'_, Engine>, source: String, kit: Option<String>) -> Reply<()> {
    blocking(&engine, move |engine| engine.set_work_kit(&source, kit)).await
}

#[tauri::command]
async fn set_work_title(engine: State<'_, Engine>, source: String, title: String) -> Reply<()> {
    blocking(&engine, move |engine| {
        engine.set_work_title(&source, &title)
    })
    .await
}

#[tauri::command]
async fn set_work_included(
    engine: State<'_, Engine>,
    source: String,
    included: Option<bool>,
) -> Reply<()> {
    blocking(&engine, move |engine| {
        engine.set_work_included(&source, included)
    })
    .await
}

#[tauri::command]
async fn decide_duplicate(
    engine: State<'_, Engine>,
    first: String,
    second: String,
    decision: Option<String>,
) -> Reply<()> {
    blocking(&engine, move |engine| {
        engine.decide_duplicate(&first, &second, decision)
    })
    .await
}

/// Applies the plan of the space: its name and the works made of texts.
#[tauri::command]
async fn bring_in_space(engine: State<'_, Engine>) -> Reply<Option<MigrationProblem>> {
    blocking(&engine, |engine| engine.bring_in_space()).await
}
