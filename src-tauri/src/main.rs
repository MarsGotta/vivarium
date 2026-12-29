//! Vivarium's Tauri wiring: starts the engine, hands it the folder the app was launched on, forwards
//! its events to the window and exposes its capabilities as commands. No product logic lives here.

mod author_folder;
mod clipboard;
mod clock;
mod cloud_keys;
mod commands;
#[cfg(debug_assertions)]
mod debug_window;
mod dictation;
mod dictionary;
mod finder;
mod hub;
mod media;
mod menu;
mod navigation;
mod pdf;
mod record;
mod settings_window;
mod shell;
mod speech;
mod spelling;
mod trash;
mod window_controls;
mod zoom;

use std::sync::mpsc;

use tauri::{Emitter, Manager};
use vivarium_engine::{Engine, EngineEvent};

const OUTSIDE_CHANGE_EVENT: &str = "branch-changed-outside";
const REVIEW_PROGRESS_EVENT: &str = "review-progress";
const COMMENT_CREATED_EVENT: &str = "comment-created";
const VERSIONS_CHANGED_EVENT: &str = "versions-changed";
const APPEARANCE_CHANGED_EVENT: &str = "appearance-changed";

fn main() {
    record::open();
    if let Err(error) = run() {
        record::start_failed(&error.to_string());
        eprintln!("Vivarium could not start: {error}");
        std::process::exit(1);
    }
}

/// The services that keep their state in the app's own data folder: local dictation, and the hub the iPhone and iPad pair with.
fn manage_services(app: &mut tauri::App) -> Result<(), Box<dyn std::error::Error>> {
    let data = app.path().app_data_dir()?;
    app.manage(dictation::Dictation::new(&data));
    let hub = hub::open(app.handle(), &data, &app.state::<Engine>())?;
    app.manage(hub);
    Ok(())
}

/// What the app prepares before its window is used.
fn set_up(
    app: &mut tauri::App,
    inbox: mpsc::Receiver<EngineEvent>,
) -> Result<(), Box<dyn std::error::Error>> {
    author_folder::restore(app.handle())?;
    start_cloud(app.handle())?;
    // The fixed layer of a run waits in the app's cache, not in a shared temporary folder.
    app.state::<Engine>()
        .set_cache_dir(&app.path().app_cache_dir()?);
    hand_speller(app.handle());
    hand_trash(app.handle());
    forward(app.handle().clone(), inbox);
    manage_services(app)?;
    let window = app
        .get_webview_window("main")
        .ok_or("the main window does not exist")?;
    zoom::start(app.handle());
    shell::prepare(&window)?;
    menu::install(app.handle())?;
    Ok(())
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let (events, inbox) = mpsc::channel();
    let engine = Engine::start(events, clock::iso_now)?;
    let builder = media::register(tauri::Builder::default())
        .plugin(navigation::guard())
        .manage(engine)
        .manage(shell::Closing::default())
        .manage(zoom::Zoom::default());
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
            set_up(app, inbox).inspect_err(|error| record::start_failed(&error.to_string()))
        })
        .on_window_event(shell::on_window_event)
        .invoke_handler(commands::handler())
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

/// Hands the engine the Keychain and starts the turns with the copy in the cloud.
fn start_cloud(app: &tauri::AppHandle) -> std::io::Result<()> {
    let engine = app.state::<Engine>();
    cloud_keys::hand(&engine);
    engine.start_cloud()
}

/// Hands the engine the Mac's Trash, for a paired phone that asks to eliminate a tree.
fn hand_trash(app: &tauri::AppHandle) {
    app.state::<Engine>().set_trash(Box::new(trash::send));
}

/// Lets the engine ask the system's spelling checker by itself.
fn hand_speller(app: &tauri::AppHandle) {
    let handle = app.clone();
    app.state::<Engine>()
        .set_speller(Box::new(move |context, paragraphs| {
            spelling::check(&handle, context, paragraphs)
        }));
}

/// Hands each engine event to the window as a Tauri event.
fn forward(handle: tauri::AppHandle, inbox: mpsc::Receiver<EngineEvent>) {
    std::thread::spawn(move || {
        inbox.into_iter().for_each(|event| match event {
            EngineEvent::BranchChangedOutside(change) => {
                let _ = handle.emit(OUTSIDE_CHANGE_EVENT, change);
            }
            EngineEvent::OutsideFiles(notice) => {
                let _ = handle.emit("outside-files", notice);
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
            event @ (EngineEvent::ChatUpdated(_)
            | EngineEvent::DraftUpdated(_)
            | EngineEvent::TrayChanged(_)
            | EngineEvent::TrayOffered(_)) => {
                editorial(&handle, event);
            }
            EngineEvent::MigrationChanged(folder) => {
                let _ = handle.emit("migration-changed", folder);
            }

            other => forward_settings(&handle, other),
        });
    });
}

fn editorial(handle: &tauri::AppHandle, event: EngineEvent) {
    match event {
        EngineEvent::ChatUpdated(update) => {
            let _ = handle.emit("chat-updated", update);
        }
        EngineEvent::DraftUpdated(update) => {
            let _ = handle.emit("draft-updated", update);
        }
        EngineEvent::TrayChanged(work) => {
            let _ = handle.emit("tray-changed", work);
        }
        EngineEvent::TrayOffered(offer) => {
            let _ = handle.emit("tray-offered", offer);
        }
        _ => {}
    }
}

/// The events of the copy in the cloud.
fn forward_cloud(handle: &tauri::AppHandle, event: EngineEvent) {
    match event {
        EngineEvent::CloudChanged => {
            let _ = handle.emit("cloud-changed", ());
        }
        EngineEvent::GithubSignIn(state) => {
            let _ = handle.emit("github-sign-in", state);
        }
        EngineEvent::CloudArrived { device, paths } => {
            let _ = handle.emit("cloud-arrived", (device, paths));
        }
        _ => {}
    }
}

/// The events about the author's settings and saved versions.
fn forward_settings(handle: &tauri::AppHandle, event: EngineEvent) {
    match event {
        EngineEvent::VersionsChanged => {
            let _ = handle.emit(VERSIONS_CHANGED_EVENT, ());
        }
        event @ (EngineEvent::CloudChanged
        | EngineEvent::GithubSignIn(_)
        | EngineEvent::CloudArrived { .. }) => forward_cloud(handle, event),
        EngineEvent::AppearanceChanged(appearance) => {
            let _ = handle.emit(APPEARANCE_CHANGED_EVENT, appearance);
        }
        EngineEvent::TextChanged(text) => {
            let _ = handle.emit("text-changed", text);
            zoom::follow(handle, text.size);
        }
        EngineEvent::SpaceChanged => {
            let _ = handle.emit("space-changed", ());
        }
        EngineEvent::ClaudeStandsIn => {
            let _ = handle.emit("claude-stands-in", ());
        }
        EngineEvent::AgentHeard => {
            let _ = handle.emit("agent-heard", ());
        }
        EngineEvent::SpellingSettingsChanged => {
            let _ = handle.emit("spelling-settings-changed", ());
        }
        event @ (EngineEvent::DictationModel(_)
        | EngineEvent::Dictation(_)
        | EngineEvent::DictationSettingsChanged(_)) => {
            dictation::forward(handle, event);
        }
        _ => {}
    }
}
