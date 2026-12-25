//! Language, craft and publishing: norm, spelling, listening, metrics and the copy for publishing.

use super::{Reply, blocking};
use crate::{clipboard, dictionary, finder, shell, speech, spelling};
use tauri::{AppHandle, State, WebviewWindow};
use vivarium_engine::{
    ApiError, BlockEdit, CommentEditState, CommentPlacement, CopyReceipt, EditAction, Engine,
    ErrorCode, IgnoreEdit, IgnoredWords, ListenSettings, LookUpIn, NormReport, NormSlip,
    PasteOffer, PreferenceEdit, PreferencesView, PublishInfo, PublishReceipt, SaveReceipt,
    SpeechControl, SpeechVoice, SpellingCheck, SpellingEdit, SpellingParagraph, SpellingSettings,
    StyleCapsView, StyleReport, UnknownNameCard, WordEntry,
};

area! {
    copy_for_publishing,
    copy_part,
    check_norm,
    fix_norm,
    publish_info,
    publish_branch,
    spelling_settings,
    check_spelling,
    listen_settings,
    speech_voices,
    speech_control,
    work_metrics,
    set_metrics_aside,
    spelling_suggestions,
    ignore_spelling,
    look_up_word,
    open_word,
    paste_offer,
    edit_text,
    unknown_names,
    crutch_words,
    style_caps,
    edit_style_caps,
    style_report,
    preferences,
    add_preference,
    edit_preference,
    remove_preference,
    decide_preference,
}

#[tauri::command]
async fn copy_for_publishing(
    engine: State<'_, Engine>,
    work_id: String,
    branch_id: String,
    revision: String,
) -> Reply<CopyReceipt> {
    blocking(&engine, move |engine| {
        engine.copy_for_publishing(
            &work_id,
            &branch_id,
            &revision,
            &shell::decision_date(),
            clipboard::write,
        )
    })
    .await
}

/// Puts a part's saved text on the clipboard from Entregas, without opening it.
#[tauri::command]
async fn copy_part(
    engine: State<'_, Engine>,
    work_id: String,
    branch_id: String,
) -> Reply<CopyReceipt> {
    blocking(&engine, move |engine| {
        engine.copy_part(
            &work_id,
            &branch_id,
            &shell::decision_date(),
            clipboard::write,
        )
    })
    .await
}

#[tauri::command]
async fn check_norm(
    engine: State<'_, Engine>,
    work_id: String,
    branch_id: String,
    noted: bool,
) -> Reply<NormReport> {
    blocking(&engine, move |engine| {
        if noted {
            engine.check_norm(&work_id, &branch_id, &shell::decision_date())
        } else {
            engine.norm_now(&work_id, &branch_id)
        }
    })
    .await
}

#[tauri::command]
async fn fix_norm(
    engine: State<'_, Engine>,
    work_id: String,
    branch_id: String,
    base: String,
    placements: Option<Vec<CommentPlacement>>,
    only: Option<Vec<NormSlip>>,
) -> Reply<SaveReceipt> {
    blocking(&engine, move |engine| {
        engine.fix_norm(&work_id, &branch_id, &base, placements, only.as_deref())
    })
    .await
}

#[tauri::command]
async fn publish_info(
    engine: State<'_, Engine>,
    work_id: String,
    branch_id: String,
) -> Reply<PublishInfo> {
    blocking(&engine, move |engine| {
        engine.publish_info(&work_id, &branch_id)
    })
    .await
}

#[tauri::command]
async fn publish_branch(
    engine: State<'_, Engine>,
    work_id: String,
    branch_id: String,
    blocks: Option<Vec<BlockEdit>>,
    base: String,
    review: Option<CommentEditState>,
) -> Reply<PublishReceipt> {
    let date = shell::decision_date();
    blocking(&engine, move |engine| {
        engine.publish_branch(&work_id, &branch_id, blocks, &base, &date, review)
    })
    .await
}

#[tauri::command]
async fn spelling_settings(
    engine: State<'_, Engine>,
    edit: Option<SpellingEdit>,
) -> Reply<SpellingSettings> {
    blocking(&engine, move |engine| engine.spelling_settings(edit)).await
}

