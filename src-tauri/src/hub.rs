//! Starts the hub the iPhone and iPad pair with: where it keeps its identity, what name it gives the Mac, and what a phone is
//! told about Claude and Codex. The hub itself is the engine's.

use std::path::Path;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::SystemTime;

use tauri::{AppHandle, Emitter, Manager};
use vivarium_engine::{Agents, Engine, EngineError, Hub, HubConfig};

use crate::mac::device;

/// The hub, once it is open. One that could not open when the app started is opened when something is asked of it.
#[derive(Default)]
pub(crate) struct Opened(Mutex<Option<Arc<Hub>>>);

impl Opened {
    fn or_open(
        &self,
        open: impl FnOnce() -> Result<Hub, EngineError>,
    ) -> Result<Arc<Hub>, EngineError> {
        let mut opened = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(hub) = &*opened {
            return Ok(Arc::clone(hub));
        }
        let hub = Arc::new(open()?);
        *opened = Some(Arc::clone(&hub));
        Ok(hub)
    }
}

/// The hub of this app, which keeps what it knows in the app's own data folder, never in the author's space.
pub(crate) fn opened(app: &AppHandle) -> Result<Arc<Hub>, EngineError> {
    app.state::<Opened>().or_open(|| {
        let data = app
            .path()
            .app_data_dir()
            .map_err(|error| EngineError::Io(error.to_string()))?;
        open(app, &data, &app.state::<Engine>())
    })
}

fn open(handle: &AppHandle, data_dir: &Path, engine: &Engine) -> Result<Hub, EngineError> {
    let host = Arc::new(engine.clone());
    let engine = engine.clone();
    let emitter = handle.clone();
    Hub::open(HubConfig {
        folder: data_dir.join("hub"),
        name: device::name(),
        // The same answer the Mac's own Ajustes gives, asked from the hub's thread when a phone says hello.
        agents: Arc::new(move || {
            let connected = tauri::async_runtime::block_on(engine.connected_assistants());
            Agents {
                claude: connected.claude,
                codex: connected.codex,
            }
        }),
        clock: Arc::new(SystemTime::now),
        on_change: Arc::new(move || {
            let _ = emitter.emit("hub-changed", ());
        }),
        // A paired phone is answered by the engine, on the space the app is open on.
        host: Some(host),
    })
}

#[cfg(test)]
mod tests {
    use std::error::Error;
    use std::fs;

    use super::*;

    fn open_in(folder: &Path) -> Result<Hub, EngineError> {
        Hub::open(HubConfig {
            folder: folder.to_path_buf(),
            name: "Mac".to_owned(),
            agents: Arc::new(|| Agents {
                claude: false,
                codex: false,
            }),
            clock: Arc::new(SystemTime::now),
            on_change: Arc::new(|| ()),
            host: None,
        })
    }

    #[test]
    fn a_hub_that_could_not_open_is_opened_when_it_is_asked_for_again_and_only_once()
    -> Result<(), Box<dyn Error>> {
        let data = tempfile::tempdir()?;
        let folder = data.path().join("hub");
        fs::write(&folder, "a file where the folder goes")?;
        let opened = Opened::default();
        assert!(opened.or_open(|| open_in(&folder)).is_err());
        fs::remove_file(&folder)?;
        let hub = opened.or_open(|| open_in(&folder))?;
        let again = opened.or_open(|| open_in(&folder))?;
        assert!(Arc::ptr_eq(&hub, &again));
        Ok(())
    }
}
