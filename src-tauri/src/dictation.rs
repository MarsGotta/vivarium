//! The dictation adapters: the model's download over HTTPS into the app's own data folder, the microphone
//! and the Parakeet recognizer. What is true of the model on disk is the engine's; this module only moves
//! bytes, listens and recognizes. The audio lives in memory until the recognizer has read it.

use std::{
    path::{Path, PathBuf},
    sync::{
        Arc, Mutex, MutexGuard,
        atomic::{AtomicBool, AtomicU32, Ordering},
        mpsc::{self, Receiver, Sender},
    },
    thread,
    time::{Duration, Instant},
};

use vivarium_engine::{
    DictationEvent, DictationFailure, DictationModel, Engine, EngineError, ModelFile,
    ModelManifest, delete_model, download_model, model_files, model_status, verify_model,
};

#[cfg(debug_assertions)]
mod fake;
mod http;
mod microphone;
mod permission;
mod recognizer;

// The int8 export of nvidia/parakeet-tdt-0.6b-v3 that sherpa-onnx publishes (CC BY 4.0), pinned to a
// revision of its repository, with the length and SHA-256 of every file.
const REVISION: &str = "ed5d745623472f97cfc2e6c2916ee248798fc5a8";
const FILES: [(&str, u32, &str); 4] = [
    (
        "encoder.int8.onnx",
        652_282_294,
        "1afbe69c1ffdabee94755f42e4daf1d93549131a3da11356bda84fcef0f2c479",
    ),
    (
        "decoder.int8.onnx",
        11_845_274,
        "0222a86147299d4dee90edf95b6d13827edb42ad8b7c9cf0b2582f030937c0b5",
    ),
    (
        "joiner.int8.onnx",
        6_355_277,
        "cbd02f3696e9944970111fb439d9c3fd365a80374565f13f2b9c7007d253fc98",
    ),
    (
        "tokens.txt",
        93_939,
        "d58544679ea4bc6ac563d1f545eb7d474bd6cfa467f0a6e2c1dc1c7d37e3c35d",
    ),
];

fn parakeet() -> ModelManifest {
    ModelManifest {
        files: FILES
            .iter()
            .map(|&(name, bytes, sha256)| ModelFile {
                name: name.into(),
                url: format!(
                    "https://huggingface.co/csukuangfj/sherpa-onnx-nemo-parakeet-tdt-0.6b-v3-int8/resolve/{REVISION}/{name}"
                ),
                bytes,
                sha256: sha256.into(),
            })
            .collect(),
    }
}

struct Download {
    stop: Arc<AtomicBool>,
    received: Arc<AtomicU32>,
}

#[derive(Default)]
struct State {
    download: Option<Download>,
    session: Option<Sender<()>>,
}

struct Inner {
    folder: PathBuf,
    manifest: ModelManifest,
    /// Whether the download may use plain HTTP: only a debug build whose checks serve their own small model.
    plain_http: bool,
    /// Set while the model is being deleted, so that no download starts under the deletion.
    removing: AtomicBool,
    /// Whether the model's files were checked against their digests in this run.
    verified: AtomicBool,
    state: Mutex<State>,
}

/// The dictation the app holds: the model's place and what is running now.
#[derive(Clone)]
pub(crate) struct Dictation(Arc<Inner>);

impl Dictation {
    /// `data` is the app's own data folder.
    pub(crate) fn new(data: &Path) -> Self {
        let folder = data.join("dictation").join(&REVISION[..8]);
        let manifest = parakeet();
        #[cfg(debug_assertions)]
        let (folder, manifest, plain_http) = {
            let served = fake::manifest();
            (
                fake::folder().unwrap_or(folder),
                served.clone().unwrap_or(manifest),
                served.is_some(),
            )
        };
        #[cfg(not(debug_assertions))]
        let plain_http = false;
        Self(Arc::new(Inner {
            folder,
            manifest,
            plain_http,
            removing: AtomicBool::new(false),
            verified: AtomicBool::new(false),
            state: Mutex::new(State::default()),
        }))
    }

    fn state(&self) -> MutexGuard<'_, State> {
        self.0
            .state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    /// Where the model stands, a running download included.
    pub(crate) fn model(&self) -> DictationModel {
        if let Some(download) = &self.state().download {
            return DictationModel::Downloading {
                received: download.received.load(Ordering::Relaxed),
                total: self.0.manifest.total(),
            };
        }
        model_status(&self.0.folder, &self.0.manifest)
    }

    /// Starts downloading what is missing, or continues from the bytes already held.
    pub(crate) fn download(&self, engine: &Engine) {
        let mut state = self.state();
        if state.download.is_some() || self.0.removing.load(Ordering::Acquire) {
            return;
        }
        self.0.verified.store(false, Ordering::Release);
        let stop = Arc::new(AtomicBool::new(false));
        let received = Arc::new(AtomicU32::new(0));
        state.download = Some(Download {
            stop: Arc::clone(&stop),
            received: Arc::clone(&received),
        });
        drop(state);
        let this = self.clone();
        let engine = engine.clone();
        thread::spawn(move || {
            let total = this.0.manifest.total();
            if let DictationModel::Partial { received: held, .. } =
                model_status(&this.0.folder, &this.0.manifest)
            {
                received.store(held, Ordering::Relaxed);
            }
            engine.report_dictation_model(DictationModel::Downloading {
                received: received.load(Ordering::Relaxed),
                total,
            });
            let mut last = Instant::now();
            let ended = download_model(
                &this.0.folder,
                &this.0.manifest,
                &http::Http::new(!this.0.plain_http),
                &stop,
                &mut |held| {
                    received.store(held, Ordering::Relaxed);
                    if last.elapsed() >= Duration::from_millis(200) {
                        last = Instant::now();
                        engine.report_dictation_model(DictationModel::Downloading {
                            received: held,
                            total,
                        });
                    }
                },
            );
            this.state().download = None;
            if let Err(error) = ended {
                eprintln!("The dictation model could not be downloaded: {error}");
            }
            engine.report_dictation_model(model_status(&this.0.folder, &this.0.manifest));
        });
    }

