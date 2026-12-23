//! A Mac for the phone's journeys on the simulator: the engine's hub with an engine behind it, as the hub's tests make one, on a copy
//! of an invented fixture space (never an author's folder). Its pairing window opens at once, the pairing is confirmed by itself, and
//! its agent is whatever `claude` the login shell names: the journeys point it at the repo's fake Claude Code, so no model runs.
//!
//! `mac_double <space-copy> <hub-folder> <payload-file> <stop-file>` writes the pairing code into the payload file and serves until
//! the stop file appears. A journey can make the author act on the Mac as the desktop's review card does: an `act.json` beside the
//! stop file (`[{"work","part","id","kind":"resolve"|"reject"}]`) is carried out by the engine and renamed `act.done.json`, with
//! what each came to. An `open.txt` there names another space for the Mac to open, as the author does on the desktop.

use std::path::Path;
use std::process::ExitCode;
use std::sync::Arc;
use std::time::{Duration, SystemTime};

use vivarium_engine::{Agents, CommentAction, Engine, EngineError, Hub, HubConfig, PairingPayload};

/// One decision of the author's on a card of the Mac, as a journey asks it.
#[derive(serde::Deserialize)]
struct Act {
    work: String,
    part: String,
    id: String,
    kind: String,
}

/// The review's action for one act.
fn action_of(step: &Act) -> Result<CommentAction, Box<dyn std::error::Error>> {
    match step.kind.as_str() {
        "resolve" => Ok(CommentAction::Resolve {
            id: step.id.clone(),
        }),
        "reject" => Ok(CommentAction::Reject {
            id: step.id.clone(),
            proposal: None,
            reason: None,
        }),
        other => Err(format!("not an act: {other}").into()),
    }
}

/// Carries out one act with the engine's own review, as the desktop's card does. A card read while a sync wrote the part's records is
/// stale, as on the desktop: it is read again and the act taken once more.
fn act(engine: &Engine, step: &Act) -> Result<(), Box<dyn std::error::Error>> {
    for _ in 0..10 {
        let shown = engine.open_branch(&step.work, &step.part)?;
        let done = engine.comment_action(
            &step.work,
            &step.part,
            &shown.revision,
            action_of(step)?,
            "2026-12-15",
            "2026-12-15T10:00:00Z",
        );
        match done {
            Err(EngineError::StaleComment) => std::thread::sleep(Duration::from_millis(500)),
            other => return other.map(|_| ()).map_err(Into::into),
        }
    }
    Err("the card stayed stale".into())
}

/// Opens the space a journey named beside the stop file, if it named one.
fn opens(engine: &Engine, stop: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let named = stop.parent().ok_or("no folder")?.join("open.txt");
    let Ok(space) = std::fs::read_to_string(&named) else {
        return Ok(());
    };
    std::fs::remove_file(named)?;
    engine.open_space(Path::new(space.trim()));
    Ok(())
}

/// Carries out the acts a journey left beside the stop file, if any, and says what each came to.
fn acts(engine: &Engine, stop: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let folder = stop.parent().ok_or("no folder")?;
    let Ok(text) = std::fs::read_to_string(folder.join("act.json")) else {
        return Ok(());
    };
    std::fs::remove_file(folder.join("act.json"))?;
    let steps: Vec<Act> = serde_json::from_str(&text)?;
    let done: Vec<String> = steps
        .iter()
        .map(|step| match act(engine, step) {
            Ok(()) => format!("{}: done", step.id),
            Err(error) => format!("{}: {error}", step.id),
        })
        .collect();
    std::fs::write(folder.join("act.done.json"), serde_json::to_string(&done)?)?;
    Ok(())
}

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
    let (engine, hub) = hub(Path::new(space), Path::new(folder))?;
    hub.open_pairing()?;
    std::fs::write(payload, code(&hub)?)?;
    println!("listening on {}", hub.port().unwrap_or(0));
    while !Path::new(stop).exists() {
        if let Some(asked) = hub.view().confirm {
            println!("pairing {} with {}", asked.name, asked.code);
            hub.confirm_pairing();
        }
        for done in [acts, opens].map(|does| does(&engine, Path::new(stop))) {
            if let Err(error) = done {
                eprintln!("act: {error}");
            }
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
