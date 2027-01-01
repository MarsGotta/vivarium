use crate::base::error::EngineError;
use crate::engine::Engine;
use crate::language::dictation::settings::DictationSettings;
use crate::language::dictation::{self, DictationEvent, DictationModel};
use crate::language::event::LanguageEvent;
use crate::language::listen::{self, ListenSettings, SpeechEvent};

impl Engine {
    /// Reads the space's Listen preferences, or changes them through the store.
    pub fn listen_settings(
        &self,
        next: Option<ListenSettings>,
    ) -> Result<ListenSettings, EngineError> {
        let mut state = self.state();
        let root = state.root()?.to_path_buf();
        listen::settings(&root, &mut state.store, next)
    }

    /// Sends a native speech callback through the engine's event channel.
    pub fn report_speech(&self, event: SpeechEvent) {
        self.tell(LanguageEvent::Speech(event));
    }

    /// Sends where the dictation model's download stands through the engine's event channel.
    pub fn report_dictation_model(&self, model: DictationModel) {
        self.tell(LanguageEvent::DictationModel(model));
    }

    /// Sends what a dictation did through the engine's event channel.
    pub fn report_dictation(&self, event: DictationEvent) {
        for event in self.dictation_events(event) {
            self.tell(LanguageEvent::Dictation(event));
        }
    }

    /// What the author chose for dictation, or what it is changed to.
    ///
    /// # Errors
    /// When the app was not launched on a space, the language is not one the model understands, the
    /// shortcut has no modifier, or the space's settings cannot be read or written.
    pub fn dictation_settings(
        &self,
        next: Option<DictationSettings>,
    ) -> Result<DictationSettings, EngineError> {
        let mut state = self.state();
        let root = state.root()?.to_path_buf();
        let chosen = dictation::settings::choice(&root, &mut state.store, next.clone())?;
        if next.is_some() {
            self.tell(LanguageEvent::DictationSettings(chosen.clone()));
        }
        Ok(chosen)
    }

    /// What a dictation reports, as the author's language writes it: the recognized text is
    /// normalised, and a text that is clearly in another language is preceded by a note saying so.
    pub(crate) fn dictation_events(&self, event: DictationEvent) -> Vec<DictationEvent> {
        let DictationEvent::Text { text } = event else {
            return vec![event];
        };
        let language = self
            .dictation_settings(None)
            .map(|chosen| chosen.language)
            .unwrap_or_else(|_| dictation::DEFAULT_LANGUAGE.to_owned());
        let text = dictation::normalise(&text, &language);
        let mut events = Vec::new();
        if let Some(other) = dictation::other_language(&text, &language) {
            events.push(DictationEvent::OtherLanguage {
                language: other.to_owned(),
            });
        }
        events.push(DictationEvent::Text { text });
        events
    }
}