#[tauri::command]
async fn check_spelling(
    app: AppHandle,
    engine: State<'_, Engine>,
    work_id: Option<String>,
    paragraphs: Vec<SpellingParagraph>,
) -> Reply<SpellingCheck> {
    blocking(&engine, move |engine| {
        let context = engine.spelling_context(work_id.as_deref())?;
        let results = spelling::check(&app, &context, paragraphs)?;
        Ok(context.checked(results))
    })
    .await
}

#[tauri::command]
async fn listen_settings(
    engine: State<'_, Engine>,
    next: Option<ListenSettings>,
) -> Reply<ListenSettings> {
    blocking(&engine, move |engine| engine.listen_settings(next)).await
}

// Synchronous Tauri commands run on the main thread, which owns the system synthesizer.
#[tauri::command]
fn speech_voices() -> Reply<Vec<SpeechVoice>> {
    speech::voices().map_err(|error| error.to_api())
}

#[tauri::command]
fn speech_control(engine: State<'_, Engine>, control: SpeechControl) -> Reply<()> {
    speech::control(&engine, control).map_err(|error| error.to_api())
}

#[tauri::command]
async fn set_metrics_aside(
    engine: State<'_, Engine>,
    work_id: String,
    change: vivarium_engine::AsideChange,
) -> Reply<()> {
    blocking(&engine, move |engine| {
        engine.set_metrics_aside(&work_id, change)
    })
    .await
}

#[tauri::command]
async fn work_metrics(
    engine: State<'_, Engine>,
    work_id: String,
    draft: Option<vivarium_engine::MetricsDraft>,
) -> Reply<vivarium_engine::WorkMetrics> {
    blocking(&engine, move |engine| engine.work_metrics(&work_id, draft)).await
}

// The system checker runs on the main thread, off the async threads that wait for it.
#[tauri::command]
async fn spelling_suggestions(app: AppHandle, word: String) -> Reply<Vec<String>> {
    tauri::async_runtime::spawn_blocking(move || spelling::suggestions(&app, &word))
        .await
        .map_err(|error| failed(&error))?
        .map_err(|error| error.to_api())
}

#[tauri::command]
async fn ignore_spelling(
    engine: State<'_, Engine>,
    work_id: String,
    edit: IgnoreEdit,
) -> Reply<IgnoredWords> {
    blocking(&engine, move |engine| {
        engine.ignore_spelling(&work_id, edit)
    })
    .await
}

/// What the Mac's dictionary says of a word, or nothing when it does not have it.
#[tauri::command]
async fn look_up_word(app: AppHandle, word: String) -> Reply<Option<WordEntry>> {
    tauri::async_runtime::spawn_blocking(move || dictionary::look_up(&app, &word))
        .await
        .map_err(|error| failed(&error))?
        .map_err(|error| error.to_api())
}

/// Opens a word in Diccionario or looks it up in the web. The address is built here: the window only says the word.
#[tauri::command]
async fn open_word(engine: State<'_, Engine>, word: String, place: LookUpIn) -> Reply<()> {
    blocking(&engine, move |_| {
        finder::url(&vivarium_engine::look_up_address(&word, place))
    })
    .await
}

/// What the clipboard holds that a text can take.
#[tauri::command]
fn paste_offer() -> PasteOffer {
    clipboard::offer()
}

/// Cuts, copies or pastes where the keyboard is in the window that asks.
#[tauri::command]
fn edit_text(window: WebviewWindow, action: EditAction) -> Reply<()> {
    clipboard::edit(&window, action).map_err(|error| failed(&error))
}

fn failed(error: &impl std::fmt::Display) -> ApiError {
    ApiError {
        code: ErrorCode::Io,
        detail: Some(error.to_string()),
    }
}

#[tauri::command]
async fn unknown_names(
    engine: State<'_, Engine>,
    work_id: String,
    branch_id: String,
    flagged: Vec<String>,
) -> Reply<Vec<UnknownNameCard>> {
    blocking(&engine, move |engine| {
        engine.unknown_names(&work_id, &branch_id, &flagged)
    })
    .await
}

#[tauri::command]
async fn crutch_words(engine: State<'_, Engine>, next: Option<Vec<String>>) -> Reply<Vec<String>> {
    blocking(&engine, move |engine| engine.crutch_words(next)).await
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
