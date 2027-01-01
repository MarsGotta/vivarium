//! A folder of a test's own in the system's temporary folder, which goes with the test.

use std::fs;
use std::io;
use std::ops::Deref;
use std::path::{Path, PathBuf};
use std::thread;
use std::time::Duration;

/// `vivarium-<name>-…`, removed with everything in it when the test lets go of it.
pub(crate) struct TestFolder(PathBuf);

impl TestFolder {
    pub(crate) fn new(name: &str) -> io::Result<Self> {
        let made = tempfile::Builder::new()
            .prefix(&format!("vivarium-{name}-"))
            .tempdir()?;
        Ok(Self(made.keep()))
    }
}

impl Deref for TestFolder {
    type Target = PathBuf;

    fn deref(&self) -> &PathBuf {
        &self.0
    }
}

impl AsRef<Path> for TestFolder {
    fn as_ref(&self) -> &Path {
        &self.0
    }
}

impl Drop for TestFolder {
    /// A thread of the engine may still be writing in it: it is tried again until it goes.
    fn drop(&mut self) {
        for _ in 0..100 {
            match fs::remove_dir_all(&self.0) {
                Err(error) if error.kind() != io::ErrorKind::NotFound => {
                    thread::sleep(Duration::from_millis(20));
                }
                _ => return,
            }
        }
    }
}
