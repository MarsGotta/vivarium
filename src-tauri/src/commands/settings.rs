//! Settings, the voice, dictation, connections and project health.

use super::{Reply, blocking, connections};
use crate::author_folder;
use crate::dictation::Dictation;
use tauri::{AppHandle, State};
use vivarium_engine::{ApiError, ErrorCode};
use vivarium_engine::{
    Appearance, ClaudeStatus, CodexStatus, DictationModel, DictationSettings, Engine, EngineError,
    LayoutSettings, ModelSettings, SkillInfo, SkillMode, SpaceStatus, TextSettings, VoiceAction,
    VoiceSentence, VoiceVersion, VoiceView,
};

area! {
    appearance,
    models,
    text_settings,
    layout_settings,
    recent_blocks,
    skills,
    set_skill_mode,
    set_skill_hidden,
    space_folder,
    change_space,
    keeps_versions,
    voice,
    set_voice_polish,
    mark_voice,
    change_voice,
    undo_voice,
    voice_history,
    voice_sentences,
    decline_voice,
    bring_voice,
    dictation_settings,
    dictation_model,
    dictation_download,
    dictation_pause,
    dictation_remove,
    dictation_start,
    dictation_stop,
    project_health,
    live_health,
    codex_setup,
    show_root_in_main,
    show_place_in_main,
    show_main_window,
    export_voice_skill,
    rebuild_index,
    resolve_alias,
    drop_alias,
    keep_alias,
    recover_file,
}

/// The appearance the space is shown in, or the one it is changed to.
#[tauri::command]
async fn appearance(engine: State<'_, Engine>, next: Option<Appearance>) -> Reply<Appearance> {
    blocking(&engine, move |engine| engine.appearance(next)).await
}

/// The model of each task, in the work that is open if there is one, and the models that are connected now.
#[tauri::command]
async fn models(engine: State<'_, Engine>, work_id: Option<String>) -> Reply<ModelSettings> {
    let (claude, codex) = connections(&engine).await;
    blocking(&engine, move |engine| {
        engine.models(work_id.as_deref(), claude, codex)
    })
    .await
}

/// How the text looks, or what it is changed to.
#[tauri::command]
async fn text_settings(
    engine: State<'_, Engine>,
    next: Option<TextSettings>,
) -> Reply<TextSettings> {
    blocking(&engine, move |engine| engine.text_settings(next)).await
}

/// The widths of the workspace's side columns, or what they are changed to.
#[tauri::command]
async fn layout_settings(
    engine: State<'_, Engine>,
    next: Option<LayoutSettings>,
) -> Reply<LayoutSettings> {
    blocking(&engine, move |engine| engine.layout_settings(next)).await
}

/// The blocks the author inserted last, the newest first; `used` is the one they have just inserted.
#[tauri::command]
async fn recent_blocks(engine: State<'_, Engine>, used: Option<String>) -> Reply<Vec<String>> {
    blocking(&engine, move |engine| engine.recent_blocks(used)).await
}

/// The skills in the author space, each with the mode the author gave it.
#[tauri::command]
async fn skills(engine: State<'_, Engine>) -> Reply<Vec<SkillInfo>> {
    blocking(&engine, |engine| engine.skills()).await
}

/// Keeps the mode the author chose for one skill.
#[tauri::command]
async fn set_skill_mode(engine: State<'_, Engine>, name: String, mode: SkillMode) -> Reply<()> {
    blocking(&engine, move |engine| engine.set_skill_mode(&name, mode)).await
}

/// Keeps whether the author hides one skill.
#[tauri::command]
async fn set_skill_hidden(engine: State<'_, Engine>, name: String, hidden: bool) -> Reply<()> {
    blocking(&engine, move |engine| {
        engine.set_skill_hidden(&name, hidden)
    })
    .await
}

/// The folder of the author space.
#[tauri::command]
async fn space_folder(engine: State<'_, Engine>) -> Reply<String> {
    blocking(&engine, |engine| engine.space_folder()).await
}

/// Whether the author space keeps versions.
#[tauri::command]
async fn keeps_versions(engine: State<'_, Engine>) -> Reply<bool> {
    blocking(&engine, |engine| engine.keeps_versions()).await
}

