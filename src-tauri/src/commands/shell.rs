//! The window and the system around the app.

use super::{Reply, blocking};
use crate::{finder, shell};
use tauri::{AppHandle, State};
use vivarium_engine::{
    ApiError, Engine, EngineError, ErrorCode, RevealTarget, ScreenTrouble, SystemPane,
};

area! {
    reveal_in_finder,
    open_in_default_app,
    open_system_settings,
    set_focus_chrome,
    hold_window_zoom,
    open_settings,
    open_work_id,
    note_trouble,
    #[cfg(debug_assertions)]
    debug_help_menu,
    #[cfg(debug_assertions)]
    debug_appearance,
    #[cfg(debug_assertions)]
    debug_window_controls,
}

#[tauri::command]
fn set_focus_chrome<R: tauri::Runtime>(
    window: tauri::WebviewWindow<R>,
    focused: bool,
) -> Reply<()> {
    shell::set_focus_chrome(&window, focused).map_err(|detail| ApiError {
        code: ErrorCode::Io,
        detail: Some(detail.to_string()),
    })
}

/// Keeps this window's zoom while the author holds the slider of the size in it, or lets it follow her size again.
#[tauri::command]
fn hold_window_zoom<R: tauri::Runtime>(window: tauri::WebviewWindow<R>, held: bool) {
    crate::zoom::hold(&window, held);
}

/// The work open in the main window, if one is, for the sections of Settings that are about one work.
#[tauri::command]
async fn open_work_id(engine: State<'_, Engine>) -> Reply<Option<String>> {
    blocking(&engine, |engine| Ok(engine.open_work_id())).await
}

/// Opens the Settings window beside the main one, or brings it to the front when it is open.
#[tauri::command]
fn open_settings(app: AppHandle) -> Reply<()> {
    crate::settings_window::open(&app).map_err(|detail| ApiError {
        code: ErrorCode::Io,
        detail: Some(detail),
    })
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
        return Err(ApiError {
            code: ErrorCode::Invalid,
            detail: Some(format!("unknown appearance {appearance}")),
        });
    };
    for window in app.webview_windows().values() {
        window.set_theme(Some(theme)).map_err(|error| ApiError {
            code: ErrorCode::Io,
            detail: Some(error.to_string()),
        })?;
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
            .map_err(|error| ApiError {
                code: ErrorCode::Io,
                detail: Some(error.to_string()),
            })?;
    }
    drop(sender);
    Ok(receiver
        .into_iter()
        .filter_map(|(label, controls)| controls.map(|controls| (label, controls)))
        .collect())
}

/// Shows a file or folder of the space in the Finder. The engine resolves the target to its path.
#[tauri::command]
async fn reveal_in_finder(engine: State<'_, Engine>, target: RevealTarget) -> Reply<()> {
    blocking(&engine, move |engine| {
        finder::reveal(&engine.reveal_path(&target)?)
    })
    .await
}

/// Opens a file of the space in the program the Mac assigns to it.
#[tauri::command]
async fn open_in_default_app(engine: State<'_, Engine>, target: RevealTarget) -> Reply<()> {
    openable(&target).map_err(|error| error.to_api())?;
    blocking(&engine, move |engine| {
        finder::open(&engine.reveal_path(&target)?)
    })
    .await
}

/// What was saved of a part sits in a folder a setting names: it is shown in the Finder, never opened.
fn openable(target: &RevealTarget) -> Result<(), EngineError> {
    match target {
        RevealTarget::Outputs { .. } => Err(EngineError::Invalid(
            "what was saved is only shown in the Finder".to_owned(),
        )),
        _ => Ok(()),
    }
}

/// Opens a page of System Settings.
#[tauri::command]
async fn open_system_settings(pane: SystemPane) -> Reply<()> {
    finder::settings(pane).map_err(|error| error.to_api())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_was_saved_is_never_opened_in_a_program() {
        let part = || "branches/part-2.md".to_owned();
        let saved = RevealTarget::Outputs {
            work_id: "tidewater".to_owned(),
            branch_id: part(),
        };
        assert!(matches!(openable(&saved), Err(EngineError::Invalid(_))));
        let branch = RevealTarget::Branch {
            work_id: "tidewater".to_owned(),
            branch_id: part(),
        };
        assert!(openable(&branch).is_ok());
    }
}
