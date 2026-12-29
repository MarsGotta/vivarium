//! The window around the UI: it takes focus when it opens, it does not close until the UI has saved
//! what the author typed, and in debug builds it may open in an appearance the Mac is not using, so
//! the design checks can look at both, and in debug builds the checks open it off screen, where it takes
//! no focus (`debug_window`).

use std::sync::atomic::{AtomicBool, Ordering};

use tauri::{AppHandle, Emitter, Manager, RunEvent, WebviewWindow, Window, WindowEvent};
use vivarium_engine::Engine;

/// The event that asks the UI to save what is unsaved and then say that the app may close.
pub(crate) const CLOSE_REQUESTED: &str = "close-requested";

/// The label of the window the app was configured with: the one that holds the author's text.
pub(crate) const MAIN_WINDOW: &str = "main";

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

/// Takes focus at start, so the web view is never treated as hidden while it is being driven. A debug
/// build the checks opened off screen takes none: the author's own app keeps it.
pub(crate) fn prepare(window: &WebviewWindow) -> tauri::Result<()> {
    crate::window_controls::keep_placed(&window.as_ref().window());
    #[cfg(debug_assertions)]
    {
        debug_appearance(window)?;
        if crate::debug_window::offscreen() {
            crate::debug_window::place_offscreen(window)?;
            return crate::debug_window::keep_visible(window);
        }
    }
    window.set_focus()
}

/// Dims the native traffic lights to match the focus layout.
pub(crate) fn set_focus_chrome<R: tauri::Runtime>(
    window: &WebviewWindow<R>,
    focused: bool,
) -> tauri::Result<()> {
    #[cfg(target_os = "macos")]
    window.with_webview(move |webview| set_window_controls(webview.ns_window(), focused))?;
    #[cfg(not(target_os = "macos"))]
    let _ = (window, focused);
    Ok(())
}

#[cfg(target_os = "macos")]
#[allow(unsafe_code)]
fn set_window_controls(window: *mut std::ffi::c_void, focused: bool) {
    use objc2::msg_send;
    use objc2::runtime::AnyObject;
    let alpha = if focused { 0.55_f64 } else { 1.0 };
    // SAFETY: with_webview supplies the live NSWindow on AppKit's main thread.
    unsafe {
        let window = window.cast::<AnyObject>();
        for index in 0_usize..3 {
            let button: *mut AnyObject = msg_send![window, standardWindowButton: index];
            let _: () = msg_send![button, setAlphaValue: alpha];
        }
    }
}

/// Closing the window, with its red button or from the program that drives it, does not close it
/// yet: the text typed in the last two seconds is not in its file until the UI has saved it. The UI
/// answers with `confirm_close`, or leaves the window open when something could not be saved. Any
/// other window of the app, such as Settings, closes as any window does.
pub(crate) fn on_window_event(window: &Window, event: &WindowEvent) {
    crate::zoom::on_window_event(window, event);
    crate::window_controls::on_event(window, event);
    if window.label() != MAIN_WINDOW {
        return;
    }
    // Coming back to the app brings what another device wrote meanwhile.
    if matches!(event, WindowEvent::Focused(true)) {
        window.state::<Engine>().cloud_come_back();
    }
    if let WindowEvent::CloseRequested { api, .. } = event
        && !window.state::<Closing>().allowed()
    {
        api.prevent_close();
        if window.emit(CLOSE_REQUESTED, ()).is_err() {
            crate::record::gave_up("app", "close-not-asked");
        }
    }
}

/// Quitting the app, with Command-Q, is held the same way.
pub(crate) fn on_run_event(app: &AppHandle, event: &RunEvent) {
    if matches!(event, RunEvent::Exit) {
        vivarium_engine::mark_closed();
    }
    if let RunEvent::ExitRequested {
        api, code: None, ..
    } = event
        && !app.state::<Closing>().allowed()
    {
        api.prevent_exit();
        if app.emit(CLOSE_REQUESTED, ()).is_err() {
            crate::record::gave_up("app", "close-not-asked");
        }
    }
}

/// Debug builds only: `VIVARIUM_DEBUG_APPEARANCE=light|dark` opens the window in that appearance,
/// whatever macOS uses. The installed app has no such setting.
#[cfg(debug_assertions)]
fn debug_appearance(window: &WebviewWindow) -> tauri::Result<()> {
    match std::env::var("VIVARIUM_DEBUG_APPEARANCE")
        .ok()
        .as_deref()
        .and_then(debug_theme)
    {
        Some(theme) => window.set_theme(Some(theme)),
        None => Ok(()),
    }
}

/// The appearance a debug build's setting names, or nothing when it names none.
#[cfg(debug_assertions)]
pub(crate) fn debug_theme(name: &str) -> Option<tauri::Theme> {
    match name {
        "light" => Some(tauri::Theme::Light),
        "dark" => Some(tauri::Theme::Dark),
        _ => None,
    }
}

/// The local calendar date used by the decision log.
pub(crate) fn decision_date() -> String {
    #[cfg(debug_assertions)]
    if let Some(now) = std::env::var("VIVARIUM_DEBUG_NOW")
        .ok()
        .and_then(|value| chrono::DateTime::parse_from_rfc3339(&value).ok())
    {
        return now.date_naive().to_string();
    }
    chrono::Local::now().date_naive().to_string()
}
