//! The window around the UI: it takes focus when it opens, and in debug builds it may open in an
//! appearance the Mac is not using, so the design checks can look at both.

use tauri::WebviewWindow;

/// Takes focus at start, so the web view is never treated as hidden while it is being driven.
pub(crate) fn prepare(window: &WebviewWindow) -> tauri::Result<()> {
    #[cfg(debug_assertions)]
    debug_appearance(window)?;
    window.set_focus()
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