/// Opens another folder, which the author picked, as the author space. Nothing is moved.
#[tauri::command]
async fn change_space(engine: State<'_, Engine>, folder: String) -> Reply<SpaceStatus> {
    blocking(&engine, move |engine| engine.change_space(&folder)).await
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
    let picked = author_folder::pick_document(&app, "VIVARIUM_DEBUG_PICK_VOICE")
        .await
        .map_err(|error| EngineError::Io(error.to_string()).to_api())?;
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

/// What the author chose for dictation (language and shortcut), or what it is changed to.
#[tauri::command]
async fn dictation_settings(
    engine: State<'_, Engine>,
    next: Option<DictationSettings>,
) -> Reply<DictationSettings> {
    blocking(&engine, move |engine| engine.dictation_settings(next)).await
}

#[tauri::command]
fn dictation_model(dictation: State<'_, Dictation>) -> DictationModel {
    dictation.model()
}

#[tauri::command]
fn dictation_download(engine: State<'_, Engine>, dictation: State<'_, Dictation>) {
    dictation.download(&engine);
}

#[tauri::command]
fn dictation_pause(dictation: State<'_, Dictation>) {
    dictation.pause();
}

#[tauri::command]
async fn dictation_remove(engine: State<'_, Engine>, dictation: State<'_, Dictation>) -> Reply<()> {
    let (engine, dictation) = (engine.inner().clone(), dictation.inner().clone());
    tauri::async_runtime::spawn_blocking(move || dictation.remove(&engine))
        .await
        .map_err(|error| EngineError::Io(error.to_string()).to_api())?
        .map_err(|error| error.to_api())
}

#[tauri::command]
fn dictation_start(engine: State<'_, Engine>, dictation: State<'_, Dictation>) {
    dictation.start(&engine);
}

#[tauri::command]
fn dictation_stop(dictation: State<'_, Dictation>) {
    dictation.stop();
}

#[tauri::command]
async fn project_health(
    engine: State<'_, Engine>,
    work_id: String,
) -> Reply<Vec<vivarium_engine::HealthFinding>> {
    blocking(&engine, move |engine| engine.project_health(&work_id)).await
}

/// What is wrong with the connections and the dictation model now, from what the app saw of them.
#[tauri::command]
fn live_health(
    claude: ClaudeStatus,
    codex: CodexStatus,
    model: DictationModel,
) -> Vec<vivarium_engine::HealthFinding> {
    vivarium_engine::live_findings(&claude, codex, &model)
}

/// Forgets what the index kept of the branches that changed, so it makes it again from the files.
#[tauri::command]
async fn rebuild_index(engine: State<'_, Engine>, work_id: String) -> Reply<()> {
    blocking(&engine, move |engine| engine.rebuild_index(&work_id)).await
}

/// Keeps a repeated alias in one root and takes it out of the others.
#[tauri::command]
async fn resolve_alias(
    engine: State<'_, Engine>,
    work_id: String,
    alias: String,
    keep: String,
) -> Reply<()> {
    blocking(&engine, move |engine| {
        engine.resolve_alias(&work_id, &alias, &keep)
    })
    .await
}

/// Takes an alias that is part of other roots' names out of the roots that declare it.
#[tauri::command]
async fn drop_alias(engine: State<'_, Engine>, work_id: String, alias: String) -> Reply<()> {
    blocking(&engine, move |engine| engine.drop_alias(&work_id, &alias)).await
}

/// Keeps an alias that is part of other roots' names where it is, and Salud says nothing more of it.
#[tauri::command]
async fn keep_alias(engine: State<'_, Engine>, work_id: String, alias: String) -> Reply<()> {
    blocking(&engine, move |engine| engine.keep_alias(&work_id, &alias)).await
}

/// Brings a missing document of the work back from the versions.
#[tauri::command]
async fn recover_file(engine: State<'_, Engine>, work_id: String, path: String) -> Reply<()> {
    blocking(&engine, move |engine| engine.recover_file(&work_id, &path)).await
}

/// Opens OpenAI's instructions to install the Codex command, in the default browser.
#[tauri::command]
async fn codex_setup() -> Reply<()> {
    crate::finder::url("https://developers.openai.com/codex/cli").map_err(|error| error.to_api())
}

/// Brings the main window to the front and tells it to open a root: the Settings window has no work of
/// its own, so a finding of the project health asks the window that has it.
#[tauri::command]
fn show_root_in_main(app: tauri::AppHandle, work_id: String, root_id: String) -> Reply<()> {
    use tauri::{Emitter, Manager};

    let io = |error: tauri::Error| ApiError {
        code: ErrorCode::Io,
        detail: Some(error.to_string()),
    };
    if let Some(window) = app.get_webview_window("main") {
        window.set_focus().map_err(io)?;
    }
    app.emit_to(
        "main",
        "open-root",
        serde_json::json!({ "workId": work_id, "rootId": root_id }),
    )
    .map_err(io)
}

/// Brings the main window to the front and tells it to open a place of a work: a part, a document, a
/// root or a note of the notebook. The Settings window has no work of its own.
#[tauri::command]
fn show_place_in_main(
    app: tauri::AppHandle,
    work_id: String,
    kind: vivarium_engine::PlaceKind,
    id: String,
) -> Reply<()> {
    use tauri::{Emitter, Manager};

    let io = |error: tauri::Error| ApiError {
        code: ErrorCode::Io,
        detail: Some(error.to_string()),
    };
    if let Some(window) = app.get_webview_window("main") {
        window.set_focus().map_err(io)?;
    }
    app.emit_to(
        "main",
        "open-place",
        serde_json::json!({ "workId": work_id, "kind": kind, "id": id }),
    )
    .map_err(io)
}

/// Brings the main window to the front: the Settings window asked it to do something the author wants to see there.
#[tauri::command]
fn show_main_window(app: tauri::AppHandle) -> Reply<()> {
    use tauri::Manager;

    match app.get_webview_window("main") {
        Some(window) => window.set_focus().map_err(|error| ApiError {
            code: ErrorCode::Io,
            detail: Some(error.to_string()),
        }),
        None => Ok(()),
    }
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
    let picked = author_folder::pick_save(&app, "VIVARIUM_DEBUG_SAVE_SKILL", "SKILL.md", downloads)
        .await
        .map_err(|error| EngineError::Io(error.to_string()).to_api())?;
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
