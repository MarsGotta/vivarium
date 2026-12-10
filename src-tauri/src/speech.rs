//! The native playback adapter. Every request is one utterance, so macOS marks sentence boundaries
//! directly and the editor can supply its latest text before playback continues.

use vivarium_engine::{Engine, EngineError, SpeechControl, SpeechVoice};

#[cfg(debug_assertions)]
mod fake;
#[cfg(target_os = "macos")]
mod mac;

pub(crate) fn voices() -> Result<Vec<SpeechVoice>, EngineError> {
    #[cfg(debug_assertions)]
    if fake::enabled() {
        return Ok(fake::voices());
    }
    #[cfg(target_os = "macos")]
    return mac::voices();

    #[cfg(not(target_os = "macos"))]
    Ok(Vec::new())
}

pub(crate) fn control(engine: &Engine, control: SpeechControl) -> Result<(), EngineError> {
    #[cfg(debug_assertions)]
    if fake::enabled() {
        return fake::control(engine, control);
    }
    #[cfg(target_os = "macos")]
    return mac::control(engine, control);

    #[cfg(not(target_os = "macos"))]
    {
        let _ = (engine, control);
        Err(EngineError::Io("speech requires macOS".into()))
    }
}
