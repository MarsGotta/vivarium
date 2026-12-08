//! The single write path to the author's folder, and the reads that go with it.
//!
//! A file is written to a temporary neighbour, flushed, and renamed over its target, so a crash
//! leaves either the old bytes or the new ones. A new file is created without ever replacing one.

use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use sha2::{Digest, Sha256};

/// What a file looked like when it was read: enough to tell cheaply whether it may have changed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Stamp {
    len: u64,
    modified: Option<std::time::SystemTime>,
}

impl Stamp {
    pub(crate) fn of(path: &Path) -> io::Result<Stamp> {
        let meta = fs::metadata(path)?;
        Ok(Stamp {
            len: meta.len(),
            modified: meta.modified().ok(),
        })
    }

    /// Seconds since 1970 of the last change, or zero when the system does not say.
    pub(crate) fn seconds(&self) -> u32 {
        let seconds = self
            .modified
            .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
            .map_or(0, |d| d.as_secs());
        u32::try_from(seconds).unwrap_or(u32::MAX)
    }
}

/// The hexadecimal SHA-256 of some bytes.
pub(crate) fn hash(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

fn temp_beside(path: &Path) -> PathBuf {
    let name = path
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default();
    path.with_file_name(format!(".{name}.vivarium-tmp"))
}

fn create_temp(temp: &Path) -> io::Result<File> {
    match OpenOptions::new().write(true).create_new(true).open(temp) {
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {
            fs::remove_file(temp)?;
            OpenOptions::new().write(true).create_new(true).open(temp)
        }
        other => other,
    }
}

fn fill(temp: &Path, bytes: &[u8], like: Option<&Path>) -> io::Result<()> {
    let mut file = create_temp(temp)?;
    file.write_all(bytes)?;
    file.sync_all()?;
    if let Some(original) = like {
        fs::set_permissions(temp, fs::metadata(original)?.permissions())?;
    }
    Ok(())
}

/// Replaces the bytes of an existing file atomically. Nothing is left behind when it fails.
pub(crate) fn write_atomic(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let temp = temp_beside(path);
    let result = fill(&temp, bytes, Some(path)).and_then(|()| fs::rename(&temp, path));
    if result.is_err() {
        let _ = fs::remove_file(&temp);
    }
    result
}

/// Creates a file that does not exist yet, atomically; fails with `AlreadyExists` when anything is there.
pub(crate) fn create_new(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let temp = temp_beside(path);
    let result = fill(&temp, bytes, None).and_then(|()| fs::hard_link(&temp, path));
    let _ = fs::remove_file(&temp);
    result
}
