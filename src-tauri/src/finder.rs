//! Shows what the author keeps in the Finder, opens it in the program the Mac assigns, and takes the
//! author to a page of System Settings. The engine resolves what to show; this only asks macOS.
//!
//! Debug builds started with `VIVARIUM_DEBUG_OPENER_LOG` write each request to that file instead of
//! asking macOS, so a check can read what Vivarium asked for without a Finder window opening.

use std::path::Path;
use std::process::Command;

use vivarium_engine::{EngineError, SystemPane};

/// What the app asks macOS to do.
enum Request<'a> {
    Reveal(&'a Path),
    Open(&'a Path),
    Settings(&'static str),
    Url(&'a str),
}

/// Shows the path in the Finder: a folder opens, a file is selected in its folder.
pub(crate) fn reveal(path: &Path) -> Result<(), EngineError> {
    send(&Request::Reveal(path))
}

/// Opens the path in the program the Mac assigns to it.
pub(crate) fn open(path: &Path) -> Result<(), EngineError> {
    send(&Request::Open(path))
}

/// Opens an address in the app the Mac assigns to it: a page in the browser, a word in Diccionario.
pub(crate) fn url(address: &str) -> Result<(), EngineError> {
    send(&Request::Url(address))
}

/// Opens a page of System Settings.
pub(crate) fn settings(pane: SystemPane) -> Result<(), EngineError> {
    send(&Request::Settings(address(pane)))
}

fn address(pane: SystemPane) -> &'static str {
    match pane {
        SystemPane::Microphone => {
            "x-apple.systempreferences:com.apple.preference.security?Privacy_Microphone"
        }
        SystemPane::SpokenContent => {
            "x-apple.systempreferences:com.apple.Accessibility-Settings.extension?SpokenContent"
        }
    }
}

fn send(request: &Request) -> Result<(), EngineError> {
    #[cfg(debug_assertions)]
    if let Some(log) = std::env::var_os("VIVARIUM_DEBUG_OPENER_LOG") {
        return record(Path::new(&log), request);
    }
    let mut command = Command::new("/usr/bin/open");
    match request {
        Request::Reveal(path) if path.is_dir() => command.arg(path),
        Request::Reveal(path) => command.arg("-R").arg(path),
        Request::Open(path) => command.arg(path),
        Request::Settings(address) | Request::Url(address) => command.arg(address),
    };
    let status = command
        .status()
        .map_err(|error| EngineError::Io(error.to_string()))?;
    if status.success() {
        Ok(())
    } else {
        Err(EngineError::Io(format!(
            "macOS could not open it: {status}"
        )))
    }
}

#[cfg(debug_assertions)]
fn record(log: &Path, request: &Request) -> Result<(), EngineError> {
    use std::io::Write;

    let line = match request {
        Request::Reveal(path) => format!("reveal\t{}\n", path.display()),
        Request::Open(path) => format!("open\t{}\n", path.display()),
        Request::Settings(address) => format!("settings\t{address}\n"),
        Request::Url(address) => format!("url\t{address}\n"),
    };
    std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(log)
        .and_then(|mut file| file.write_all(line.as_bytes()))
        .map_err(|error| EngineError::Io(error.to_string()))
}
