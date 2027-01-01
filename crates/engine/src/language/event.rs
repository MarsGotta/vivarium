//! What the spelling, the reading aloud and the dictation tell the windows.

use crate::language::dictation::settings::DictationSettings;
use crate::language::dictation::{DictationEvent, DictationModel};
use crate::language::listen::SpeechEvent;

#[derive(Debug, Clone)]
pub enum LanguageEvent {
    /// The dictation language or shortcut was chosen: every window takes it at once.
    DictationSettings(DictationSettings),
    /// A window changed the spelling preference or author dictionary.
    SpellingSettings,
    /// A macOS speech utterance began or ended.
    Speech(SpeechEvent),
    /// The dictation model's download moved, stopped or finished.
    DictationModel(DictationModel),
    /// A dictation started, ended or produced text.
    Dictation(DictationEvent),
}
