//! Roots, maps and mentions.

use super::{Reply, blocking};
use crate::shell;
use tauri::State;
use vivarium_engine::{
    Engine, MapView, NewRelation, RootCatalogue, RootEdits, RootFill, RootKnowledge, RootProposals,
    RootView, Timeline,
};

area! {
    list_roots,
    open_root,
    preview_root,
    create_root,
    save_root,
    rename_root,
    create_root_group,
    reorder_roots,
    move_root_to_group,
    work_map,
    work_timeline,
    arrange_event,
    branch_mentions,
    mention_preview,
    root_mentions,
    relation_scenes,
    dismiss_mention,
    create_relation,
    deprecate_root,
    delete_root,
    reactivate_root,
    set_root_type,
    fill_root,
    root_proposals,
    root_knowledge,
}

#[tauri::command]
async fn list_roots(engine: State<'_, Engine>, work_id: String) -> Reply<RootCatalogue> {
    blocking(&engine, move |engine| engine.list_roots(&work_id)).await
}

#[tauri::command]
async fn open_root(engine: State<'_, Engine>, work_id: String, root_id: String) -> Reply<RootView> {
    blocking(&engine, move |engine| engine.open_root(&work_id, &root_id)).await
}

#[tauri::command]
async fn preview_root(
    engine: State<'_, Engine>,
    work_id: String,
    type_id: String,
    name: String,
    group_id: Option<String>,
) -> Reply<String> {
    blocking(&engine, move |engine| {
        engine.preview_root(&work_id, &type_id, &name, group_id.as_deref())
    })
    .await
}

#[tauri::command]
async fn create_root(
    engine: State<'_, Engine>,
    work_id: String,
    type_id: String,
    name: String,
    group_id: Option<String>,
) -> Reply<RootView> {
    let date = shell::decision_date();
    blocking(&engine, move |engine| {
        engine.create_root(&work_id, &type_id, &name, &date, group_id.as_deref())
    })
    .await
}

#[tauri::command]
async fn save_root(
    engine: State<'_, Engine>,
    work_id: String,
    root_id: String,
    base: String,
    changes: RootEdits,
) -> Reply<RootView> {
    blocking(&engine, move |engine| {
        engine.save_root(&work_id, &root_id, &base, changes)
    })
    .await
}

#[tauri::command]
async fn rename_root(
    engine: State<'_, Engine>,
    work_id: String,
    root_id: String,
    base: String,
    name: String,
) -> Reply<RootView> {
    blocking(&engine, move |engine| {
        engine.rename_root(&work_id, &root_id, &base, &name)
    })
    .await
}

#[tauri::command]
async fn create_root_group(
    engine: State<'_, Engine>,
    work_id: String,
    type_id: String,
    name: String,
) -> Reply<()> {
    blocking(&engine, move |engine| {
        engine.create_root_group(&work_id, &type_id, &name)
    })
    .await
}

#[tauri::command]
async fn reorder_roots(
    engine: State<'_, Engine>,
    work_id: String,
    order: Vec<(String, String)>,
) -> Reply<Vec<vivarium_engine::RootSummary>> {
    blocking(&engine, move |engine| {
        engine.reorder_roots(&work_id, &order)
    })
    .await
}

#[tauri::command]
async fn move_root_to_group(
    engine: State<'_, Engine>,
    work_id: String,
    type_id: String,
    root_id: String,
    group_id: String,
    base: String,
) -> Reply<RootView> {
    blocking(&engine, move |engine| {
        engine.move_root_to_group(&work_id, &type_id, &root_id, &group_id, &base)
    })
    .await
}

#[tauri::command]
async fn work_map(
    engine: State<'_, Engine>,
    work_id: String,
    group: Option<String>,
    current: Option<String>,
) -> Reply<MapView> {
    blocking(&engine, move |engine| {
        engine.work_map(&work_id, group.as_deref(), current.as_deref())
    })
    .await
}

#[tauri::command]
async fn work_timeline(
    engine: State<'_, Engine>,
    work_id: String,
    group: Option<String>,
    current: Option<String>,
) -> Reply<Timeline> {
    blocking(&engine, move |engine| {
        engine.work_timeline(&work_id, group.as_deref(), current.as_deref())
    })
    .await
}

#[tauri::command]
async fn arrange_event(
    engine: State<'_, Engine>,
    work_id: String,
    event_id: String,
    base: String,
    before: Option<String>,
) -> Reply<Timeline> {
    blocking(&engine, move |engine| {
        engine.arrange_event(&work_id, &event_id, &base, before.as_deref())
    })
    .await
}

