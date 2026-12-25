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
        let _ = send.try_send(open_panel(false, create));
    })?;
    let mut receive = receive;
    Ok(receive.recv().await.flatten())
}

/// Asks for a folder, new ones allowed, with the panel open on `start` when it is given; a debug build answers with the path
/// `debug_variable` holds instead.
pub(crate) async fn pick_from(
    app: &AppHandle,
    debug_variable: &'static str,
    start: Option<String>,
) -> tauri::Result<Option<String>> {
    #[cfg(debug_assertions)]
    if let Ok(path) = std::env::var(debug_variable) {
        return Ok(Some(path));
    }
    #[cfg(not(debug_assertions))]
    let _ = debug_variable;
    let (send, receive) = tauri::async_runtime::channel(1);
    app.run_on_main_thread(move || {
        let _ = send.try_send(folder_panel(start.as_deref()));
    })?;
    let mut receive = receive;
    Ok(receive.recv().await.flatten())
}

#[cfg(target_os = "macos")]
fn folder_panel(start: Option<&str>) -> Option<String> {
    use objc2::MainThreadMarker;
    use objc2_app_kit::{NSModalResponseOK, NSOpenPanel};
    use objc2_foundation::{NSString, NSURL};

    let panel = NSOpenPanel::openPanel(MainThreadMarker::new()?);
    panel.setCanChooseDirectories(true);
    panel.setCanChooseFiles(false);
    panel.setCanCreateDirectories(true);
    if let Some(start) = start {
        panel.setDirectoryURL(Some(&NSURL::fileURLWithPath_isDirectory(
            &NSString::from_str(start),
            true,
        )));
    }
    if panel.runModal() == NSModalResponseOK {
        return panel.URL()?.path().map(|path| path.to_string());
    }
    None
}

#[cfg(not(target_os = "macos"))]
fn folder_panel(_start: Option<&str>) -> Option<String> {
    None
}

/// Asks for a Markdown document with the system's panel; a debug build answers with the file
/// `debug_variable` names instead.
pub(crate) async fn pick_document(
    app: &AppHandle,
    debug_variable: &'static str,
) -> tauri::Result<Option<String>> {
    #[cfg(debug_assertions)]
    if let Ok(path) = std::env::var(debug_variable) {
        return Ok(Some(path));
    }
    #[cfg(not(debug_assertions))]
    let _ = debug_variable;
    let (send, receive) = tauri::async_runtime::channel(1);
    app.run_on_main_thread(move || {
        let _ = send.try_send(open_panel(true, false));
    })?;
    let mut receive = receive;
    Ok(receive.recv().await.flatten())
}

#[cfg(target_os = "macos")]
fn open_panel(file: bool, create: bool) -> Option<String> {
    use objc2::MainThreadMarker;
    use objc2_app_kit::{NSModalResponseOK, NSOpenPanel};

    let panel = NSOpenPanel::openPanel(MainThreadMarker::new()?);
    panel.setCanChooseDirectories(!file);
    panel.setCanChooseFiles(file);
    panel.setCanCreateDirectories(create);
    if panel.runModal() == NSModalResponseOK {
        return panel.URL()?.path().map(|path| path.to_string());
    }
    None
}

#[cfg(not(target_os = "macos"))]
fn open_panel(_file: bool, _create: bool) -> Option<String> {
    None
}

/// Asks where to save a file with the system's panel, which starts in `folder` with `name` filled in;
/// a debug build answers with the path `debug_variable` holds instead. The panel itself asks before it
/// replaces a file.
pub(crate) async fn pick_save(
    app: &AppHandle,
    debug_variable: &'static str,
    name: &'static str,
    folder: Option<String>,
) -> tauri::Result<Option<String>> {
    #[cfg(debug_assertions)]
    if let Ok(path) = std::env::var(debug_variable) {
        return Ok(Some(path));
    }
    #[cfg(not(debug_assertions))]
    let _ = debug_variable;
    let (send, receive) = tauri::async_runtime::channel(1);
    app.run_on_main_thread(move || {
        let _ = send.try_send(save_panel(name, folder.as_deref()));
    })?;
    let mut receive = receive;
    Ok(receive.recv().await.flatten())
}

#[cfg(target_os = "macos")]
fn save_panel(name: &str, folder: Option<&str>) -> Option<String> {
    use objc2::MainThreadMarker;
    use objc2_app_kit::{NSModalResponseOK, NSSavePanel};
    use objc2_foundation::{NSString, NSURL};

    let panel = NSSavePanel::savePanel(MainThreadMarker::new()?);
    panel.setNameFieldStringValue(&NSString::from_str(name));
    panel.setCanCreateDirectories(true);
    if let Some(folder) = folder {
        panel.setDirectoryURL(Some(&NSURL::fileURLWithPath(&NSString::from_str(folder))));
    }
    if panel.runModal() == NSModalResponseOK {
        return panel.URL()?.path().map(|path| path.to_string());
    }
    None
}

#[cfg(not(target_os = "macos"))]
fn save_panel(_name: &str, _folder: Option<&str>) -> Option<String> {
    None
}
