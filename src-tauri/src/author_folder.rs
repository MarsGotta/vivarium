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
    #[cfg(debug_assertions)]
    if let Ok(path) = std::env::var("VIVARIUM_DEBUG_PICK_FOLDER") {
        return Ok(Some(path));
    }
    let (send, receive) = tauri::async_runtime::channel(1);
    app.run_on_main_thread(move || {
        let _ = send.try_send(open_panel());
    })?;
    let mut receive = receive;
    Ok(receive.recv().await.flatten())
}

#[cfg(target_os = "macos")]
fn open_panel() -> Option<String> {
    use objc2::MainThreadMarker;
    use objc2_app_kit::{NSModalResponseOK, NSOpenPanel};

    let panel = NSOpenPanel::openPanel(MainThreadMarker::new()?);
    panel.setCanChooseDirectories(true);
    panel.setCanChooseFiles(false);
    panel.setCanCreateDirectories(false);
    if panel.runModal() == NSModalResponseOK {
        return panel.URL()?.path().map(|path| path.to_string());
    }
    None
}

#[cfg(not(target_os = "macos"))]
fn open_panel() -> Option<String> {
    None
}
