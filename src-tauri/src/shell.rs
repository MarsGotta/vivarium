//! The window around the UI: it takes focus when it opens, and in debug builds it may open in an
//! appearance the Mac is not using, so the design checks can look at both, and in debug builds the
//! checks open it off screen, where it takes no focus (`debug_window`).

use tauri::{Manager, WebviewWindow, Window, WindowEvent};
use vivarium_engine::Engine;

/// The label of the window the app was configured with: the one that holds the author's text.
pub(crate) const MAIN_WINDOW: &str = "main";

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

/// Brings a window to the front. Giving it the focus is not enough: that does nothing with a window that is in the Dock.
pub(crate) fn bring_forward(window: &WebviewWindow) -> tauri::Result<()> {
    window.unminimize()?;
    // A build under check keeps its windows off the screen, and takes the focus from nobody.
    #[cfg(debug_assertions)]
    if crate::debug_window::offscreen() {
        return Ok(());
    }
    window.set_focus()
}

/// Dims the native traffic lights to match the focus layout.
pub(crate) fn set_focus_chrome<R: tauri::Runtime>(
    window: &WebviewWindow<R>,
    focused: bool,
) -> tauri::Result<()> {
    window.with_webview(move |webview| set_window_controls(webview.ns_window(), focused))?;
    Ok(())
}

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

/// Closing the main window waits for the UI (`closing`). Any other window of the app, such as Settings,
/// closes as any window does.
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
    if let WindowEvent::CloseRequested { api, .. } = event {
        crate::closing::hold(window, api);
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
