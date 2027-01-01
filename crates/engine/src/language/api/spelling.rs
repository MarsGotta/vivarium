use std::sync::Arc;

use crate::base::error::EngineError;
use crate::engine::Engine;
use crate::language::event::LanguageEvent;
use crate::language::{
    self, IgnoredWords, SpellingCheck, SpellingContext, SpellingEdit, SpellingParagraph,
    SpellingSettings,
};
use crate::roots::RootNames;

impl Engine {
    /// Reads or updates the author space dictionary and spelling preference.
    pub fn spelling_settings(
        &self,
        edit: Option<SpellingEdit>,
    ) -> Result<SpellingSettings, EngineError> {
        let mut state = self.state();
        let root = state.root()?.to_path_buf();
        let edited = edit.is_some();
        let settings = language::settings(&root, &mut state.store, edit)?;
        if edited {
            self.tell(LanguageEvent::SpellingSettings);
        }
        Ok(settings)
    }

    /// The marked ranges of each paragraph, by what the space and the work accept. With the check off, or with nothing to
    /// check, the system's checker is not asked.
    ///
    /// # Errors
    /// When the words cannot be loaded, or no checker was handed over or it cannot answer.
    pub fn check_spelling(
        &self,
        work_id: Option<&str>,
        paragraphs: Vec<SpellingParagraph>,
    ) -> Result<SpellingCheck, EngineError> {
        let context = self.spelling_context(work_id)?;
        let results = if !context.enabled() || paragraphs.is_empty() {
            paragraphs
                .iter()
                .map(|paragraph| context.result(paragraph, Vec::new()))
                .collect()
        } else {
            let speller = self
                .speller
                .get()
                .ok_or_else(|| EngineError::Io("there is no spelling checker".to_owned()))?;
            speller(&context, paragraphs)?
        };
        Ok(context.checked(results))
    }

    /// Loads the accepted words before invoking the native checker: the space's, with the work's own root names and ignored
    /// words when a work is given. A text outside every work (the practice guide opened from the library) has the space's words only.
    pub fn spelling_context(&self, work_id: Option<&str>) -> Result<SpellingContext, EngineError> {
        let settings = self.spelling_settings(None)?;
        let Some(work_id) = work_id else {
            let names = Arc::new(RootNames::from_roots(Vec::new()));
            return Ok(SpellingContext::new(
                settings,
                names,
                &IgnoredWords::default(),
            ));
        };
        let work = self.work(work_id)?;
        Ok(SpellingContext::new(
            settings,
            self.root_names(&work)?,
            &language::ignored(&work)?,
        ))
    }
}
