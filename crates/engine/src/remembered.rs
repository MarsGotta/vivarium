//! The author space the author chose, kept between starts in the app's own settings folder.
//!
//! This is the app's memory and not the author's folder: it lives beside the app's other settings,
//! never inside a space, and the file can be deleted at any time to start from the chooser again.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

const FILE: &str = "space-folder";

/// The space chosen last time, when it is still a space.
pub(crate) fn recall(settings: &Path) -> Option<PathBuf> {
    let text = fs::read_to_string(settings.join(FILE)).ok()?;
    let folder = PathBuf::from(text.trim_end_matches(['\n', '\r']));
    folder.join("vivarium.yml").is_file().then_some(folder)
}

/// Keeps `folder` as the space to open at the next start.
pub(crate) fn remember(settings: &Path, folder: &Path) -> io::Result<()> {
    let Some(text) = folder.to_str() else {
        return Ok(());
    };
    fs::create_dir_all(settings)?;
    fs::write(settings.join(FILE), format!("{text}\n"))
}
