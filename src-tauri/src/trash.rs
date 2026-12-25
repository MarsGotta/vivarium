//! Sends a folder of the author's to the Mac's Trash, whole, and says how the Finder calls a folder.
//!
//! Debug builds started with `VIVARIUM_DEBUG_TRASH` put it in that folder instead, so a check never fills the
//! author's own Trash. When that folder is not there, the Trash cannot take anything.

use std::io;
use std::path::{Path, PathBuf};

/// Sends the folder to the Trash, and says where it is now.
pub(crate) fn send(folder: &Path) -> io::Result<PathBuf> {
    #[cfg(debug_assertions)]
    if let Some(trash) = std::env::var_os("VIVARIUM_DEBUG_TRASH") {
        return set_aside(folder, Path::new(&trash));
    }
    to_the_macs(folder)
}

#[cfg(debug_assertions)]
fn set_aside(folder: &Path, trash: &Path) -> io::Result<PathBuf> {
    let name = folder.file_name().ok_or(io::ErrorKind::InvalidInput)?;
    let at = trash.join(name);
    std::fs::rename(folder, &at)?;
    Ok(at)
}

#[cfg(target_os = "macos")]
fn to_the_macs(folder: &Path) -> io::Result<PathBuf> {
    use objc2_foundation::{NSFileManager, NSURL};

    objc2::rc::autoreleasepool(|_| {
        let url = NSURL::from_directory_path(folder).ok_or(io::ErrorKind::InvalidInput)?;
        let mut now = None;
        NSFileManager::defaultManager()
            .trashItemAtURL_resultingItemURL_error(&url, Some(&mut now))
            .map_err(|error| io::Error::other(error.localizedDescription().to_string()))?;
        now.and_then(|now| now.to_file_path())
            .ok_or_else(|| io::Error::other("the Trash did not say where it is"))
    })
}

#[cfg(not(target_os = "macos"))]
fn to_the_macs(_folder: &Path) -> io::Result<PathBuf> {
    Err(io::Error::other("the Trash needs macOS"))
}

/// What the Finder calls a folder: «Descargas».
#[cfg(target_os = "macos")]
pub(crate) fn called(folder: &str) -> String {
    use objc2_foundation::{NSFileManager, NSString};

    objc2::rc::autoreleasepool(|_| {
        NSFileManager::defaultManager()
            .displayNameAtPath(&NSString::from_str(folder))
            .to_string()
    })
}

#[cfg(not(target_os = "macos"))]
pub(crate) fn called(folder: &str) -> String {
    folder.rsplit('/').next().unwrap_or(folder).to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_check_trash_takes_a_folder_whole_or_not_at_all() -> io::Result<()> {
        let (space, trash) = (tempfile::tempdir()?, tempfile::tempdir()?);
        let tree = space.path().join("faro");
        std::fs::create_dir(&tree)?;
        std::fs::write(tree.join("index.md"), "# Faro\n")?;

        assert!(set_aside(&tree, &trash.path().join("missing")).is_err());
        assert!(tree.join("index.md").exists());

        let at = set_aside(&tree, trash.path())?;
        assert!(at.join("index.md").exists() && !tree.exists());
        Ok(())
    }
}
