//! The Settings window: the library opens it beside the main window, and it closes on its own.
//!
//! The window is made here, as `tauri.conf.json` makes the main one: the same size, the same
//! decorations and the same place for the window controls, so the author gets the window the design
//! draws. Its page is the app's own page, which shows the settings screen when its address says so.

use tauri::{
    AppHandle, LogicalPosition, Manager, Position, TitleBarStyle, WebviewUrl, WebviewWindowBuilder,
};

/// The label of the Settings window.
pub(crate) const LABEL: &str = "settings";

/// The page of the Settings window: the app's own page, told which screen to show.
const PAGE: &str = "index.html?settings";

/// Opens the Settings window, or brings it to the front when it is already open.
pub(crate) fn open(app: &AppHandle) -> Result<(), String> {
    if let Some(window) = app.get_webview_window(LABEL) {
        #[cfg(debug_assertions)]
        if crate::debug_window::offscreen() {
            return Ok(());
        }
        return window.set_focus().map_err(|error| error.to_string());
    }
    let builder = WebviewWindowBuilder::new(app, LABEL, WebviewUrl::App(PAGE.into()))
        .title("Vivarium")
        .inner_size(1440.0, 900.0)
        .min_inner_size(960.0, 600.0)
        .title_bar_style(TitleBarStyle::Overlay)
        .hidden_title(true)
        .traffic_light_position(Position::Logical(LogicalPosition::new(18.0, 19.0)));
    #[cfg(debug_assertions)]
    let builder = crate::debug_window::secondary_window(builder);
    #[cfg(not(debug_assertions))]
    let builder = builder.center();
    let window = builder.build().map_err(|error| error.to_string())?;
    crate::shell::prepare(&window).map_err(|error| error.to_string())
}
