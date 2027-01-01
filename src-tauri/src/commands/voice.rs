//! The author's voice, their preferences and the style of the work.

use super::{Reply, blocking, failed};
use crate::author_folder;
use tauri::{AppHandle, State};
use vivarium_engine::{
    Engine, PreferenceEdit, PreferencesView, StyleCapsView, StyleReport, VoiceAction,
    VoiceSentence, VoiceVersion, VoiceView,
};

area! {
    style_caps,
    edit_style_caps,
    style_report,
    preferences,
    add_preference,
    edit_preference,
    remove_preference,
    decide_preference,
    voice,
    set_voice_polish,
    mark_voice,
    change_voice,
    undo_voice,
    voice_history,
    voice_sentences,
    decline_voice,
    bring_voice,
    export_voice_skill,
}

/// The author's style caps and each work's own, as they are written.
#[tauri::command]
async fn style_caps(engine: State<'_, Engine>) -> Reply<StyleCapsView> {
    blocking(&engine, |engine| engine.style_caps()).await
}

/// Replaces the lines of one scope of the caps: a work's, or the shared ones.
#[tauri::command]
async fn edit_style_caps(
    engine: State<'_, Engine>,
    work_id: Option<String>,
    text: String,
) -> Reply<StyleCapsView> {
    blocking(&engine, move |engine| {
        engine.edit_style_caps(work_id.as_deref(), &text)
    })
    .await
}

/// What a saved part says against the caps, the dialect and what the work repeats.
#[tauri::command]
async fn style_report(
    engine: State<'_, Engine>,
    work_id: String,
    branch_id: String,
) -> Reply<StyleReport> {
    blocking(&engine, move |engine| {
        engine.style_report(&work_id, &branch_id)
    })
    .await
}

/// The author's preference rules and the proposals that wait.
#[tauri::command]
async fn preferences(engine: State<'_, Engine>) -> Reply<PreferencesView> {
    blocking(&engine, |engine| engine.preferences()).await
}

/// Adds a rule the author wrote.
#[tauri::command]
async fn add_preference(engine: State<'_, Engine>, edit: PreferenceEdit) -> Reply<PreferencesView> {
    blocking(&engine, move |engine| engine.add_preference(&edit)).await
}

/// Changes a rule.
#[tauri::command]
async fn edit_preference(
    engine: State<'_, Engine>,
    id: String,
    edit: PreferenceEdit,
) -> Reply<PreferencesView> {
    blocking(&engine, move |engine| engine.edit_preference(&id, &edit)).await
}

/// Removes a rule or a proposal.
#[tauri::command]
async fn remove_preference(engine: State<'_, Engine>, id: String) -> Reply<PreferencesView> {
    blocking(&engine, move |engine| engine.remove_preference(&id)).await
}

/// Accepts a proposal, with the scene kind the author chose, or discards it.
#[tauri::command]
async fn decide_preference(
    engine: State<'_, Engine>,
    id: String,
    accept: bool,
    scene: Option<String>,
) -> Reply<PreferencesView> {
    blocking(&engine, move |engine| {
        engine.decide_preference(&id, accept, scene.as_deref())
    })
    .await
}

/// The author's voice, shared across their works.
#[tauri::command]
async fn voice(engine: State<'_, Engine>) -> Reply<VoiceView> {
    blocking(&engine, |engine| engine.voice()).await
}

/// Turns "Polish my voice" on or off.
#[tauri::command]
async fn set_voice_polish(engine: State<'_, Engine>, polish: bool) -> Reply<bool> {
    blocking(&engine, move |engine| engine.set_voice_polish(polish)).await
}

/// Marks a passage of a branch as "this is it" for the ideal voice.
#[tauri::command]
async fn mark_voice(
    engine: State<'_, Engine>,
    work_id: String,
    branch_id: String,
    quote: String,
) -> Reply<()> {
    blocking(&engine, move |engine| {
        engine.mark_voice(&work_id, &branch_id, &quote)
    })
    .await
}

/// Makes one change to the voice of a kind of writing.
#[tauri::command]
async fn change_voice(
    engine: State<'_, Engine>,
    kind: String,
    action: VoiceAction,
) -> Reply<VoiceView> {
    blocking(&engine, move |engine| engine.change_voice(&kind, action)).await
}

/// Undoes the last change made to the voice.
#[tauri::command]
async fn undo_voice(engine: State<'_, Engine>) -> Reply<VoiceView> {
    blocking(&engine, move |engine| engine.undo_voice()).await
}

/// The versions of a trait.
#[tauri::command]
async fn voice_history(
    engine: State<'_, Engine>,
    kind: String,
    name: String,
) -> Reply<Vec<VoiceVersion>> {
    blocking(&engine, move |engine| engine.voice_history(&kind, &name)).await
}

/// The sentences of the space's parts that hold what is being looked for.
#[tauri::command]
async fn voice_sentences(engine: State<'_, Engine>, query: String) -> Reply<Vec<VoiceSentence>> {
    blocking(&engine, move |engine| engine.voice_sentences(&query)).await
}

/// Remembers that a proposal is not the author's.
#[tauri::command]
async fn decline_voice(engine: State<'_, Engine>, text: String) -> Reply<()> {
    blocking(&engine, move |engine| engine.decline_voice(&text)).await
}

/// Starts the current voice from a document the author chooses; `false` when they choose none.
#[tauri::command]
async fn bring_voice(app: AppHandle, engine: State<'_, Engine>, kind: String) -> Reply<bool> {
    let picked = author_folder::pick_document(&app, "PICK_VOICE")
        .await
        .map_err(failed)?;
    let Some(source) = picked else {
        return Ok(false);
    };
    blocking(&engine, move |engine| {
        engine
            .bring_voice(&kind, std::path::Path::new(&source))
            .map(|()| true)
    })
    .await
}

/// Asks the author where to save her voice as a skill and writes it there. `None` when she closed
/// the panel.
#[tauri::command]
async fn export_voice_skill(
    app: AppHandle,
    engine: State<'_, Engine>,
) -> Reply<Option<vivarium_engine::VoiceSkillReceipt>> {
    let downloads = tauri::Manager::path(&app)
        .download_dir()
        .ok()
        .and_then(|path| path.into_os_string().into_string().ok());
    let picked = author_folder::pick_save(&app, "SAVE_SKILL", "SKILL.md", downloads)
        .await
        .map_err(failed)?;
    let Some(target) = picked else {
        return Ok(None);
    };
    blocking(&engine, move |engine| {
        engine
            .export_voice_skill(std::path::Path::new(&target))
            .map(Some)
    })
    .await
}
