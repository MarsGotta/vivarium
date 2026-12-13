//! The Objective-C calls are confined to the main thread. The retained delegate can be called
//! by AVFoundation from another thread and only shares synchronized utterance data.
#![allow(unsafe_code)]

use std::cell::RefCell;
use std::sync::Mutex;

use objc2::rc::{Retained, autoreleasepool};
use objc2::runtime::{NSObject, NSObjectProtocol, ProtocolObject};
use objc2::{AnyThread, DefinedClass, MainThreadMarker, define_class, msg_send};
use objc2_avf_audio::{
    AVSpeechBoundary, AVSpeechSynthesisVoice, AVSpeechSynthesizer, AVSpeechSynthesizerDelegate,
    AVSpeechUtterance, AVSpeechUtteranceDefaultSpeechRate, AVSpeechUtteranceMaximumSpeechRate,
    AVSpeechUtteranceMinimumSpeechRate,
};
#[cfg(debug_assertions)]
use objc2_foundation::NSRange;
use objc2_foundation::NSString;
use vivarium_engine::{Engine, EngineError, SpeechControl, SpeechEvent, SpeechPhase, SpeechVoice};

thread_local! {
    static SPEECH: RefCell<Option<SystemSpeech>> = const { RefCell::new(None) };
}

struct Pending {
    id: u32,
    utterance: usize,
}

struct Callbacks {
    engine: Engine,
    pending: Mutex<Option<Pending>>,
}

define_class!(
    #[unsafe(super(NSObject))]
    #[ivars = Callbacks]
    struct Delegate;

    unsafe impl NSObjectProtocol for Delegate {}

    unsafe impl AVSpeechSynthesizerDelegate for Delegate {
        #[unsafe(method(speechSynthesizer:didStartSpeechUtterance:))]
        fn started(&self, _: &AVSpeechSynthesizer, utterance: &AVSpeechUtterance) {
            self.report(utterance, SpeechPhase::Started);
        }

        #[cfg(debug_assertions)]
        #[unsafe(method(speechSynthesizer:willSpeakRangeOfSpeechString:utterance:))]
        fn speaking(&self, _: &AVSpeechSynthesizer, range: NSRange, utterance: &AVSpeechUtterance) {
            if range.location > 0 {
                self.trace_phase(utterance, "speaking");
            }
        }

        #[cfg(debug_assertions)]
        #[unsafe(method(speechSynthesizer:didPauseSpeechUtterance:))]
        fn paused(&self, _: &AVSpeechSynthesizer, utterance: &AVSpeechUtterance) {
            self.trace_phase(utterance, "paused");
        }

        #[cfg(debug_assertions)]
        #[unsafe(method(speechSynthesizer:didContinueSpeechUtterance:))]
        fn resumed(&self, _: &AVSpeechSynthesizer, utterance: &AVSpeechUtterance) {
            self.trace_phase(utterance, "resumed");
        }

        #[unsafe(method(speechSynthesizer:didFinishSpeechUtterance:))]
        fn finished(&self, _: &AVSpeechSynthesizer, utterance: &AVSpeechUtterance) {
            self.report(utterance, SpeechPhase::Finished);
        }

        #[unsafe(method(speechSynthesizer:didCancelSpeechUtterance:))]
        fn cancelled(&self, _: &AVSpeechSynthesizer, utterance: &AVSpeechUtterance) {
            self.report(utterance, SpeechPhase::Failed);
        }
    }
);

impl Delegate {
    fn new(engine: Engine) -> Retained<Self> {
        let allocated = Self::alloc().set_ivars(Callbacks {
            engine,
            pending: Mutex::new(None),
        });
        // SAFETY: Delegate inherits NSObject's initializer and its Rust ivars are initialized.
        unsafe { msg_send![super(allocated), init] }
    }

    fn report(&self, utterance: &AVSpeechUtterance, phase: SpeechPhase) {
        let mut pending = self
            .ivars()
            .pending
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let Some(current) = pending
            .as_ref()
            .filter(|item| item.utterance == address(utterance))
        else {
            return;
        };
        let id = current.id;
        #[cfg(debug_assertions)]
        if matches!(phase, SpeechPhase::Started) {
            trace_started(id, utterance);
        }
        if !matches!(phase, SpeechPhase::Started) {
            *pending = None;
        }
        self.ivars().engine.report_speech(SpeechEvent { id, phase });
    }

    fn pending(&self) -> std::sync::MutexGuard<'_, Option<Pending>> {
        self.ivars()
            .pending
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    #[cfg(debug_assertions)]
    fn trace_phase(&self, utterance: &AVSpeechUtterance, phase: &str) {
        if let Some(current) = self
            .pending()
            .as_ref()
            .filter(|item| item.utterance == address(utterance))
        {
            super::fake::trace(serde_json::json!({ "phase": phase, "id": current.id }));
        }
    }
}

#[cfg(debug_assertions)]
fn trace_started(id: u32, utterance: &AVSpeechUtterance) {
    if !super::fake::mute_system_voice() || !super::fake::trace_enabled() {
        return;
    }
    // SAFETY: this delegate observes the configured utterance during delivery of didStart.
    unsafe {
        let text = utterance.speechString().to_string();
        let voice = utterance
            .voice()
            .map(|voice| voice.identifier().to_string());
        let speed = utterance.rate() / AVSpeechUtteranceDefaultSpeechRate;
        super::fake::trace(
            serde_json::json!({ "phase": "started", "id": id, "text": text, "voice": voice, "speed": speed }),
        );
    }
}

