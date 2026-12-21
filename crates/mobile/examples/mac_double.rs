//! A Mac for the phone's journeys on the simulator: the engine's hub with an engine behind it, as the hub's tests make one, on a copy
//! of an invented fixture space (never an author's folder). Its pairing window opens at once, the pairing is confirmed by itself, and
//! its agent is whatever `claude` the login shell names: the journeys point it at the repo's fake Claude Code, so no model runs.
//!
//! `mac_double <space-copy> <hub-folder> <payload-file> <stop-file>` writes the pairing code into the payload file and serves until
//! the stop file appears.

use std::path::Path;
use std::process::ExitCode;
use std::sync::Arc;
use std::time::{Duration, SystemTime};

use vivarium_engine::{Agents, Engine, Hub, HubConfig, PairingPayload};

fn hub(space: &Path, folder: &Path) -> Result<(Engine, Hub), Box<dyn std::error::Error>> {
    let (events, inbox) = std::sync::mpsc::channel();
    // The app reads the engine's events; nobody here does, so they are let go.
    std::thread::spawn(move || for _ in inbox {});
    let engine = Engine::start(events, || "2026-12-15T09:41:00Z".to_owned())?;
    engine.open_space(space);
    let hub = Hub::open(HubConfig {
        folder: folder.to_path_buf(),
        name: "Mac de prueba".to_owned(),
        agents: Arc::new(|| Agents {
            claude: true,
            codex: false,
        }),
        clock: Arc::new(SystemTime::now),
        on_change: Arc::new(|| {}),
        sync: Some(Arc::new(engine.clone())),
    })?;
    Ok((engine, hub))
}

/// The pairing code. The simulator reaches the Mac at the addresses the hub announces on the local network, as a phone does; the
/// phone remembers only those, so the loopback address is given only to a Mac that has none.
fn code(hub: &Hub) -> Result<String, Box<dyn std::error::Error>> {
    let offer = hub.view().offer.ok_or("no pairing window")?;
    let mut payload: PairingPayload = serde_json::from_str(&offer.payload)?;
    if payload.addresses.is_empty() {
        payload.addresses = vec!["127.0.0.1".to_owned()];
    }
    payload.tailscale = Vec::new();
    Ok(payload.encode()?)
}

fn run(args: &[String]) -> Result<(), Box<dyn std::error::Error>> {
    let [space, folder, payload, stop] = args else {
        return Err(
            "usage: mac_double <space-copy> <hub-folder> <payload-file> <stop-file>".into(),
        );
    };
    let (_engine, hub) = hub(Path::new(space), Path::new(folder))?;
    hub.open_pairing()?;
    std::fs::write(payload, code(&hub)?)?;
    println!("listening on {}", hub.port().unwrap_or(0));
    while !Path::new(stop).exists() {
        if let Some(asked) = hub.view().confirm {
            println!("pairing {} with {}", asked.name, asked.code);
            hub.confirm_pairing();
        }
        std::thread::sleep(Duration::from_millis(200));
    }
    Ok(())
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}
