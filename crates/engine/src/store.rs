//! The single write path to the author's folder, and the reads that go with it.
//!
//! A file is written to a temporary neighbour, flushed, and renamed over its target, so a crash
//! leaves either the old bytes or the new ones. A new file is created without ever replacing one.
//!
//! The temporary neighbour is always a file this module has just created, under a name nothing else
//! has: a file that already lies beside the target, whatever it is called, is not the store's to
//! replace or remove.

use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::UNIX_EPOCH;

use rustix::fs::{CWD, RenameFlags, renameat_with};
use rustix::io::Errno;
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

/// Why a file was not written.
#[derive(Debug)]
pub(crate) enum WriteError {
    /// The file no longer holds the bytes the caller based its text on; nothing was written.
    Changed,
    /// The folder or the file would not let the bytes be written; nothing was written.
    Io(io::Error),
}

impl From<io::Error> for WriteError {
    fn from(error: io::Error) -> Self {
        WriteError::Io(error)
    }
}

/// How many names a scratch file may try before giving up.
const SCRATCH_TRIES: u32 = 64;

static SCRATCH_COUNT: AtomicU32 = AtomicU32::new(0);

/// Creates a scratch file beside `path`, under a name that was free: `create_new` fails when anything
/// is there, and the next name is tried. What is already there is never touched.
fn create_temp(path: &Path) -> io::Result<(PathBuf, File)> {
    let name = path
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default();
    for _ in 0..SCRATCH_TRIES {
        let n = SCRATCH_COUNT.fetch_add(1, Ordering::Relaxed);
        let temp = path.with_file_name(format!(".{name}.vivarium-tmp-{}-{n}", process::id()));
        match OpenOptions::new().write(true).create_new(true).open(&temp) {
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
            Ok(file) => return Ok((temp, file)),
            Err(error) => return Err(error),
        }
    }
    Err(io::Error::new(
        io::ErrorKind::AlreadyExists,
        "no free name for a scratch file",
    ))
}

/// A scratch file holding `bytes`, flushed, with the permissions of `like` when it is given. When
/// it cannot be made whole it is removed, and only it.
fn fill(path: &Path, bytes: &[u8], like: Option<&Path>) -> io::Result<PathBuf> {
    let (temp, mut file) = create_temp(path)?;
    let written = file
        .write_all(bytes)
        .and_then(|()| file.sync_all())
        .and_then(|()| match like {
            Some(original) => fs::set_permissions(&temp, fs::metadata(original)?.permissions()),
            None => Ok(()),
        });
    if let Err(error) = written {
        let _ = fs::remove_file(&temp);
        return Err(error);
    }
    Ok(temp)
}

/// Whether `path` still holds the bytes whose hash is `base`.
fn still_holds(path: &Path, base: &str) -> Result<(), WriteError> {
    match fs::read(path) {
        Ok(now) if hash(&now) == base => Ok(()),
        Ok(_) => Err(WriteError::Changed),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Err(WriteError::Changed),
        Err(error) => Err(WriteError::Io(error)),
    }
}

/// Exchanges what two paths hold in one step: the Mac's `renameatx_np` with `RENAME_SWAP`.
fn exchange(first: &Path, second: &Path) -> Result<(), Errno> {
    renameat_with(CWD, first, CWD, second, RenameFlags::EXCHANGE)
}

/// Whether the folder's file system cannot exchange two files.
fn cannot_exchange(error: Errno) -> bool {
    matches!(error, Errno::NOTSUP | Errno::INVAL | Errno::NOSYS)
}

fn failed(error: Errno) -> WriteError {
    match io::Error::from(error) {
        error if error.kind() == io::ErrorKind::NotFound => WriteError::Changed,
        error => WriteError::Io(error),
    }
}

/// Replaces the bytes of an existing file atomically, but only if it holds the bytes with hash
/// `base` at the moment it is replaced. Nothing is left behind when it fails.
///
/// The file is looked at once, and only if it still holds `base` the scratch copy is exchanged with
/// it, in one step, and what the exchange took out of the file's place is read. If those are the
/// bytes the text was based on, the save is done. If not, another program wrote the file after the
/// look, however close to the exchange: the exchange is undone, so that program's bytes are in the
/// file again, and the caller is told that the file changed. Between the two exchanges the file
/// holds the new bytes for the time it takes to read one file, and a program that stops in that
/// time leaves the other program's bytes in the scratch file, whole.
///
/// A file system that cannot exchange two files gets no save at all: a plain rename would replace
/// whatever was written between the look and the rename, and nothing could tell.
pub(crate) fn write_atomic(path: &Path, bytes: &[u8], base: &str) -> Result<(), WriteError> {
    let temp = fill(path, bytes, Some(path))?;
    if let Err(error) = still_holds(path, base) {
        let _ = fs::remove_file(&temp);
        return Err(error);
    }
    match exchange(&temp, path) {
        Ok(()) => settle_exchange(path, &temp, bytes, base),
        Err(error) => {
            let _ = fs::remove_file(&temp);
            Err(refused(error))
        }
    }
}

/// Why the exchange was not made.
fn refused(error: Errno) -> WriteError {
    if cannot_exchange(error) {
        return WriteError::Io(io::Error::new(
            io::ErrorKind::Unsupported,
            "the folder's file system cannot exchange two files, so a save cannot be made safely",
        ));
    }
    failed(error)
}

/// After the exchange `path` holds `bytes` and `temp` holds what was at `path` before.
fn settle_exchange(path: &Path, temp: &Path, bytes: &[u8], base: &str) -> Result<(), WriteError> {
    match fs::read(temp) {
        Ok(before) if hash(&before) == base => {
            let _ = fs::remove_file(temp);
            Ok(())
        }
        _ => undo_exchange(path, temp, bytes),
    }
}

/// Puts back what the exchange took out of `path`, and tells the caller that the file changed.
fn undo_exchange(path: &Path, temp: &Path, bytes: &[u8]) -> Result<(), WriteError> {
    exchange(temp, path).map_err(failed)?;
    // `temp` holds the new bytes again. If it holds anything else, a program wrote the file in the
    // instants between the two exchanges: its newer version is put back too, and the scratch file,
    // which holds an older version of that program's, is kept and not removed.
    if fs::read(temp).is_ok_and(|held| held == bytes) {
        let _ = fs::remove_file(temp);
    } else {
        let _ = exchange(temp, path);
    }
    Err(WriteError::Changed)
}

/// Creates a file that does not exist yet, atomically; fails with `AlreadyExists` when anything is there.
pub(crate) fn create_new(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let temp = fill(path, bytes, None)?;
    let result = fs::hard_link(&temp, path);
    let _ = fs::remove_file(&temp);
    result
}

/// Makes a folder, and the ones above it that are missing, when it is not there yet.
pub(crate) fn create_dir(path: &Path) -> io::Result<()> {
    fs::create_dir_all(path)
}
