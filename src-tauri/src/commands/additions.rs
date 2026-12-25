//! «Añadir a una raíz» and «Quién sabe qué».

use super::{Reply, blocking};
use tauri::State;
use vivarium_engine::{
    AdditionOptions, AdditionOutcome, AdditionRequest, AdditionSource, AdditionTarget, Engine,
    KnowsState, NewRootRequest, PartAddition, RootFact, WhoKnows,
};

area! {
    addition_options,
    addition_target,
    add_to_root,
    create_addition_root,
    undo_addition,
    part_additions,
    who_knows,
    set_knows,
    root_facts,
}

#[tauri::command]
async fn addition_options(
    engine: State<'_, Engine>,
    work_id: String,
    source: AdditionSource,
) -> Reply<AdditionOptions> {
    blocking(&engine, move |engine| {
        engine.addition_options(&work_id, &source)
    })
    .await
}

#[tauri::command]
async fn addition_target(
    engine: State<'_, Engine>,
    work_id: String,
    root_id: String,
) -> Reply<AdditionTarget> {
    blocking(&engine, move |engine| {
        engine.addition_target(&work_id, &root_id)
    })
    .await
}

#[tauri::command]
async fn add_to_root(
    engine: State<'_, Engine>,
    work_id: String,
    request: AdditionRequest,
) -> Reply<AdditionOutcome> {
    blocking(&engine, move |engine| {
        engine.add_to_root(&work_id, &request)
    })
    .await
}

#[tauri::command]
async fn create_addition_root(
    engine: State<'_, Engine>,
    work_id: String,
    request: NewRootRequest,
) -> Reply<AdditionOutcome> {
    blocking(&engine, move |engine| {
        engine.create_addition_root(&work_id, &request)
    })
    .await
}

#[tauri::command]
async fn undo_addition(engine: State<'_, Engine>, work_id: String, id: String) -> Reply<()> {
    blocking(&engine, move |engine| engine.undo_addition(&work_id, &id)).await
}

#[tauri::command]
async fn part_additions(
    engine: State<'_, Engine>,
    work_id: String,
    document: String,
) -> Reply<Vec<PartAddition>> {
    blocking(&engine, move |engine| {
        engine.part_additions(&work_id, &document)
    })
    .await
}

#[tauri::command]
async fn who_knows(
    engine: State<'_, Engine>,
    work_id: String,
    through: Option<String>,
    drafts: bool,
) -> Reply<WhoKnows> {
    blocking(&engine, move |engine| {
        engine.who_knows(&work_id, through.as_deref(), drafts)
    })
    .await
}

#[tauri::command]
async fn set_knows(
    engine: State<'_, Engine>,
    work_id: String,
    secret: String,
    who: String,
    moment: String,
    state: KnowsState,
) -> Reply<Option<AdditionOutcome>> {
    blocking(&engine, move |engine| {
        engine.set_knows(&work_id, (&secret, &who), &moment, state)
    })
    .await
}

#[tauri::command]
async fn root_facts(
    engine: State<'_, Engine>,
    work_id: String,
    root_id: String,
) -> Reply<Vec<RootFact>> {
    blocking(&engine, move |engine| engine.root_facts(&work_id, &root_id)).await
}