#[tauri::command]
pub(crate) async fn branch_mentions(
    engine: State<'_, Engine>,
    work_id: String,
    branch_id: String,
    paragraphs: Vec<vivarium_engine::MentionParagraph>,
) -> Reply<Vec<vivarium_engine::MentionMark>> {
    blocking(&engine, move |engine| {
        engine.branch_mentions(&work_id, &branch_id, paragraphs)
    })
    .await
}

#[tauri::command]
pub(crate) async fn mention_preview(
    engine: State<'_, Engine>,
    work_id: String,
    root_id: String,
) -> Reply<vivarium_engine::PreviewRoot> {
    blocking(&engine, move |engine| {
        engine.mention_preview(&work_id, &root_id)
    })
    .await
}

#[tauri::command]
pub(crate) async fn root_mentions(
    engine: State<'_, Engine>,
    work_id: String,
    root_id: String,
    draft: Option<vivarium_engine::MentionDraft>,
) -> Reply<vivarium_engine::RootMentions> {
    blocking(&engine, move |engine| {
        engine.root_mentions(&work_id, &root_id, draft)
    })
    .await
}

#[tauri::command]
pub(crate) async fn relation_scenes(
    engine: State<'_, Engine>,
    work_id: String,
    root_id: String,
) -> Reply<vivarium_engine::RelationScenes> {
    blocking(&engine, move |engine| {
        engine.relation_scenes(&work_id, &root_id)
    })
    .await
}

#[tauri::command]
pub(crate) async fn dismiss_mention(
    engine: State<'_, Engine>,
    work_id: String,
    branch_id: String,
    revision: String,
    mark: vivarium_engine::MentionMark,
) -> Reply<()> {
    blocking(&engine, move |engine| {
        engine.dismiss_mention(&work_id, &branch_id, &revision, mark)
    })
    .await
}

#[tauri::command]
async fn create_relation(
    engine: State<'_, Engine>,
    work_id: String,
    first: String,
    second: String,
    label: String,
) -> Reply<NewRelation> {
    let date = shell::decision_date();
    blocking(&engine, move |engine| {
        engine.create_relation(&work_id, &first, &second, &label, &date)
    })
    .await
}

#[tauri::command]
async fn deprecate_root(
    engine: State<'_, Engine>,
    work_id: String,
    root_id: String,
    base: String,
    replacement: Option<String>,
) -> Reply<RootView> {
    blocking(&engine, move |engine| {
        engine.deprecate_root(&work_id, &root_id, &base, replacement.as_deref())
    })
    .await
}

/// Deletes a root: its file goes, and the version history keeps a copy.
#[tauri::command]
async fn delete_root(
    engine: State<'_, Engine>,
    work_id: String,
    root_id: String,
    base: String,
) -> Reply<()> {
    blocking(&engine, move |engine| {
        engine.delete_root(&work_id, &root_id, &base)
    })
    .await
}

#[tauri::command]
async fn reactivate_root(
    engine: State<'_, Engine>,
    work_id: String,
    root_id: String,
    base: String,
) -> Reply<RootView> {
    blocking(&engine, move |engine| {
        engine.reactivate_root(&work_id, &root_id, &base)
    })
    .await
}

#[tauri::command]
async fn set_root_type(
    engine: State<'_, Engine>,
    work_id: String,
    root_id: String,
    base: String,
    type_id: String,
) -> Reply<RootView> {
    blocking(&engine, move |engine| {
        engine.set_root_type(&work_id, &root_id, &base, &type_id)
    })
    .await
}

#[tauri::command]
async fn fill_root(
    engine: State<'_, Engine>,
    work_id: String,
    type_id: String,
    name: String,
) -> Reply<RootFill> {
    engine
        .fill_root(&work_id, &type_id, &name)
        .await
        .map_err(|error| error.to_api())
}

#[tauri::command]
async fn root_proposals(
    engine: State<'_, Engine>,
    work_id: String,
    root_id: String,
) -> Reply<RootProposals> {
    blocking(&engine, move |engine| {
        engine.root_proposals(&work_id, &root_id)
    })
    .await
}

#[tauri::command]
async fn root_knowledge(
    engine: State<'_, Engine>,
    work_id: String,
    root_id: String,
) -> Reply<Vec<RootKnowledge>> {
    blocking(&engine, move |engine| {
        engine.root_knowledge(&work_id, &root_id)
    })
    .await
}
