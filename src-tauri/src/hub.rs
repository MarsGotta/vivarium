//! Starts the hub the iPhone and iPad pair with: where it keeps its identity, what name it gives the Mac, and what a phone is
//! told about Claude and Codex. The hub itself is the engine's.

use std::path::Path;
use std::sync::Arc;
use std::time::SystemTime;

use tauri::{AppHandle, Emitter};
use vivarium_engine::{Agents, Engine, Hub, HubConfig};

/// The Mac's name in Sistema › General › Información, or a plain word when it cannot be read.
fn computer_name() -> String {
    std::process::Command::new("/usr/sbin/scutil")
        .args(["--get", "ComputerName"])
        .output()
        .ok()
        .filter(|output| output.status.success())
        .and_then(|output| String::from_utf8(output.stdout).ok())
        .map(|name| name.trim().to_owned())
        .filter(|name| !name.is_empty())
        .unwrap_or_else(|| "Mac".to_owned())
}

/// Opens the hub in the app's own data folder, never in the author's space.
pub(crate) fn open(
    handle: &AppHandle,
    data_dir: &Path,
    engine: &Engine,
) -> Result<Hub, vivarium_engine::EngineError> {
    let host = Arc::new(engine.clone());
    let engine = engine.clone();
    let emitter = handle.clone();
    Hub::open(HubConfig {
        folder: data_dir.join("hub"),
        name: computer_name(),
        // The same answer the Mac's own Ajustes gives, asked from the hub's thread when a phone says hello.
        agents: Arc::new(move || {
            let (claude, codex) =
                tauri::async_runtime::block_on(crate::commands::connections(&engine));
            Agents { claude, codex }
        }),
        clock: Arc::new(SystemTime::now),
        on_change: Arc::new(move || {
            let _ = emitter.emit("hub-changed", ());
        }),
        // A paired phone's sync is answered by the engine, which merges into the space the app is open on.
        sync: Some(host),
    })
}
