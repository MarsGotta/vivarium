//! Where the Mac keeps the record of what goes wrong, and what it writes there about the app itself.
//!
//! It is outside the author's space: it is not hers to write in, does not travel with the copy, makes
//! no versions, and is there when no space can be opened. A debug build writes in the folder
//! `VIVARIUM_DEBUG_LOG_DIR` names, or in the temporary folder, never in the installed app's.

use std::path::PathBuf;

use vivarium_engine::{HUB_PROTOCOL, Level, Line};

use crate::clock;
use crate::mac::finder;

/// Opens the record and writes the start of this run.
pub(crate) fn open() {
    let Some(folder) = folder() else { return };
    vivarium_engine::open_record(&folder, home().as_deref(), clock::offset_at);
    let start = Line::new("app", "start")
        .id("version", env!("CARGO_PKG_VERSION"))
        .id("macos", &system_version())
        .num("protocol", HUB_PROTOCOL)
        .word("language", "es");
    vivarium_engine::note(Level::Info, start);
    vivarium_engine::mark_running();
}

fn home() -> Option<PathBuf> {
    std::env::var_os("HOME").map(PathBuf::from)
}

/// The folder of the record.
#[cfg(debug_assertions)]
pub(crate) fn folder() -> Option<PathBuf> {
    Some(std::env::var_os("VIVARIUM_DEBUG_LOG_DIR").map_or_else(
        || std::env::temp_dir().join("vivarium-debug-logs"),
        PathBuf::from,
    ))
}

/// The folder of the record.
#[cfg(not(debug_assertions))]
pub(crate) fn folder() -> Option<PathBuf> {
    home().map(|home| home.join("Library/Logs/Vivarium"))
}

/// The version of macOS, as the system writes it in its own file.
fn system_version() -> String {
    let file = "/System/Library/CoreServices/SystemVersion.plist";
    std::fs::read_to_string(file)
        .ok()
        .and_then(|plist| version_in(&plist))
        .unwrap_or_else(|| "unknown".to_owned())
}

fn version_in(plist: &str) -> Option<String> {
    let (_, after) = plist.split_once("<key>ProductVersion</key>")?;
    let (_, value) = after.split_once("<string>")?;
    Some(value.split_once("</string>")?.0.to_owned())
}

/// The app could not get as far as its window: the kind of failure, and a clean close.
pub(crate) fn start_failed(why: &str) {
    let line = Line::new("app", "start-failed").code(vivarium_engine::error_kind(why));
    vivarium_engine::note(Level::Error, line);
    vivarium_engine::flush_record();
}

/// Something the app goes on without, worth knowing about afterwards.
pub(crate) fn gave_up(area: &'static str, what: &'static str) {
    vivarium_engine::note(Level::Warn, Line::new(area, what));
}

/// Shows today's file, selected in its folder.
pub(crate) fn reveal() {
    let shown = Line::new("app", "record-shown");
    vivarium_engine::note(Level::Info, shown);
    let Some(path) = vivarium_engine::todays_record().or_else(vivarium_engine::record_folder)
    else {
        return;
    };
    if let Err(error) = finder::reveal(&path) {
        let code = format!("{:?}", error.to_api().code);
        vivarium_engine::note(Level::Error, Line::new("app", "reveal-failed").code(&code));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_version_of_macos_is_read_from_the_systems_file() {
        let plist = "<dict><key>ProductVersion</key>\n\t<string>27.3</string></dict>";
        assert_eq!(version_in(plist).as_deref(), Some("27.3"));
    }
}
