//! Starts the system checker on the main thread. AppKit checks the paragraphs in the background.

use tauri::AppHandle;
use vivarium_engine::{EngineError, SpellingContext, SpellingParagraph, SpellingResult};

mod checker;

pub(crate) fn check(
    app: &AppHandle,
    context: &SpellingContext,
    paragraphs: Vec<SpellingParagraph>,
) -> Result<Vec<SpellingResult>, EngineError> {
    #[cfg(debug_assertions)]
    if let Ok(words) = std::env::var("VIVARIUM_DEBUG_SPELLING")
        && !words.is_empty()
    {
        return Ok(paragraphs
            .iter()
            .map(|paragraph| {
                context.result(
                    paragraph,
                    vivarium_engine::fixed_misspellings(&paragraph.text, &words),
                )
            })
            .collect());
    }

    checker::check(app, context, paragraphs)
}

/// The checker's guesses for one misspelt word, shaped for the spelling menu. Offline, and only on
/// the main thread, which owns the system checker.
pub(crate) fn suggestions(app: &AppHandle, word: &str) -> Result<Vec<String>, EngineError> {
    #[cfg(debug_assertions)]
    if let Ok(words) = std::env::var("VIVARIUM_DEBUG_SPELLING")
        && !words.is_empty()
    {
        return Ok(vivarium_engine::suggestions(
            word,
            vivarium_engine::fixed_suggestions(word, &words),
        ));
    }

    checker::suggestions(app, word).map(|guesses| vivarium_engine::suggestions(word, guesses))
}
