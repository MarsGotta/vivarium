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
    // A folder given at launch is the space; without one, the app opens the space the author chose
    // last time, or asks for one.
    let launched_on = std::env::args_os().nth(1).map(PathBuf::from);
    if let Some(folder) = &launched_on {
        engine.open_space(folder);
    }
    let builder = tauri::Builder::default()
        .manage(engine)
        .manage(shell::Closing::default());
    // The WebDriver server the whole checks drive the debug build with: neither the crate nor this
    // line is part of a release build.
    #[cfg(all(debug_assertions, feature = "e2e-webdriver"))]
    let builder = builder.plugin(tauri_plugin_wdio_webdriver::init());
    builder
        .setup(move |app| {
            if launched_on.is_none() {
                app.state::<Engine>()
                    .open_remembered_space(&app.path().app_config_dir()?);
            }
            forward(app.handle().clone(), inbox);
            let window = app
                .get_webview_window("main")
                .ok_or("the main window does not exist")?;
            shell::prepare(&window)?;
            Ok(())
        })
        .on_window_event(shell::on_window_event)
        .invoke_handler(commands::handler())
        .build(tauri::generate_context!())?
        .run(|app, event| shell::on_run_event(app, &event));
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
