//! Spelling, the norm, the Mac's dictionary, reading aloud and dictation.

use super::{Reply, blocking, failed, off_thread};
use crate::dictation::Dictation;
use crate::mac::{finder, spelling};
use crate::{clipboard, dictionary, speech};
use tauri::{AppHandle, State, WebviewWindow};
use vivarium_engine::{
    CommentPlacement, DictationModel, DictationSettings, EditAction, Engine, IgnoreEdit,
    IgnoredWords, ListenSettings, LookUpIn, NormReport, NormSlip, PasteOffer, SaveReceipt,
    SpeechControl, SpeechVoice, SpellingCheck, SpellingEdit, SpellingParagraph, SpellingSettings,
    UnknownNameCard, WordEntry,
};

area! {
    check_norm,
    fix_norm,
    spelling_settings,
    check_spelling,
    listen_settings,
    speech_voices,
    speech_control,
    spelling_suggestions,
    ignore_spelling,
    look_up_word,
    open_word,
    paste_offer,
    edit_text,
    unknown_names,
    crutch_words,
    dictation_settings,
    dictation_model,
    dictation_download,
    dictation_pause,
    dictation_remove,
    dictation_start,
    dictation_stop,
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
            engine.check_norm(&work_id, &branch_id)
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
async fn spelling_settings(
    engine: State<'_, Engine>,
    edit: Option<SpellingEdit>,
) -> Reply<SpellingSettings> {
    blocking(&engine, move |engine| engine.spelling_settings(edit)).await
}

#[tauri::command]
async fn check_spelling(
    engine: State<'_, Engine>,
    work_id: Option<String>,
    paragraphs: Vec<SpellingParagraph>,
) -> Reply<SpellingCheck> {
    blocking(&engine, move |engine| {
        engine.check_spelling(work_id.as_deref(), paragraphs)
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

// The system checker runs on the main thread, off the async threads that wait for it.
#[tauri::command]
async fn spelling_suggestions(app: AppHandle, word: String) -> Reply<Vec<String>> {
    off_thread(move || spelling::suggestions(&app, &word)).await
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
    off_thread(move || dictionary::look_up(&app, &word)).await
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
    clipboard::edit(&window, action).map_err(failed)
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
    off_thread(move || dictation.remove(&engine)).await
}

#[tauri::command]
fn dictation_start(engine: State<'_, Engine>, dictation: State<'_, Dictation>) -> Reply<()> {
    dictation.start(&engine).map_err(|error| error.to_api())
}

#[tauri::command]
fn dictation_stop(dictation: State<'_, Dictation>) {
    dictation.stop();
}
