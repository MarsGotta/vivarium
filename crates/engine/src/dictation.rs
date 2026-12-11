//! Local dictation, as far as the engine knows it: the model the author downloads when they ask, where
//! that download stands on disk, and how it resumes. The microphone, the recognizer and the HTTP transport
//! are adapters in the app; this module only decides what is on disk and what is true of it.
//!
//! The model lives in the app's own data folder, never in the author's space, so none of this goes through
//! the store: the store is the one write path to the author's folder.

use std::{
    fs::{self, File, OpenOptions},
    io::{self, Read, Write},
    path::{Path, PathBuf},
    sync::atomic::{AtomicBool, Ordering},
};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use ts_rs::TS;

use crate::EngineError;

/// One file of the model: where it comes from, how long it is and the digest it must have.
#[derive(Clone, Debug, Deserialize)]
pub struct ModelFile {
    pub name: String,
    pub url: String,
    pub bytes: u32,
    pub sha256: String,
}

/// The files that make up the dictation model.
#[derive(Clone, Debug, Deserialize)]
pub struct ModelManifest {
    pub files: Vec<ModelFile>,
}

impl ModelManifest {
    /// The size of the whole model in bytes: what the card states before anything is downloaded.
    #[must_use]
    pub fn total(&self) -> u32 {
        self.files.iter().map(|file| file.bytes).sum()
    }
}

/// Where the dictation model stands.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum DictationModel {
    /// Nothing has been downloaded.
    #[serde(rename_all = "camelCase")]
    Absent { total: u32 },
    /// A download was started and is not running: it was interrupted or paused.
    #[serde(rename_all = "camelCase")]
    Partial { received: u32, total: u32 },
    /// A download is running.
    #[serde(rename_all = "camelCase")]
    Downloading { received: u32, total: u32 },
    /// Every file is there and has been checked.
    #[serde(rename_all = "camelCase")]
    Ready { total: u32 },
}

/// Why a dictation did not produce text.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum DictationFailure {
    /// The model is not downloaded.
    NoModel,
    /// macOS did not give the microphone to the app.
    PermissionDenied,
    /// There is no microphone to listen to.
    NoMicrophone,
    /// Anything else.
    Failed,
}

/// What a dictation in progress reports. The text arrives once, when the author stops.
#[derive(Clone, Debug, Serialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum DictationEvent {
    /// The microphone is open.
    Listening,
    /// The author stopped and the recognizer is working on what they said.
    Transcribing,
    /// What was recognized, to be written into the field that was active.
    Text { text: String },
    /// The dictation ended without text.
    Failed { reason: DictationFailure },
}

/// How a download ended.
#[derive(Debug, PartialEq, Eq)]
pub enum DownloadEnd {
    Finished,
    Stopped,
}

/// A body opened at `from`: where it really starts, which is zero when the server ignored the range.
pub struct Opened {
    pub body: Box<dyn Read>,
    pub from: u32,
}

/// The way bytes are fetched. The app implements it with HTTP; tests with memory.
pub trait Transport {
    /// Opens `url` from byte `from` on.
    ///
    /// # Errors
    /// When the connection or the request fails.
    fn open(&self, url: &str, from: u32) -> io::Result<Opened>;
}

const CHUNK: usize = 256 * 1024;
const PART: &str = "part";

fn final_path(dir: &Path, file: &ModelFile) -> PathBuf {
    dir.join(&file.name)
}

fn part_path(dir: &Path, file: &ModelFile) -> PathBuf {
    dir.join(format!("{}.{PART}", file.name))
}

fn length(path: &Path) -> u32 {
    fs::metadata(path).map_or(0, |meta| u32::try_from(meta.len()).unwrap_or(u32::MAX))
}