    /// Stops a running download, keeping the bytes already received.
    pub(crate) fn pause(&self) {
        if let Some(download) = &self.state().download {
            download.stop.store(true, Ordering::Relaxed);
        }
    }

    /// Deletes the model, partial or whole. A running download is stopped first and waited for, because
    /// its thread writes the `.part` file until it ends: a stalled read ends at the transport's timeout.
    pub(crate) fn remove(&self, engine: &Engine) -> Result<(), EngineError> {
        self.0.removing.store(true, Ordering::Release);
        let deleted = if self.stop_download() {
            self.0.verified.store(false, Ordering::Release);
            delete_model(&self.0.folder)
        } else {
            Err(EngineError::Io(
                "the download is still stopping; try again in a moment".into(),
            ))
        };
        self.0.removing.store(false, Ordering::Release);
        engine.report_dictation_model(self.model());
        deleted
    }

    /// Stops the running download, if any, and waits until its thread has ended.
    fn stop_download(&self) -> bool {
        self.pause();
        let deadline = Instant::now() + Duration::from_secs(60);
        while self.state().download.is_some() {
            if Instant::now() >= deadline {
                return false;
            }
            thread::sleep(Duration::from_millis(25));
        }
        true
    }

    /// Checks the model's files against their digests, once in each run, before the first load. A model
    /// that does not match is deleted, so that the card offers it again.
    fn verified(&self, engine: &Engine) -> bool {
        if self.0.verified.load(Ordering::Acquire) {
            return true;
        }
        if verify_model(&self.0.folder, &self.0.manifest) {
            self.0.verified.store(true, Ordering::Release);
            return true;
        }
        eprintln!("The dictation model on disk is not the one expected; it was deleted.");
        if delete_model(&self.0.folder).is_err() {
            crate::record::gave_up("dictation", "bad-model-not-deleted");
        }
        engine.report_dictation_model(self.model());
        false
    }

    /// Starts listening, or tells the engine why it cannot. Refused while a session is still on: no event would answer this
    /// one, and whoever asked would wait for it for good.
    pub(crate) fn start(&self, engine: &Engine) -> Result<(), EngineError> {
        let Some(files) = model_files(&self.0.folder, &self.0.manifest) else {
            engine.report_dictation(DictationEvent::Failed {
                reason: DictationFailure::NoModel,
            });
            return Ok(());
        };
        let (stop, heard) = mpsc::channel();
        {
            let mut state = self.state();
            if state.session.is_some() {
                return Err(EngineError::Busy);
            }
            state.session = Some(stop);
        }
        let this = self.clone();
        let engine = engine.clone();
        thread::spawn(move || {
            if this.verified(&engine) {
                listen(&engine, &files, &heard);
            } else {
                engine.report_dictation(DictationEvent::Failed {
                    reason: DictationFailure::NoModel,
                });
            }
            this.state().session = None;
        });
        Ok(())
    }

    /// Ends the listening: the recognizer then reads what was heard and the text arrives as an event.
    pub(crate) fn stop(&self) {
        if let Some(session) = &self.state().session {
            let _ = session.send(());
        }
    }
}

fn listen(engine: &Engine, files: &[PathBuf], stop: &Receiver<()>) {
    #[cfg(debug_assertions)]
    if let Some(mode) = fake::mode() {
        fake::session(engine, mode, stop);
        return;
    }
    let failed = |reason| engine.report_dictation(DictationEvent::Failed { reason });
    if let Err(reason) = permission::ensure() {
        failed(reason);
        return;
    }
    let capture = match microphone::open() {
        Ok(capture) => capture,
        Err(reason) => {
            failed(reason);
            return;
        }
    };
    let cut = hear(engine, stop, || capture.level(), || capture.ended());
    let (samples, rate) = capture.finish();
    engine.report_dictation(DictationEvent::Transcribing);
    hand_over(engine, recognizer::transcribe(files, &samples, rate), cut);
}

/// Listens until the author stops, telling how loud she sounds, or until the microphone ends by itself, which is true.
fn hear(
    engine: &Engine,
    stop: &Receiver<()>,
    mut level: impl FnMut() -> f32,
    ended: impl Fn() -> bool,
) -> bool {
    engine.report_dictation(DictationEvent::Listening);
    while let Err(mpsc::RecvTimeoutError::Timeout) = stop.recv_timeout(Duration::from_millis(100)) {
        if ended() {
            return true;
        }
        engine.report_dictation(DictationEvent::Level { level: level() });
    }
    false
}

/// Hands over the text that was recognized. When the microphone ended before she did, she is told that what she said after is not in it.
fn hand_over(engine: &Engine, text: Option<String>, cut: bool) {
    let Some(text) = text.filter(|text| !cut || !text.is_empty()) else {
        engine.report_dictation(DictationEvent::Failed {
            reason: DictationFailure::Failed,
        });
        return;
    };
    if cut {
        engine.report_dictation(DictationEvent::MicrophoneEnded);
    }
    engine.report_dictation(DictationEvent::Text { text });
}
