//! Scenes inside the parts: the list the navigator shows, and what the author does to the scenes of the
//! open part.

use super::{Reply, blocking};
use tauri::State;
use vivarium_engine::{
    Engine, PresenceChoice, PresencePreview, PresenceProposal, PresenceScope, ReviewStage,
    SceneAction, SceneList, SceneReceipt, SceneSuggestions, StoryWarning, VersionText,
};

area! {
    work_scenes,
    scene_action,
    scene_version_text,
    story_warnings,
    scene_suggestions,
    presence_preview,
    check_presence,
    stop_presence,
    presence_proposals,
    accept_presence,
    dismiss_presence,
    set_scene_presence,
    move_blocks,
    undo_block_move,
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

/// What a check of who is present would read, said before it starts. Nothing is asked of the AI.
#[tauri::command]
async fn presence_preview(
    engine: State<'_, Engine>,
    work_id: String,
    scope: PresenceScope,
) -> Reply<PresencePreview> {
    blocking(&engine, move |engine| {
        engine.presence_preview(&work_id, &scope)
    })
    .await
}

/// Asks the fast model who is present in the scenes of a relationship or a part, and waits for it.
#[tauri::command]
async fn check_presence(
    engine: State<'_, Engine>,
    work_id: String,
    scope: PresenceScope,
) -> Reply<ReviewStage> {
    blocking(&engine, move |engine| {
        engine.check_presence(&work_id, &scope)
    })
    .await
}

/// Stops the check that is running.
#[tauri::command]
async fn stop_presence(engine: State<'_, Engine>) -> Reply<()> {
    blocking(&engine, move |engine| {
        engine.stop_presence();
        Ok(())
    })
    .await
}

/// What the AI proposed of who is present and the author has not decided.
#[tauri::command]
async fn presence_proposals(
    engine: State<'_, Engine>,
    work_id: String,
    scope: Option<PresenceScope>,
) -> Reply<Vec<PresenceProposal>> {
    blocking(&engine, move |engine| {
        engine.presence_proposals(&work_id, scope.as_ref())
    })
    .await
}

/// The author accepts a proposal: the character is present in the scene from now on.
#[tauri::command]
async fn accept_presence(
    engine: State<'_, Engine>,
    work_id: String,
    choice: PresenceChoice,
) -> Reply<()> {
    blocking(&engine, move |engine| {
        engine.accept_presence(&work_id, &choice)
    })
    .await
}

/// The author sets a proposal aside; it is not offered again for the same text.
#[tauri::command]
async fn dismiss_presence(
    engine: State<'_, Engine>,
    work_id: String,
    choice: PresenceChoice,
) -> Reply<()> {
    blocking(&engine, move |engine| {
        engine.dismiss_presence(&work_id, &choice)
    })
    .await
}

/// The author says whether a character is in a scene, over what the names show (or, with no answer,
/// lets the names decide again).
#[tauri::command]
async fn set_scene_presence(
    engine: State<'_, Engine>,
    work_id: String,
    branch_id: String,
    scene: u32,
    root: String,
    said: Option<bool>,
) -> Reply<()> {
    blocking(&engine, move |engine| {
        engine.set_scene_presence(&work_id, &branch_id, scene, &root, said)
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
