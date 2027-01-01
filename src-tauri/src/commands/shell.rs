//! The windows of the app: their menus, their place on the screen and the record of errors.

use super::{Reply, blocking, failed, off_thread};
use crate::mac::finder;
use crate::shell::bring_forward;
use crate::{clock, closing, shell};
use std::collections::HashMap;
use tauri::{AppHandle, State, WebviewWindow};
use vivarium_engine::{Engine, EngineError, ScreenTrouble, SystemPane};

area! {
    show_place_in_main,
    show_main_window,
    set_focus_chrome,
    hold_window_zoom,
    open_settings,
    note_trouble,
    #[cfg(debug_assertions)] debug_help_menu,
    #[cfg(debug_assertions)] debug_appearance,
    #[cfg(debug_assertions)] debug_window_controls,
    open_system_settings,
    clock_now,
    confirm_close,
    keep_open,
    set_menu_state,
    #[cfg(debug_assertions)] debug_menu_state,
}

/// Only the window that holds her text says whether the app may close: any other knows nothing of what is unsaved in it.
fn from_the_main_window(window: &WebviewWindow) -> Reply<()> {
    if window.label() == shell::MAIN_WINDOW {
        return Ok(());
    }
    let why = "only the window that holds the text closes the app";
    Err(EngineError::Invalid(why.into()).to_api())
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

    if let Some(window) = app.get_webview_window("main") {
        bring_forward(&window).map_err(failed)?;
    }
    app.emit_to(
        "main",
        "open-place",
        serde_json::json!({ "workId": work_id, "kind": kind, "id": id }),
    )
    .map_err(failed)
}

/// Brings the main window to the front: the Settings window asked it to do something the author wants to see there.
#[tauri::command]
fn show_main_window(app: tauri::AppHandle) -> Reply<()> {
    use tauri::Manager;

    match app.get_webview_window("main") {
        Some(window) => bring_forward(&window).map_err(failed),
        None => Ok(()),
    }
}

#[tauri::command]
fn set_focus_chrome<R: tauri::Runtime>(
    window: tauri::WebviewWindow<R>,
    focused: bool,
) -> Reply<()> {
    shell::set_focus_chrome(&window, focused).map_err(failed)
}

/// Keeps this window's zoom while the author holds the slider of the size in it, or lets it follow her size again.
#[tauri::command]
fn hold_window_zoom<R: tauri::Runtime>(window: tauri::WebviewWindow<R>, held: bool) {
    crate::zoom::hold(&window, held);
}

/// Opens the Settings window beside the main one, or brings it to the front when it is open.
#[tauri::command]
fn open_settings(app: AppHandle) -> Reply<()> {
    crate::settings_window::open(&app).map_err(failed)
}

/// Writes in the record what a screen noticed: a command that failed or was slow, or an error.
#[tauri::command]
fn note_trouble(trouble: ScreenTrouble) {
    vivarium_engine::note_from_screen(&trouble);
}

/// Debug builds only: what the menu «Ayuda» offers, and, when `choose` says so, its one entry chosen.
#[cfg(debug_assertions)]
#[tauri::command]
fn debug_help_menu(app: AppHandle, choose: bool) -> Reply<Vec<String>> {
    if choose {
        crate::menu::choose(&app, crate::menu::RECORD);
    }
    Ok(crate::menu::help(&app))
}

/// Debug builds only: switches every window of the app to the appearance named, as macOS does to
/// them when the system changes, so a check can watch the app follow the system. The installed app
/// has no such command: it takes the appearance from the system and from Settings.
#[cfg(debug_assertions)]
#[tauri::command]
fn debug_appearance(app: AppHandle, appearance: String) -> Reply<()> {
    use tauri::Manager;

    let Some(theme) = shell::debug_theme(&appearance) else {
        return Err(vivarium_engine::ApiError {
            code: vivarium_engine::ErrorCode::Invalid,
            detail: Some(format!("unknown appearance {appearance}")),
        });
    };
    for window in app.webview_windows().values() {
        window.set_theme(Some(theme)).map_err(failed)?;
    }
    Ok(())
}

/// Debug builds only: where the standard window buttons of every window are, in points from the top left of
/// the window's content, so a check can compare them with the title bar's drawn line. The installed app has
/// no such command.
#[cfg(debug_assertions)]
#[tauri::command]
async fn debug_window_controls(
    app: AppHandle,
) -> Reply<std::collections::BTreeMap<String, crate::window_controls::Controls>> {
    use tauri::Manager;

    let (sender, receiver) = std::sync::mpsc::channel();
    for (label, window) in app.webview_windows() {
        let sender = sender.clone();
        let target = window.as_ref().window();
        window
            .run_on_main_thread(move || {
                let _ = sender.send((label, crate::window_controls::measure(&target)));
            })
            .map_err(failed)?;
    }
    drop(sender);
    Ok(receiver
        .into_iter()
        .filter_map(|(label, controls)| controls.map(|controls| (label, controls)))
        .collect())
}

/// Opens a page of System Settings.
#[tauri::command]
async fn open_system_settings(pane: SystemPane) -> Reply<()> {
    off_thread(move || finder::settings(pane)).await
}

/// What moment it is for the app, in seconds since 1970: the system's, or the one the debug build
/// was told to read.
#[tauri::command]
fn clock_now() -> u32 {
    clock::now()
}

/// The UI has saved what the author typed, or had nothing to save. What was saved and is in no
/// version yet goes into one, and then the app may close.
#[tauri::command]
async fn confirm_close(
    app: AppHandle,
    window: WebviewWindow,
    engine: State<'_, Engine>,
) -> Reply<()> {
    from_the_main_window(&window)?;
    let shut = blocking(&engine, |engine| {
        engine.shutdown();
        Ok(())
    });
    // Her text is in its files: whatever went wrong after that does not keep the app open.
    if shut.await.is_err() {
        crate::record::gave_up("app", "engine-not-shut-down");
    }
    closing::answer(&app, true);
    Ok(())
}

/// The app stays open: something could not be saved, or a form is half filled in.
#[tauri::command]
fn keep_open(app: AppHandle, window: WebviewWindow) -> Reply<()> {
    from_the_main_window(&window)?;
    closing::answer(&app, false);
    Ok(())
}

/// Tells the macOS menu which of its actions the screen can do now (the rest are unavailable), and the words of the items that
/// name a level of the open work.
#[tauri::command]
fn set_menu_state(app: AppHandle, enabled: Vec<String>, words: HashMap<String, String>) {
    crate::menu::enable(&app, &enabled, &words);
}

/// The items of the macOS menu with whether each is available now, for a check to read.
#[cfg(debug_assertions)]
#[tauri::command]
fn debug_menu_state(app: AppHandle) -> Vec<(String, bool)> {
    crate::menu::state(&app)
}
