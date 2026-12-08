//! Vivarium's Tauri wiring: starts the engine, hands it the folder the app was launched on, forwards
//! its events to the window and exposes its capabilities as commands. No product logic lives here.

mod commands;
mod shell;

use std::path::PathBuf;
use std::sync::mpsc;

use tauri::{Emitter, Manager};
use vivarium_engine::{Engine, EngineEvent};

const OUTSIDE_CHANGE_EVENT: &str = "branch-changed-outside";

fn main() {
    if let Err(error) = run() {
        eprintln!("Vivarium could not start: {error}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let (events, inbox) = mpsc::channel();
    let engine = Engine::start(events)?;
    if let Some(folder) = std::env::args_os().nth(1) {
        engine.open_space(&PathBuf::from(folder));
    }
    let builder = tauri::Builder::default().manage(engine);
    // The WebDriver server the whole checks drive the app with exists only in debug builds.
    #[cfg(debug_assertions)]
    let builder = builder.plugin(tauri_plugin_wdio_webdriver::init());
    builder
        .setup(move |app| {
            forward(app.handle().clone(), inbox);
            let window = app
                .get_webview_window("main")
                .ok_or("the main window does not exist")?;
            shell::prepare(&window)?;
            Ok(())
        })
        .invoke_handler(commands::handler())
        .run(tauri::generate_context!())?;
    Ok(())
}

/// Hands each engine event to the window as a Tauri event.
fn forward(handle: tauri::AppHandle, inbox: mpsc::Receiver<EngineEvent>) {
    std::thread::spawn(move || {
        for event in inbox {
            let EngineEvent::BranchChangedOutside(change) = event;
            let _ = handle.emit(OUTSIDE_CHANGE_EVENT, change);
        }
    });
}
