//! Vivarium's Tauri wiring: starts the engine, hands it the folder the app was launched on, forwards
//! its events to the window and exposes its capabilities as commands. No product logic lives here.

mod author_folder;
mod clipboard;
mod clock;
mod closing;
mod commands;
#[cfg(debug_assertions)]
mod debug_window;
mod dictation;
mod dictionary;
mod events;
mod hub;
mod mac;
mod media;
mod menu;
mod navigation;
mod only_copy;
mod pdf;
mod record;
mod settings_window;
mod shell;
mod speech;
mod window_controls;
mod zoom;

use std::sync::mpsc;

use tauri::Manager;
use vivarium_engine::{Engine, EngineEvent, Services};

fn main() {
    if !only_copy::is_only() {
        eprintln!("Vivarium is open already.");
        return;
    }
    record::open();
    if let Err(error) = run() {
        record::start_failed(&error.to_string());
        eprintln!("Vivarium could not start: {error}");
        std::process::exit(1);
    }
}

/// The services that keep their state in the app's own data folder: local dictation, and the hub the iPhone and iPad pair with. A hub that
/// cannot open takes nothing else with it: Conexiones shows the error, each command tries to open it again, and she writes as always.
fn manage_services(app: &mut tauri::App) -> tauri::Result<()> {
    let data = app.path().app_data_dir()?;
    app.manage(dictation::Dictation::new(&data));
    if hub::opened(app.handle()).is_err() {
        record::gave_up("device", "hub-not-opened");
    }
    Ok(())
}

/// What the app prepares before its window is used.
fn set_up(
    app: &mut tauri::App,
    inbox: mpsc::Receiver<EngineEvent>,
) -> Result<(), Box<dyn std::error::Error>> {
    author_folder::restore(app.handle())?;
    hand_services(app.handle());
    app.state::<Engine>().start_cloud()?;
    // The fixed layer of a run waits in the app's cache, not in a shared temporary folder.
    app.state::<Engine>()
        .set_cache_dir(&app.path().app_cache_dir()?);
    events::forward(app.handle().clone(), inbox);
    manage_services(app)?;
    let window = app
        .get_webview_window("main")
        .ok_or("the main window does not exist")?;
    zoom::start(app.handle());
    shell::prepare(&window)?;
    closing::hold_quits(app.handle());
    menu::install(app.handle())?;
    Ok(())
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let (events, inbox) = mpsc::channel();
    let engine = Engine::start(events, clock::iso_now)?;
    let builder = media::register(tauri::Builder::default())
        .plugin(navigation::guard())
        .manage(engine)
        .manage(closing::Closing::default())
        .manage(hub::Opened::default())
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
    app.run(|_, event| closing::on_run_event(&event));
    Ok(())
}

/// Hands the engine what the Mac does for it: the Keychain, the Trash and the spelling checker.
fn hand_services(app: &tauri::AppHandle) {
    let engine = app.state::<Engine>();
    let handle = app.clone();
    engine.hand_services(Services {
        keys: Some(mac::cloud_keys::keys(&engine)),
        trash: Some(Box::new(mac::trash::send)),
        speller: Some(Box::new(move |context, paragraphs| {
            mac::spelling::check(&handle, context, paragraphs)
        })),
        zone: Some(clock::offset_at),
    });
}
