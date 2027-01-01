//! Shows what the author keeps in the Finder, opens it in the program the Mac assigns, and takes the
//! author to a page of System Settings. The engine resolves what to show; this only asks macOS.
//!
//! Debug builds started with `VIVARIUM_DEBUG_OPENER_LOG` write each request to that file instead of
//! asking macOS, so a check can read what Vivarium asked for without a Finder window opening.

use std::ffi::OsStr;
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

/// Shows the path in the Finder, selected in the folder that holds it. It is never opened, a folder neither: macOS may take any
/// folder for a package, whatever its name, and would start what is in it.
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
    let status = Command::new("/usr/bin/open")
        .args(arguments(request))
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

/// What `open` is told for a request.
fn arguments<'a>(request: &Request<'a>) -> Vec<&'a OsStr> {
    match *request {
        Request::Reveal(path) => vec![OsStr::new("-R"), path.as_os_str()],
        Request::Open(path) => vec![path.as_os_str()],
        Request::Settings(address) => vec![OsStr::new(address)],
        Request::Url(address) => vec![OsStr::new(address)],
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn showing_in_the_finder_only_ever_selects() {
        // A folder with no extension may be a package too, so none is told apart by its name.
        for path in ["/obra/parte.html", "/obra/Salidas", "/obra/Salidas.app"] {
            let path = Path::new(path);
            assert_eq!(
                arguments(&Request::Reveal(path)),
                [OsStr::new("-R"), path.as_os_str()],
                "{path:?}"
            );
        }
    }
}
