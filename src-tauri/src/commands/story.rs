//! What the story's checks say about the work: the function of the characters and the setups and
//! payoffs, read from the author's files.

use super::{Reply, blocking};
use tauri::State;
use vivarium_engine::{Engine, StoryFunctions, StorySetups};

area! {
    story_functions,
    story_setups,
}

/// What each character moves, part by part, with the warnings that come from it.
#[tauri::command]
async fn story_functions(engine: State<'_, Engine>, work_id: String) -> Reply<StoryFunctions> {
    blocking(&engine, move |engine| engine.story_functions(&work_id)).await
}

/// The setups the story planted and has not paid, and the payoffs nothing planted.
#[tauri::command]
async fn story_setups(engine: State<'_, Engine>, work_id: String) -> Reply<StorySetups> {
    blocking(&engine, move |engine| engine.story_setups(&work_id)).await
}
