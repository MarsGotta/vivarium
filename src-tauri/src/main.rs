//! Vivarium's Tauri wiring: starts the engine, hands it the folder the app was launched on, forwards
//! its events to the window and exposes its capabilities as commands. No product logic lives here.

mod clipboard;
mod clock;
mod commands;
#[cfg(debug_assertions)]
mod debug_window;
mod settings_window;
mod shell;
mod speech;
mod spelling;

use std::path::PathBuf;
use std::sync::mpsc;

use tauri::{Emitter, Manager};
use vivarium_engine::{Engine, EngineEvent};

const OUTSIDE_CHANGE_EVENT: &str = "branch-changed-outside";
const REVIEW_PROGRESS_EVENT: &str = "review-progress";
const COMMENT_CREATED_EVENT: &str = "comment-created";
const VERSIONS_CHANGED_EVENT: &str = "versions-changed";
const APPEARANCE_CHANGED_EVENT: &str = "appearance-changed";

fn main() {
    if let Err(error) = run() {
        eprintln!("Vivarium could not start: {error}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let (events, inbox) = mpsc::channel();
    let engine = Engine::start(events, clock::iso_now)?;
    // The space is the folder given at launch; without one the library is empty.
    if let Some(folder) = std::env::args_os().nth(1) {
        engine.open_space(&PathBuf::from(folder));
    }
    let builder = tauri::Builder::default()
        .manage(engine)
        .manage(shell::Closing::default());
    // The WebDriver server the whole checks drive the debug build with: neither the crate nor this
    // line is part of a release build.
    #[cfg(all(debug_assertions, feature = "e2e-webdriver"))]
    let builder = builder.plugin(tauri_plugin_wdio_webdriver::init());
    // Debug builds only: the checks may open the window where no screen shows it.
    #[cfg(debug_assertions)]
    let builder = clock::webview(debug_window::builder(builder));
    #[cfg_attr(not(debug_assertions), allow(unused_mut))]
    let mut context = tauri::generate_context!();
    #[cfg(debug_assertions)]
    debug_window::context(&mut context);
    #[cfg_attr(not(debug_assertions), allow(unused_mut))]
    let mut app = builder
        .setup(move |app| {
            forward(app.handle().clone(), inbox);
            let window = app
                .get_webview_window("main")
                .ok_or("the main window does not exist")?;
            shell::prepare(&window)?;
            Ok(())
        })
        .on_window_event(shell::on_window_event)
        .invoke_handler(commands::HANDLER)
        .build(context)?;
    // Debug builds only: the accessory policy is set on the runtime before it runs. Tao applies the
    // activation policy as the app finishes launching, before the setup hook runs, so a policy set in
    // setup would leave the app registered as a regular app — in the Dock and the app switcher — for a
    // moment. Set here, it launches as an accessory from the start.
    #[cfg(debug_assertions)]
    debug_window::app(&mut app);
    app.run(|app, event| shell::on_run_event(app, &event));
    Ok(())
}

/// Hands each engine event to the window as a Tauri event.
fn forward(handle: tauri::AppHandle, inbox: mpsc::Receiver<EngineEvent>) {
    std::thread::spawn(move || {
        inbox.into_iter().for_each(|event| match event {
            EngineEvent::BranchChangedOutside(change) => {
                let _ = handle.emit(OUTSIDE_CHANGE_EVENT, change);
            }
            EngineEvent::Speech(event) => {
                let _ = handle.emit("speech-phase", event);
            }
            EngineEvent::CommentCreated(created) => {
                let _ = handle.emit(COMMENT_CREATED_EVENT, created);
            }
            EngineEvent::MentionRulesChanged(work) => {
                let _ = handle.emit("mention-rules-changed", work);
            }
            EngineEvent::GraphChanged(work) => {
                let _ = handle.emit("graph-changed", work);
            }
            EngineEvent::ReviewProgress(progress) => {
                let _ = handle.emit(REVIEW_PROGRESS_EVENT, progress);
            }
            EngineEvent::ChatUpdated(update) => {
                let _ = handle.emit("chat-updated", update);
            }
            EngineEvent::VersionsChanged => {
                let _ = handle.emit(VERSIONS_CHANGED_EVENT, ());
            }
            EngineEvent::AppearanceChanged(appearance) => {
                let _ = handle.emit(APPEARANCE_CHANGED_EVENT, appearance);
            }
            EngineEvent::SpellingSettingsChanged => {
                let _ = handle.emit("spelling-settings-changed", ());
            }
        });
    });
}