/// Where the model stands on disk. A file counts as received once it is complete and checked (it has its
/// final name), and a partial one by the bytes already written.
#[must_use]
pub fn model_status(dir: &Path, manifest: &ModelManifest) -> DictationModel {
    let total = manifest.total();
    let mut received = 0u32;
    let mut complete = true;
    for file in &manifest.files {
        let done = length(&final_path(dir, file));
        if done == file.bytes {
            received += done;
        } else {
            complete = false;
            received += length(&part_path(dir, file)).min(file.bytes);
        }
    }
    if complete {
        DictationModel::Ready { total }
    } else if received > 0 {
        DictationModel::Partial { received, total }
    } else {
        DictationModel::Absent { total }
    }
}

/// The paths of the model's files, when it is ready.
#[must_use]
pub fn model_files(dir: &Path, manifest: &ModelManifest) -> Option<Vec<PathBuf>> {
    matches!(model_status(dir, manifest), DictationModel::Ready { .. }).then(|| {
        manifest
            .files
            .iter()
            .map(|file| final_path(dir, file))
            .collect()
    })
}

/// Whether every file of the model has the digest the manifest pins. A download checks each file as it
/// arrives; this checks them again from disk, for a model that was altered or damaged afterwards.
#[must_use]
pub fn verify_model(dir: &Path, manifest: &ModelManifest) -> bool {
    manifest.files.iter().all(|file| {
        hash_file(&final_path(dir, file))
            .is_ok_and(|found| found == file.sha256.to_ascii_lowercase())
    })
}

/// Deletes the model, partial or whole.
///
/// # Errors
/// When the folder cannot be removed.
pub fn delete_model(dir: &Path) -> Result<(), EngineError> {
    match fs::remove_dir_all(dir) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error.into()),
        _ => Ok(()),
    }
}

/// Downloads what is missing, continuing every partial file from the bytes it already holds, checking each
/// file against its digest before it takes its final name. `received` is told the bytes held so far
/// (partial and complete files together); `stop` ends the download between two reads, keeping what arrived.
///
/// # Errors
/// When the connection fails (the partial files stay, so the next call resumes), a file is not what the
/// manifest says or the disk refuses a write.
pub fn download_model(
    dir: &Path,
    manifest: &ModelManifest,
    transport: &dyn Transport,
    stop: &AtomicBool,
    received: &mut dyn FnMut(u32),
) -> Result<DownloadEnd, EngineError> {
    fs::create_dir_all(dir)?;
    let mut held = 0u32;
    for file in &manifest.files {
        let target = final_path(dir, file);
        if length(&target) != file.bytes {
            let part = part_path(dir, file);
            let arrived = |bytes: u32| received(held + bytes);
            if fetch(file, &part, transport, stop, arrived)? == DownloadEnd::Stopped {
                return Ok(DownloadEnd::Stopped);
            }
            if hash_file(&part)? != file.sha256.to_ascii_lowercase() {
                fs::remove_file(&part)?;
                return Err(EngineError::Invalid(format!(
                    "{} is not the file expected",
                    file.name
                )));
            }
            fs::rename(&part, &target)?;
        }
        held += file.bytes;
        received(held);
    }
    Ok(DownloadEnd::Finished)
}

/// Brings `part` to the length of `file`, from the bytes it already holds.
fn fetch(
    file: &ModelFile,
    part: &Path,
    transport: &dyn Transport,
    stop: &AtomicBool,
    arrived: impl FnMut(u32),
) -> Result<DownloadEnd, EngineError> {
    let mut have = length(part);
    if have > file.bytes {
        fs::remove_file(part)?;
        have = 0;
    }
    if have == file.bytes {
        return Ok(DownloadEnd::Finished);
    }
    let opened = transport.open(&file.url, have)?;
    if opened.from != have && opened.from != 0 {
        return Err(EngineError::Io(
            "the server answered from another place".into(),
        ));
    }
    // A server that started the file over leaves nothing of the bytes held.
    let out = if opened.from == 0 {
        File::create(part)?
    } else {
        OpenOptions::new().append(true).open(part)?
    };
    append(out, opened.body, opened.from, file.bytes, stop, arrived)
}

