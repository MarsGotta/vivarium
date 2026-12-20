//! Where the fixed layer of a run waits for Claude Code to read it as the end of its system prompt: a
//! file of the app's own cache folder, readable by no one else and removed when the run ends. A run
//! with no cache folder (the tests) keeps it in the run's own private folder instead.

use std::io::{self, Write};
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

/// The folder of the cache that holds the files of the runs that are going on.
const FOLDER: &str = "agent-prompts";

/// A file of the fixed layer, gone when it is dropped.
pub(in crate::ai) struct PromptFile {
    path: PathBuf,
    /// Whether the file is ours to remove: one in the run's private folder goes with the folder.
    owned: bool,
}

impl PromptFile {
    /// Writes `text` for one run: in the cache folder when there is one, else in `directory`.
    pub(in crate::ai) fn create(
        cache: Option<&Path>,
        directory: &Path,
        text: &str,
    ) -> io::Result<Self> {
        let (path, owned) = match cache {
            Some(cache) => {
                let folder = cache.join(FOLDER);
                private_folder(&folder)?;
                let name = format!("prompt-{}.md", crate::random::token()?);
                (folder.join(name), true)
            }
            None => (directory.join("system-prompt.md"), false),
        };
        let mut open = std::fs::OpenOptions::new();
        open.write(true).create_new(true).mode(0o600);
        open.open(&path)?.write_all(text.as_bytes())?;
        Ok(Self { path, owned })
    }

    pub(in crate::ai) fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for PromptFile {
    fn drop(&mut self) {
        if self.owned {
            let _ = std::fs::remove_file(&self.path);
        }
    }
}

/// The folder for the files of the runs, made for the author alone. A link where it should be is no folder.
fn private_folder(folder: &Path) -> io::Result<()> {
    std::fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(folder)?;
    let meta = std::fs::symlink_metadata(folder)?;
    if meta.is_dir() {
        Ok(())
    } else {
        Err(io::Error::other("the prompt folder is not a folder"))
    }
}

/// Removes the files a run that was cut short left in the cache, when they are older than `age`.
pub(crate) fn clear_stale(cache: &Path, age: Duration) {
    let Ok(entries) = std::fs::read_dir(cache.join(FOLDER)) else {
        return;
    };
    let now = SystemTime::now();
    for entry in entries.flatten() {
        let old = entry
            .metadata()
            .ok()
            .filter(|meta| meta.is_file())
            .and_then(|meta| meta.modified().ok())
            .is_some_and(|modified| now.duration_since(modified).unwrap_or_default() >= age);
        if old && entry.file_name().to_string_lossy().starts_with("prompt-") {
            let _ = std::fs::remove_file(entry.path());
        }
    }
}

#[cfg(test)]
mod tests {
    use std::os::unix::fs::PermissionsExt;

    use super::*;

    #[test]
    fn the_layer_waits_in_the_cache_for_the_author_alone_and_goes_with_the_run() -> io::Result<()> {
        let cache = tempfile::tempdir()?;
        let run = tempfile::tempdir()?;
        let file = PromptFile::create(Some(cache.path()), run.path(), "equipo")?;
        assert!(file.path().starts_with(cache.path().join(FOLDER)));
        assert!(!file.path().starts_with(run.path()));
        assert_eq!(std::fs::read_to_string(file.path())?, "equipo");
        let mode =
            |path: &Path| std::fs::metadata(path).map(|meta| meta.permissions().mode() & 0o777);
        assert_eq!(mode(file.path())?, 0o600);
        assert_eq!(mode(&cache.path().join(FOLDER))?, 0o700);
        let path = file.path().to_owned();
        drop(file);
        assert!(!path.exists(), "the file goes when the run ends");
        Ok(())
    }

    #[test]
    fn with_no_cache_the_layer_stays_in_the_runs_own_folder() -> io::Result<()> {
        let run = tempfile::tempdir()?;
        let file = PromptFile::create(None, run.path(), "equipo")?;
        assert_eq!(file.path(), run.path().join("system-prompt.md"));
        assert_eq!(
            std::fs::metadata(file.path())?.permissions().mode() & 0o777,
            0o600
        );
        Ok(())
    }

    #[test]
    fn two_runs_never_share_a_file_and_a_link_is_never_followed() -> io::Result<()> {
        let cache = tempfile::tempdir()?;
        let run = tempfile::tempdir()?;
        let first = PromptFile::create(Some(cache.path()), run.path(), "uno")?;
        let second = PromptFile::create(Some(cache.path()), run.path(), "dos")?;
        assert_ne!(first.path(), second.path());
        let outside = tempfile::tempdir()?;
        let elsewhere = tempfile::tempdir()?;
        std::os::unix::fs::symlink(elsewhere.path(), outside.path().join(FOLDER))?;
        assert!(PromptFile::create(Some(outside.path()), run.path(), "x").is_err());
        assert_eq!(std::fs::read_dir(elsewhere.path())?.count(), 0);
        Ok(())
    }

    #[test]
    fn a_file_a_cut_short_run_left_is_cleared_and_nothing_else_is() -> io::Result<()> {
        let cache = tempfile::tempdir()?;
        let run = tempfile::tempdir()?;
        let left = PromptFile::create(Some(cache.path()), run.path(), "viejo")?;
        let path = left.path().to_owned();
        std::mem::forget(left);
        let other = cache.path().join(FOLDER).join("notes.txt");
        std::fs::write(&other, "mine")?;
        clear_stale(cache.path(), Duration::from_secs(3600));
        assert!(
            path.exists(),
            "a recent file may belong to a run that goes on"
        );
        clear_stale(cache.path(), Duration::ZERO);
        assert!(!path.exists());
        assert!(other.exists());
        Ok(())
    }
}
