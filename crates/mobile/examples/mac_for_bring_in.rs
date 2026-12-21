//! The Mac's half of the bring-in screenshots on the simulator: the engine and its hub on a throwaway author space the caller
//! made from the invented fixture "legacy-tidewater-space" (never an author's folder), with the repo's fake Claude Code on the
//! PATH the caller gives it. It writes the pairing code as the Mac shows it (its own addresses, which the simulator reaches; the
//! phone sets loopback aside), says yes to the phone that presents it, and does what a command file in `<commands>` asks, as the author would: `propose` (the AI's
//! proposal, as the phone's button asks it), `accept` (every group accepted and every file that cannot be read archived),
//! `apply` and `stop`. Each command leaves `<command>-done` when it ends.
//!
//! `cargo run -p vivarium-mobile --example mac_for_bring_in -- <space> <hub-folder> <commands>`
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, SystemTime};

use vivarium_engine::{Agents, Engine, FileDecision, GroupDecision, Hub, HubConfig};

const FOLDER: &str = "tidewater";

fn now() -> String {
    "2026-12-15T09:41:00+01:00".to_owned()
}

/// The pairing code, as the Mac's QR code would hold it, for the script to hand the phone.
fn write_code(hub: &Hub, commands: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let offer = hub.view().offer.ok_or("no pairing window")?;
    std::fs::write(commands.join("payload.txt"), offer.payload)?;
    Ok(())
}

/// Every group accepted and every file that cannot be read archived, as she would decide them on the phone.
fn accept(engine: &Engine) -> Result<(), Box<dyn std::error::Error>> {
    let view = engine.migration(FOLDER)?;
    for file in &view.unreadable {
        engine.decide_migration_file(FOLDER, &file.path, Some(FileDecision::Archive))?;
    }
    for group in &view.groups {
        engine.decide_migration_group(FOLDER, group.kind, GroupDecision::Accepted)?;
    }
    Ok(())
}

/// What a command does; its failure is said and the harness goes on.
fn run(engine: &Engine, name: &str) -> Result<String, String> {
    match name {
        "propose" => engine
            .run_migration_proposal(FOLDER)
            .map(|stage| format!("{stage:?}"))
            .map_err(|error| error.to_string()),
        "accept" => accept(engine)
            .map(|()| "accepted".to_owned())
            .map_err(|error| error.to_string()),
        "apply" => engine
            .apply_migration(FOLDER)
            .map(|problem| format!("{problem:?}"))
            .map_err(|error| error.to_string()),
        _ => Ok(String::new()),
    }
}

/// Runs a command whose file is there, and leaves its mark when it ends.
fn command(engine: &Engine, commands: &Path, name: &str) -> std::io::Result<()> {
    let asked = commands.join(name);
    if !asked.exists() {
        return Ok(());
    }
    std::fs::remove_file(&asked)?;
    let outcome = run(engine, name);
    println!("{name}: {outcome:?}");
    std::fs::write(
        commands.join(format!("{name}-done")),
        format!("{outcome:?}"),
    )
}

fn serve(hub: &Hub, engine: &Engine, commands: &Path) -> Result<(), Box<dyn std::error::Error>> {
    while !commands.join("stop").exists() {
        if hub.view().confirm.is_some() {
            hub.confirm_pairing();
            println!("paired");
        }
        for name in ["propose", "accept", "apply"] {
            command(engine, commands, name)?;
        }
        std::thread::sleep(Duration::from_millis(200));
    }
    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let space = PathBuf::from(args.next().ok_or("a space folder")?);
    let hub_folder = PathBuf::from(args.next().ok_or("a hub folder")?);
    let commands = PathBuf::from(args.next().ok_or("a commands folder")?);
    let (events, _events) = std::sync::mpsc::channel();
    let engine = Engine::start(events, now)?;
    engine.open_space(&space);
    let home = std::env::var("HOME")?;
    engine.set_cache_dir(&Path::new(&home).join("Library/Caches/vivarium-mobile-bring-in-shots"));
    let hub = Hub::open(HubConfig {
        folder: hub_folder.join("hub"),
        name: "Mac de prueba".to_owned(),
        agents: Arc::new(|| Agents {
            claude: true,
            codex: false,
        }),
        clock: Arc::new(SystemTime::now),
        on_change: Arc::new(|| {}),
        sync: Some(Arc::new(engine.clone())),
    })?;
    hub.open_pairing()?;
    write_code(&hub, &commands)?;
    println!("listening on {:?}", hub.port());
    serve(&hub, &engine, &commands)
}
