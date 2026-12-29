//! The phone's record of what goes wrong: the same files as the Mac's, in the app's own support folder.

use std::path::Path;

use vivarium_engine::{HUB_PROTOCOL, Level, Line, ScreenTrouble};

use crate::clock::offset_at;

/// The one file she shares, with every line still kept.
const SHARED: &str = "registro-de-errores-vivarium.txt";

/// Starts the record in `folder` and writes the start of this run; `system` is the version of iOS.
#[uniffi::export]
pub fn open_record(folder: String, system: String) {
    let home = std::env::var_os("HOME").map(std::path::PathBuf::from);
    vivarium_engine::open_record(Path::new(&folder), home.as_deref(), offset_at);
    let start = Line::new("app", "start")
        .id("version", env!("CARGO_PKG_VERSION"))
        .id("ios", &system)
        .num("protocol", HUB_PROTOCOL)
        .word("language", "es");
    vivarium_engine::note(Level::Info, start);
    vivarium_engine::mark_running();
}

/// Writes what a screen noticed: a `ScreenTrouble`, as JSON. One that cannot be read is said so.
#[uniffi::export]
pub fn note_trouble(trouble_json: String) {
    match serde_json::from_str::<ScreenTrouble>(&trouble_json) {
        Ok(trouble) => vivarium_engine::note_from_screen(&trouble),
        Err(_) => vivarium_engine::note(Level::Warn, Line::new("app", "trouble-unreadable")),
    }
}

/// The app leaves the front, where iOS may end it without a word, or comes back to it.
#[uniffi::export]
pub fn record_in_front(front: bool) {
    if front {
        vivarium_engine::mark_running();
    } else {
        vivarium_engine::mark_closed();
    }
}

/// Puts every line kept into one file of `folder`, and gives its path; none when it cannot be written.
#[uniffi::export]
#[must_use]
pub fn record_copy(folder: String) -> Option<String> {
    let file = Path::new(&folder).join(SHARED);
    if std::fs::write(&file, vivarium_engine::recorded()).is_err() {
        vivarium_engine::note(Level::Error, Line::new("app", "record-not-copied"));
        return None;
    }
    Some(file.to_string_lossy().into_owned())
}
