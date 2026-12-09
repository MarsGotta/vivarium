//! The window around the UI: it takes focus when it opens, it does not close until the UI has saved
//! what the author typed, it asks the Mac for a folder, and in debug builds it may open in an
//! appearance the Mac is not using, so the design checks can look at both.

use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};

use tauri::{AppHandle, Emitter, Manager, RunEvent, WebviewWindow, Window, WindowEvent};

/// The event that asks the UI to save what is unsaved and then say that the app may close.
pub(crate) const CLOSE_REQUESTED: &str = "close-requested";

/// Whether the UI has said that the app may close: it has saved, or there was nothing to save.
#[derive(Default)]
pub(crate) struct Closing(AtomicBool);

impl Closing {
    pub(crate) fn allow(&self) {
        self.0.store(true, Ordering::SeqCst);
    }

    fn allowed(&self) -> bool {
        self.0.load(Ordering::SeqCst)
    }
}

/// Takes focus at start, so the web view is never treated as hidden while it is being driven.
pub(crate) fn prepare(window: &WebviewWindow) -> tauri::Result<()> {
    #[cfg(debug_assertions)]
    debug_appearance(window)?;
    window.set_focus()
}

/// Closing the window, with its red button or from the program that drives it, does not close it
/// yet: the text typed in the last two seconds is not in its file until the UI has saved it. The UI
/// answers with `confirm_close`, or leaves the window open when something could not be saved.
pub(crate) fn on_window_event(window: &Window, event: &WindowEvent) {
    if let WindowEvent::CloseRequested { api, .. } = event
        && !window.state::<Closing>().allowed()
    {
        api.prevent_close();
        let _ = window.emit(CLOSE_REQUESTED, ());
    }
}

/// Quitting the app, with Command-Q, is held the same way.
pub(crate) fn on_run_event(app: &AppHandle, event: &RunEvent) {
    if let RunEvent::ExitRequested {
        api, code: None, ..
    } = event
        && !app.state::<Closing>().allowed()
    {
        api.prevent_exit();
        let _ = app.emit(CLOSE_REQUESTED, ());
    }
}

/// Asks the Mac for a folder with its own chooser. Nothing when the author cancels.
///
/// The prompt travels as an argument of the script and is never part of it.
pub(crate) fn choose_folder(prompt: &str) -> Option<PathBuf> {
    let output = Command::new("osascript")
        .args([
            "-e",
            "on run argv",
            "-e",
            "POSIX path of (choose folder with prompt (item 1 of argv))",
            "-e",
            "end run",
            "--",
            prompt,
        ])
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let text = String::from_utf8(output.stdout).ok()?;
    let path = text.trim_end_matches('\n');
    (!path.is_empty()).then(|| PathBuf::from(path))
}

/// Debug builds only: `VIVARIUM_DEBUG_APPEARANCE=light|dark` opens the window in that appearance,
/// whatever macOS uses. The installed app has no such setting.
#[cfg(debug_assertions)]
fn debug_appearance(window: &WebviewWindow) -> tauri::Result<()> {
    let theme = match std::env::var("VIVARIUM_DEBUG_APPEARANCE").as_deref() {
        Ok("light") => Some(tauri::Theme::Light),
        Ok("dark") => Some(tauri::Theme::Dark),
        _ => return Ok(()),
    };
    window.set_theme(theme)
}
