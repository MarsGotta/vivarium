//! Whole checks use a silent local clock in place of the system voice.

use std::{
    cell::RefCell,
    sync::{
        Arc,
        atomic::{AtomicU8, Ordering},
    },
    thread,
    time::Duration,
};

use serde_json::{Value, json};
use vivarium_engine::{Engine, EngineError, SpeechControl, SpeechEvent, SpeechPhase, SpeechVoice};

const PLAYING: u8 = 0;
const PAUSED: u8 = 1;
const STOPPED: u8 = 2;

thread_local! {
    static ACTIVE: RefCell<Option<(u32, Arc<AtomicU8>)>> = const { RefCell::new(None) };
}

pub(super) fn enabled() -> bool {
    std::env::var("VIVARIUM_DEBUG_LISTEN").as_deref() == Ok("fake")
}

/// Exercises the installed synthesizer and its callbacks without sending sound to the speakers.
pub(super) fn mute_system_voice() -> bool {
    std::env::var("VIVARIUM_DEBUG_LISTEN").as_deref() == Ok("muted")
}

pub(super) fn trace_enabled() -> bool {
    std::env::var("VIVARIUM_DEBUG_LISTEN_TRACE").as_deref() == Ok("1")
}

pub(super) fn trace(event: Value) {
    if trace_enabled() {
        eprintln!("vivarium-listen-test {event}");
    }
}

pub(super) fn voices() -> Vec<SpeechVoice> {
    let mut list = vec![
        ("test.monica", "Mónica", "es-ES"),
        ("test.jorge", "Jorge", "es-ES"),
    ];
    // A check stands for the author downloading another voice in System Settings by creating this file.
    if std::env::var_os("VIVARIUM_DEBUG_LISTEN_MORE")
        .is_some_and(|file| std::path::Path::new(&file).exists())
    {
        list.push(("test.paulina", "Paulina", "es-MX"));
    }
    list.into_iter()
        .map(|(id, name, language)| SpeechVoice {
            id: id.into(),
            name: name.into(),
            language: language.into(),
        })
        .collect()
}

fn run(engine: Engine, id: u32, state: Arc<AtomicU8>) {
    engine.report_speech(SpeechEvent {
        id,
        phase: SpeechPhase::Started,
    });
    let mut ticks = 36;
    while ticks > 0 {
        thread::sleep(Duration::from_millis(25));
        match state.load(Ordering::Relaxed) {
            STOPPED => return,
            PAUSED => {}
            _ => ticks -= 1,
        }
    }
    engine.report_speech(SpeechEvent {
        id,
        phase: SpeechPhase::Finished,
    });
}

pub(super) fn control(engine: &Engine, control: SpeechControl) -> Result<(), EngineError> {
    ACTIVE.with_borrow_mut(|active| {
        let (id, value) = match control {
            SpeechControl::Speak { id, text, voice, speed } => {
                trace(json!({ "phase": "started", "id": id, "text": text, "voice": voice, "speed": speed }));
                if let Some((_, previous)) = active.take() {
                    previous.store(STOPPED, Ordering::Relaxed);
                }
                let state = Arc::new(AtomicU8::new(PLAYING));
                let for_thread = state.clone();
                let engine = engine.clone();
                thread::Builder::new()
                    .name("silent-speech".into())
                    .spawn(move || run(engine, id, for_thread))?;
                *active = Some((id, state));
                return Ok(());
            }
            SpeechControl::Pause { id } => (id, PAUSED),
            SpeechControl::Resume { id } => (id, PLAYING),
            SpeechControl::Stop { id } => (id, STOPPED),
        };
        if let Some((_, state)) = active.as_ref().filter(|(current, _)| *current == id) {
            state.store(value, Ordering::Relaxed);
        }
        Ok(())
    })
}
