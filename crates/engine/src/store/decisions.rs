use std::fs::File;
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::os::unix::fs::MetadataExt;
use std::path::Path;
use std::sync::{Mutex, PoisonError};

use rustix::fs::{FlockOperation, Mode, OFlags, flock, mkdirat, open, openat};
use rustix::io::Errno;
use serde::Serialize;

use super::SavedFile;

static APPENDS: Mutex<()> = Mutex::new(());

#[derive(Serialize)]
pub(crate) struct Decision<'a> {
    pub(crate) date: &'a str,
    pub(crate) branch: &'a str,
    #[serde(flatten)]
    pub(crate) action: Action,
}

#[derive(Serialize)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub(crate) enum Action {
    Copy,
    Check {
        norm_warnings: usize,
        consistency: bool,
    },
}

/// Appends a complete record while holding the file lock shared by all Vivarium log writers.
pub(super) fn append(work_path: &Path, decision: &Decision<'_>) -> io::Result<SavedFile> {
    let _append = APPENDS.lock().unwrap_or_else(PoisonError::into_inner);
    let mut file = open_log(work_path)?;
    lock_file(&file)?;
    let bytes = append_line(&mut file, serde_json::to_vec(decision)?)?;
    Ok(SavedFile::new(
        &work_path.join(".vivarium/decisions.jsonl"),
        bytes,
    ))
}

fn open_log(work_path: &Path) -> io::Result<File> {
    let flags = OFlags::RDONLY | OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC;
    let work = open(work_path, flags, Mode::empty())?;
    match mkdirat(&work, ".vivarium", Mode::from_raw_mode(0o700)) {
        Ok(()) | Err(Errno::EXIST) => {}
        Err(error) => return Err(error.into()),
    }
    let dir = openat(&work, ".vivarium", flags, Mode::empty())?;
    let file_flags = OFlags::RDWR
        | OFlags::CREATE
        | OFlags::APPEND
        | OFlags::NOFOLLOW
        | OFlags::NONBLOCK
        | OFlags::CLOEXEC;
    let file = File::from(openat(
        &dir,
        "decisions.jsonl",
        file_flags,
        Mode::from_raw_mode(0o600),
    )?);
    let metadata = file.metadata()?;
    if !metadata.is_file() || metadata.nlink() != 1 {
        return Err(io::Error::other(
            "the decision log is not a regular file owned by the work",
        ));
    }
    Ok(file)
}

fn lock_file(file: &File) -> io::Result<()> {
    loop {
        // Wait for other processes using the same advisory lock.
        match flock(file, FlockOperation::LockExclusive) {
            Ok(()) => return Ok(()),
            Err(Errno::INTR) => {}
            Err(error) => return Err(error.into()),
        }
    }
}

fn append_line(file: &mut File, mut line: Vec<u8>) -> io::Result<Vec<u8>> {
    let mut bytes = Vec::new();
    file.seek(SeekFrom::Start(0))?;
    file.read_to_end(&mut bytes)?;
    if bytes.last().is_some_and(|last| *last != b'\n') {
        line.insert(0, b'\n');
    }
    line.push(b'\n');
    file.write_all(&line)?;
    file.sync_data()?;
    bytes.extend(line);
    Ok(bytes)
}

#[cfg(test)]
mod tests {
    use std::{fs, sync::Barrier, thread};

    use super::*;

    #[test]
    fn overlapping_checks_all_append_a_record() -> io::Result<()> {
        const CHECKS: usize = 8;
        let work = tempfile::tempdir()?;
        let ready = Barrier::new(CHECKS);
        thread::scope(|scope| {
            let writers = (0..CHECKS)
                .map(|norm_warnings| {
                    let (ready, path) = (&ready, work.path());
                    scope.spawn(move || {
                        ready.wait();
                        append(
                            path,
                            &Decision {
                                date: "2026-12-09",
                                branch: "branches/part-2.md",
                                action: Action::Check {
                                    norm_warnings,
                                    consistency: false,
                                },
                            },
                        )
                    })
                })
                .collect::<Vec<_>>();
            for writer in writers {
                writer
                    .join()
                    .map_err(|_| io::Error::other("writer panicked"))??;
            }
            Ok::<_, io::Error>(())
        })?;
        let contents = fs::read_to_string(work.path().join(".vivarium/decisions.jsonl"))?;
        let mut counts = contents
            .lines()
            .map(|line| {
                Ok(serde_json::from_str::<serde_json::Value>(line)?["normWarnings"].clone())
            })
            .collect::<Result<Vec<_>, serde_json::Error>>()?;
        counts.sort_by_key(serde_json::Value::as_u64);
        assert_eq!(
            counts,
            (0..CHECKS).map(serde_json::Value::from).collect::<Vec<_>>()
        );
        Ok(())
    }
}