/// Writes the body after the `have` bytes the file holds, until it holds `bytes`.
fn append(
    mut out: File,
    mut body: Box<dyn Read>,
    mut have: u32,
    bytes: u32,
    stop: &AtomicBool,
    mut arrived: impl FnMut(u32),
) -> Result<DownloadEnd, EngineError> {
    let mut buffer = vec![0; CHUNK];
    let mut stopped = false;
    while have < bytes {
        stopped = stop.load(Ordering::Relaxed);
        let count = if stopped { 0 } else { body.read(&mut buffer)? };
        if count == 0 {
            break;
        }
        let kept = count.min((bytes - have) as usize);
        out.write_all(&buffer[..kept])?;
        have += u32::try_from(kept).unwrap_or(0);
        arrived(have);
    }
    out.flush()?;
    if have == bytes {
        Ok(DownloadEnd::Finished)
    } else if stopped {
        Ok(DownloadEnd::Stopped)
    } else {
        Err(EngineError::Io(
            "the download ended before the file did".into(),
        ))
    }
}

fn hash_file(path: &Path) -> io::Result<String> {
    let mut file = File::open(path)?;
    let mut digest = Sha256::new();
    let mut buffer = vec![0; CHUNK];
    loop {
        let count = file.read(&mut buffer)?;
        if count == 0 {
            break;
        }
        digest.update(&buffer[..count]);
    }
    Ok(digest
        .finalize()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect())
}

#[cfg(test)]
mod tests {
    use std::{cell::RefCell, io::Cursor};

    use super::*;

    struct Memory {
        content: Vec<u8>,
        // Bytes served in total before the connection drops, once.
        cut: RefCell<Option<usize>>,
        ranges: RefCell<Vec<u32>>,
        ignore_range: bool,
    }

    struct Cut(Cursor<Vec<u8>>);

