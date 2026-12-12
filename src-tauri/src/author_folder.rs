use std::path::PathBuf;

use tauri::{AppHandle, Manager};
use vivarium_engine::Engine;

pub(crate) fn restore(app: &AppHandle) -> tauri::Result<()> {
    let path = settings_path(app)?;
    let folder = std::env::args_os().nth(1).map(PathBuf::from);
    app.state::<Engine>().restore_space(path, folder.as_deref());
    Ok(())
}

fn settings_path(app: &AppHandle) -> tauri::Result<PathBuf> {
    #[cfg(debug_assertions)]
    if let Some(path) = std::env::var_os("VIVARIUM_DEBUG_SPACE_SETTINGS") {
        return Ok(path.into());
    }
    Ok(app.path().app_config_dir()?.join("author-space.json"))
}

pub(crate) async fn pick(app: &AppHandle) -> tauri::Result<Option<String>> {
    pick_with(app, "VIVARIUM_DEBUG_PICK_FOLDER", false).await
}

/// Asks for a folder with the system's panel; a debug build answers with the folder `debug_variable`
/// names instead. `create` lets the author make a new folder in the panel.
pub(crate) async fn pick_with(
    app: &AppHandle,
    debug_variable: &'static str,
    create: bool,
) -> tauri::Result<Option<String>> {
    #[cfg(debug_assertions)]
    if let Ok(path) = std::env::var(debug_variable) {
        return Ok(Some(path));
    }
    #[cfg(not(debug_assertions))]
    let _ = debug_variable;
    let (send, receive) = tauri::async_runtime::channel(1);
    app.run_on_main_thread(move || {
        let _ = send.try_send(open_panel(create));
    })?;
    let mut receive = receive;
    Ok(receive.recv().await.flatten())
}

#[cfg(target_os = "macos")]
fn open_panel(create: bool) -> Option<String> {
    use objc2::MainThreadMarker;
    use objc2_app_kit::{NSModalResponseOK, NSOpenPanel};

    let panel = NSOpenPanel::openPanel(MainThreadMarker::new()?);
    panel.setCanChooseDirectories(true);
    panel.setCanChooseFiles(false);
    panel.setCanCreateDirectories(create);
    if panel.runModal() == NSModalResponseOK {
        return panel.URL()?.path().map(|path| path.to_string());
    }
    None
}

#[cfg(not(target_os = "macos"))]
fn open_panel(_create: bool) -> Option<String> {
    None
}