/// Debug builds only: records that the synthesizer accepted a pause or a resume. macOS sometimes pauses without
/// delivering `didPauseSpeechUtterance` (seen in about one run in eight), so the trace keeps what was asked and
/// accepted as well as what the delegate reported.
#[cfg(debug_assertions)]
fn trace_accepted(accepted: bool, phase: &str, id: u32) {
    if accepted && super::fake::trace_enabled() {
        super::fake::trace(serde_json::json!({ "phase": phase, "id": id }));
    }
}

#[cfg(not(debug_assertions))]
fn trace_accepted(_: bool, _: &str, _: u32) {}

fn address(utterance: &AVSpeechUtterance) -> usize {
    std::ptr::from_ref(utterance).addr()
}

struct SystemSpeech {
    synth: Retained<AVSpeechSynthesizer>,
    delegate: Retained<Delegate>,
}

impl SystemSpeech {
    fn new(engine: Engine, _: MainThreadMarker) -> Self {
        let delegate = Delegate::new(engine);
        // SAFETY: the synthesizer is created, configured and used only on the main thread.
        let synth = unsafe {
            let synth = AVSpeechSynthesizer::new();
            synth.setDelegate(Some(ProtocolObject::from_ref(&*delegate)));
            synth
        };
        Self { synth, delegate }
    }

    fn speak(&self, id: u32, text: &str, voice: &str, speed: f64) -> Result<(), EngineError> {
        self.stop();
        let voice = installed_voice(voice)
            .ok_or_else(|| EngineError::Invalid("voice is unavailable".into()))?;
        if !(0.75..=1.5).contains(&speed) || text.trim().is_empty() {
            return Err(EngineError::Invalid(
                "invalid speech sentence or speed".into(),
            ));
        }
        // SAFETY: the synthesizer and the utterance's nonatomic properties are used on the main thread.
        unsafe {
            let utterance = AVSpeechUtterance::initWithString(
                AVSpeechUtterance::alloc(),
                &NSString::from_str(text),
            );
            utterance.setVoice(Some(&voice));
            #[cfg(debug_assertions)]
            if super::fake::mute_system_voice() {
                utterance.setVolume(0.0);
            }
            utterance.setRate((AVSpeechUtteranceDefaultSpeechRate * speed as f32).clamp(
                AVSpeechUtteranceMinimumSpeechRate,
                AVSpeechUtteranceMaximumSpeechRate,
            ));
            *self.delegate.pending() = Some(Pending {
                id,
                utterance: address(&utterance),
            });
            self.synth.speakUtterance(&utterance);
        }
        Ok(())
    }

    fn stop(&self) {
        // Clear the id before asking macOS to stop, which can call the delegate immediately.
        *self.delegate.pending() = None;
        // SAFETY: only called on the main thread.
        unsafe {
            self.synth
                .stopSpeakingAtBoundary(AVSpeechBoundary::Immediate)
        };
    }

    fn control(&self, control: SpeechControl) -> Result<(), EngineError> {
        let id = match control {
            SpeechControl::Speak {
                id,
                text,
                voice,
                speed,
            } => return self.speak(id, &text, &voice, speed),
            SpeechControl::Pause { id }
            | SpeechControl::Resume { id }
            | SpeechControl::Stop { id } => id,
        };
        let current = self
            .delegate
            .pending()
            .as_ref()
            .is_some_and(|item| item.id == id);
        if current {
            // SAFETY: only called on the main thread. No callback runs while the pending lock is held.
            unsafe {
                match control {
                    SpeechControl::Pause { .. } => {
                        let accepted = self
                            .synth
                            .pauseSpeakingAtBoundary(AVSpeechBoundary::Immediate);
                        trace_accepted(accepted, "pause-accepted", id);
                    }
                    SpeechControl::Resume { .. } => {
                        let accepted = self.synth.continueSpeaking();
                        trace_accepted(accepted, "resume-accepted", id);
                    }
                    SpeechControl::Stop { .. } => self.stop(),
                    SpeechControl::Speak { .. } => {}
                }
            }
        }
        Ok(())
    }
}

fn main_thread() -> Result<MainThreadMarker, EngineError> {
    MainThreadMarker::new()
        .ok_or_else(|| EngineError::Io("speech must run on the main thread".into()))
}

fn installed_voice(id: &str) -> Option<Retained<AVSpeechSynthesisVoice>> {
    if !id.starts_with("com.apple.") {
        return None;
    }
    // SAFETY: called only on the main thread. This lookup returns nil for voices unavailable locally.
    unsafe { AVSpeechSynthesisVoice::voiceWithIdentifier(&NSString::from_str(id)) }
}

pub(super) fn voices() -> Result<Vec<SpeechVoice>, EngineError> {
    main_thread()?;
    // SAFETY: the voices' nonatomic properties are read on the main thread.
    Ok(autoreleasepool(|_| unsafe {
        AVSpeechSynthesisVoice::speechVoices()
            .iter()
            .filter_map(|voice| {
                let id = voice.identifier().to_string();
                id.starts_with("com.apple.").then(|| SpeechVoice {
                    id,
                    name: voice.name().to_string(),
                    language: voice.language().to_string(),
                })
            })
            .collect()
    }))
}

pub(super) fn control(engine: &Engine, control: SpeechControl) -> Result<(), EngineError> {
    let marker = main_thread()?;
    autoreleasepool(|_| {
        SPEECH.with_borrow_mut(|speech| {
            speech
                .get_or_insert_with(|| SystemSpeech::new(engine.clone(), marker))
                .control(control)
        })
    })
}