    impl Read for Cut {
        fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
            let count = self.0.read(buffer)?;
            if count == 0 {
                return Err(io::ErrorKind::ConnectionReset.into());
            }
            Ok(count)
        }
    }

    impl Transport for Memory {
        fn open(&self, _url: &str, from: u32) -> io::Result<Opened> {
            self.ranges.borrow_mut().push(from);
            let from = if self.ignore_range { 0 } else { from };
            let mut rest = self.content[from as usize..].to_vec();
            if let Some(cut) = self.cut.borrow_mut().take() {
                rest.truncate(cut);
                return Ok(Opened {
                    body: Box::new(Cut(Cursor::new(rest))),
                    from,
                });
            }
            Ok(Opened {
                body: Box::new(Cursor::new(rest)),
                from,
            })
        }
    }

    fn manifest(content: &[u8]) -> ModelManifest {
        let digest: String = Sha256::digest(content)
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect();
        ModelManifest {
            files: vec![ModelFile {
                name: "model.onnx".into(),
                url: "http://localhost/model.onnx".into(),
                bytes: u32::try_from(content.len()).unwrap_or(0),
                sha256: digest,
            }],
        }
    }

    fn memory(content: &[u8], cut: Option<usize>, ignore_range: bool) -> Memory {
        Memory {
            content: content.to_vec(),
            cut: RefCell::new(cut),
            ranges: RefCell::new(Vec::new()),
            ignore_range,
        }
    }

    fn sample() -> Vec<u8> {
        (0..700_000u32)
            .map(|n| u8::try_from(n % 251).unwrap_or(0))
            .collect()
    }

    #[test]
    fn nothing_is_downloaded_until_asked() {
        let dir = tempfile::tempdir().unwrap_or_else(|_| unreachable!());
        let content = sample();
        let manifest = manifest(&content);
        assert_eq!(
            model_status(&dir.path().join("none"), &manifest),
            DictationModel::Absent { total: 700_000 }
        );
    }

    #[test]
    fn an_interrupted_download_resumes_from_what_it_holds() {
        let dir = tempfile::tempdir().unwrap_or_else(|_| unreachable!());
        let content = sample();
        let manifest = manifest(&content);
        let first = memory(&content, Some(300_000), false);
        let stop = AtomicBool::new(false);
        let outcome = download_model(dir.path(), &manifest, &first, &stop, &mut |_| {});
        assert!(outcome.is_err());
        let DictationModel::Partial { received, total } = model_status(dir.path(), &manifest)
        else {
            unreachable!("the model is partial after the cut");
        };
        assert_eq!(total, 700_000);
        assert_eq!(received, 300_000);
        let second = memory(&content, None, false);
        let end = download_model(dir.path(), &manifest, &second, &stop, &mut |_| {});
        assert_eq!(end.ok(), Some(DownloadEnd::Finished));
        assert_eq!(*second.ranges.borrow(), vec![300_000]);
        assert_eq!(
            model_status(dir.path(), &manifest),
            DictationModel::Ready { total: 700_000 }
        );
        assert_eq!(fs::read(dir.path().join("model.onnx")).ok(), Some(content));
    }

    #[test]
    fn a_model_altered_on_disk_does_not_verify() {
        let dir = tempfile::tempdir().unwrap_or_else(|_| unreachable!());
        let content = sample();
        let manifest = manifest(&content);
        let stop = AtomicBool::new(false);
        let transport = memory(&content, None, false);
        assert!(download_model(dir.path(), &manifest, &transport, &stop, &mut |_| {}).is_ok());
        assert!(verify_model(dir.path(), &manifest));
        let mut altered = content.clone();
        altered[1_000] ^= 1;
        assert!(fs::write(dir.path().join("model.onnx"), altered).is_ok());
        // The length still says the model is ready; only the digest tells it apart.
        assert!(matches!(
            model_status(dir.path(), &manifest),
            DictationModel::Ready { .. }
        ));
        assert!(!verify_model(dir.path(), &manifest));
    }

    #[test]
    fn a_server_that_ignores_the_range_restarts_the_file() {
        let dir = tempfile::tempdir().unwrap_or_else(|_| unreachable!());
        let content = sample();
        let manifest = manifest(&content);
        let stop = AtomicBool::new(false);
        let first = memory(&content, Some(100_000), true);
        assert!(download_model(dir.path(), &manifest, &first, &stop, &mut |_| {}).is_err());
        let second = memory(&content, None, true);
        let end = download_model(dir.path(), &manifest, &second, &stop, &mut |_| {});
        assert_eq!(end.ok(), Some(DownloadEnd::Finished));
        assert_eq!(
            model_status(dir.path(), &manifest),
            DictationModel::Ready { total: 700_000 }
        );
    }

    #[test]
    fn stopping_keeps_what_arrived_and_a_bad_digest_is_refused() {
        let dir = tempfile::tempdir().unwrap_or_else(|_| unreachable!());
        let content = sample();
        let mut manifest = manifest(&content);
        let transport = memory(&content, None, false);
        let stop = AtomicBool::new(false);
        let stopping = &stop;
        let end = download_model(dir.path(), &manifest, &transport, &stop, &mut |held| {
            if held > 0 {
                stopping.store(true, Ordering::Relaxed);
            }
        });
        assert_eq!(end.ok(), Some(DownloadEnd::Stopped));
        assert!(matches!(
            model_status(dir.path(), &manifest),
            DictationModel::Partial { .. }
        ));
        stop.store(false, Ordering::Relaxed);
        manifest.files[0].sha256 = "0".repeat(64);
        let refused = download_model(
            dir.path(),
            &manifest,
            &memory(&content, None, false),
            &stop,
            &mut |_| {},
        );
        assert!(matches!(refused, Err(EngineError::Invalid(_))));
        assert_eq!(
            model_status(dir.path(), &manifest),
            DictationModel::Absent { total: 700_000 }
        );
    }
}
