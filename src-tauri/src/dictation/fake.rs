//! Whole checks use a recognizer that returns fixed text, so that the journeys run with no microphone and
//! no model weights. The model's download, its place on disk and the rest of a dictation are the real ones.

use std::{
    path::PathBuf,
    sync::mpsc::Receiver,
    thread,
    time::{Duration, Instant},
};

use serde_json::{Value, json};
use vivarium_engine::{DictationEvent, DictationFailure, Engine, ModelManifest};

use super::{hand_over, hear};

pub(super) enum Mode {
    /// The microphone gives fixed words. When it is unplugged, that is half a second after it opens.
    Words { text: String, unplugged: bool },
    /// macOS refuses the microphone.
    Denied,
}

pub(super) fn mode() -> Option<Mode> {
    match std::env::var("VIVARIUM_DEBUG_DICTATION").as_deref() {
        Ok(mode @ ("fake" | "unplugged")) => Some(Mode::Words {
            text: std::env::var("VIVARIUM_DEBUG_DICTATION_TEXT")
                .unwrap_or_else(|_| "Esto lo dicté sin teclado.".into()),
            unplugged: mode == "unplugged",
        }),
        Ok("denied") => Some(Mode::Denied),
        _ => None,
    }
}

/// Where the checks keep the model instead of the app's data folder, so that a launch can start with it.
pub(super) fn folder() -> Option<PathBuf> {
    std::env::var_os("VIVARIUM_DEBUG_DICTATION_DIR").map(PathBuf::from)
}

/// A small model served by the check, in place of the real one.
pub(super) fn manifest() -> Option<ModelManifest> {
    let file = std::env::var_os("VIVARIUM_DEBUG_DICTATION_MANIFEST")?;
    serde_json::from_slice(&std::fs::read(file).ok()?).ok()
}

fn trace(event: &Value) {
    if std::env::var("VIVARIUM_DEBUG_DICTATION_TRACE").as_deref() == Ok("1") {
        eprintln!("vivarium-dictation-test {event}");
    }
}

pub(super) fn session(engine: &Engine, mode: Mode, stop: &Receiver<()>) {
    match mode {
        Mode::Denied => {
            trace(&json!({ "phase": "denied" }));
            engine.report_dictation(DictationEvent::Failed {
                reason: DictationFailure::PermissionDenied,
            });
        }
        Mode::Words { text, unplugged } => {
            trace(&json!({ "phase": "listening" }));
            // A steady voice, so that a check can see the level move without a microphone.
            let mut step = 0u8;
            let level = || {
                step = step.wrapping_add(1);
                0.2 + f32::from(step % 5) * 0.15
            };
            let opened = Instant::now();
            let cut = hear(engine, stop, level, || {
                unplugged && opened.elapsed() > Duration::from_millis(500)
            });
            trace(&json!({ "phase": "transcribing" }));
            engine.report_dictation(DictationEvent::Transcribing);
            thread::sleep(Duration::from_millis(150));
            trace(&json!({ "phase": "text", "text": text }));
            hand_over(engine, Some(text), cut);
        }
    }
}
