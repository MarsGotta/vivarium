//! The single write path to the author's folder, and the reads that go with it.
//!
//! A file is written to a temporary neighbour, flushed, and put in the place of its target only after
//! the target has been moved aside and found to hold what the text was based on, so the author's
//! bytes never meet another program's in the same place. A new file is created without ever
//! replacing one.
//!
//! The temporary neighbour is always a file this module has just created, under a name nothing else
//! has: a file that already lies beside the target, whatever it is called, is not the store's to
//! replace or remove.
//!
//! The reads of the space's git history are here too, in [`history`]: the store owns git.

mod history;

use std::collections::HashSet;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::process;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Mutex, MutexGuard, OnceLock, PoisonError};
use std::time::UNIX_EPOCH;

use rustix::fs::{CWD, RenameFlags, renameat_with};
use rustix::io::Errno;
use sha2::{Digest, Sha256};

pub(crate) use history::last_saved;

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

    /// When the file last changed, as the system says it, to compare two files by.
    pub(crate) fn modified(&self) -> Option<std::time::SystemTime> {
        self.modified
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

/// Moves `from` to `to` in one step, only if nothing is at `to`: `RENAME_EXCL`, which never replaces.
fn move_if_absent(from: &Path, to: &Path) -> Result<(), Errno> {
    renameat_with(CWD, from, CWD, to, RenameFlags::NOREPLACE)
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

/// Why the folder cannot be saved in.
fn refused(error: Errno) -> WriteError {
    if cannot_exchange(error) {
        return WriteError::Io(io::Error::new(
            io::ErrorKind::Unsupported,
            "the folder's file system cannot exchange two files, so a save cannot be made safely",
        ));
    }
    failed(error)
}

/// The volumes, by device number, that have been found able to exchange two files: a save finds
/// that out once for each, and not at every pause of the author's typing.
static EXCHANGING_VOLUMES: OnceLock<Mutex<HashSet<u64>>> = OnceLock::new();

fn exchanging_volumes() -> MutexGuard<'static, HashSet<u64>> {
    EXCHANGING_VOLUMES
        .get_or_init(Mutex::default)
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
}

/// Finds out whether the folder of `path` can exchange two files, which only the Mac's own volumes
/// can do: it exchanges two scratch files and removes them. The author's file is not touched. A
/// volume that can is remembered; one that cannot is asked again, as nothing is saved there anyway.
fn can_exchange(path: &Path) -> Result<(), WriteError> {
    let volume = path
        .parent()
        .and_then(|folder| fs::metadata(folder).ok())
        .map(|folder| folder.dev());
    if volume.is_some_and(|dev| exchanging_volumes().contains(&dev)) {
        return Ok(());
    }
    let (first, _) = create_temp(path)?;
    let second = match create_temp(path) {
        Ok((second, _)) => second,
        Err(error) => {
            let _ = fs::remove_file(&first);
            return Err(error.into());
        }
    };
    let swapped = exchange(&first, &second);
    let _ = fs::remove_file(&first);
    let _ = fs::remove_file(&second);
    if let (Ok(()), Some(dev)) = (&swapped, volume) {
        exchanging_volumes().insert(dev);
    }
    swapped.map_err(refused)
}

/// A name beside `path` for the file the save moves aside, one that nothing is using.
fn aside_name(path: &Path) -> PathBuf {
    let name = path
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default();
    let n = SCRATCH_COUNT.fetch_add(1, Ordering::Relaxed);
    path.with_file_name(format!(".{name}.vivarium-old-{}-{n}", process::id()))
}

/// Replaces the bytes of an existing file atomically, but only if it holds the bytes with hash
/// `base` at the moment it is replaced. Nothing is left behind when it fails.
///
/// The file is first moved aside, in one step that takes whatever is there at that instant, and what
/// was moved aside is read. Only if it is the bytes the text was based on is the scratch copy put in
/// the file's place, and that step never replaces anything: if another program has made the file
/// again in the meantime, its file stays and the author is asked. If what was moved aside is not the
/// base, it is put back, and the caller is told that the file changed. So the author's bytes are
/// never at the file's path while another program's version is anywhere but there.
///
/// The file is missing from its path between the move and the put-back, the time it takes to read
/// one file; a program that stops then leaves it whole under the name it was moved to.
///
/// A file system that cannot exchange two files gets no save at all (see [`can_exchange`]).
pub(crate) fn write_atomic(path: &Path, bytes: &[u8], base: &str) -> Result<(), WriteError> {
    let temp = fill(path, bytes, Some(path))?;
    let result = can_exchange(path)
        .and_then(|()| still_holds(path, base))
        .and_then(|()| replace_aside(path, &temp, base));
    let _ = fs::remove_file(&temp);
    result
}

/// The moving aside, the reading of what was moved, and the putting in place or back.
fn replace_aside(path: &Path, temp: &Path, base: &str) -> Result<(), WriteError> {
    let aside = move_aside(path)?;
    match fs::read(&aside) {
        Ok(held) if hash(&held) == base => install(path, temp, &aside),
        Ok(_) => put_back(path, &aside).and(Err(WriteError::Changed)),
        Err(error) => put_back(path, &aside).and(Err(WriteError::Io(error))),
    }
}

/// Moves the file to a name of its own, taking whatever is at `path` at that instant.
fn move_aside(path: &Path) -> Result<PathBuf, WriteError> {
    for _ in 0..SCRATCH_TRIES {
        let aside = aside_name(path);
        match move_if_absent(path, &aside) {
            Ok(()) => return Ok(aside),
            Err(Errno::EXIST) => {}
            Err(error) => return Err(failed(error)),
        }
    }
    Err(WriteError::Io(io::Error::new(
        io::ErrorKind::AlreadyExists,
        "no free name to move the file to",
    )))
}

/// Puts the scratch copy in the place of the file that was moved aside, if nothing is there.
fn install(path: &Path, temp: &Path, aside: &Path) -> Result<(), WriteError> {
    match move_if_absent(temp, path) {
        Ok(()) => {
            let _ = fs::remove_file(aside);
            Ok(())
        }
        // A program made the file again while it was away: its file stays, and what was moved aside,
        // which holds the base, is not wanted any more.
        Err(Errno::EXIST) => {
            let _ = fs::remove_file(aside);
            Err(WriteError::Changed)
        }
        Err(error) => put_back(path, aside).and(Err(failed(error))),
    }
}

/// Puts what was moved aside back at `path`. If a file is there by now, it stays and what was moved
/// aside, which is another program's earlier version, is kept under its name and not removed.
fn put_back(path: &Path, aside: &Path) -> Result<(), WriteError> {
    match move_if_absent(aside, path) {
        Ok(()) | Err(Errno::EXIST) => Ok(()),
        Err(error) => Err(failed(error)),
    }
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
