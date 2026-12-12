//! Scenes inside the parts: the list the navigator shows, and what the author does to the scenes of the
//! open part.

use super::{Reply, blocking};
use tauri::State;
use vivarium_engine::{
    Engine, SceneAction, SceneList, SceneReceipt, SceneSuggestions, StoryWarning, VersionText,
};

area! {
    work_scenes,
    scene_action,
    scene_version_text,
    story_warnings,
    scene_suggestions,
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

/// The text of one scene as an earlier version of the branch had it.
#[tauri::command]
async fn scene_version_text(
    engine: State<'_, Engine>,
    work_id: String,
    branch_id: String,
    version_id: String,
    scene_id: String,
) -> Reply<VersionText> {
    blocking(&engine, move |engine| {
        engine.scene_version_text(&work_id, &branch_id, &version_id, &scene_id)
    })
    .await
}

/// What the scenes of the work do not agree about in the story's time and in who knows what, for one
/// part: each with its quote, its place and what to do. Nothing is written.
#[tauri::command]
async fn story_warnings(
    engine: State<'_, Engine>,
    work_id: String,
    branch_id: String,
) -> Reply<Vec<StoryWarning>> {
    blocking(&engine, move |engine| {
        engine.story_warnings(&work_id, &branch_id)
    })
    .await
}

/// The places and the characters a scene's prose names, for its popover.
#[tauri::command]
async fn scene_suggestions(
    engine: State<'_, Engine>,
    work_id: String,
    branch_id: String,
    scene: u32,
) -> Reply<SceneSuggestions> {
    blocking(&engine, move |engine| {
        engine.scene_suggestions(&work_id, &branch_id, scene)
    })
    .await
}
