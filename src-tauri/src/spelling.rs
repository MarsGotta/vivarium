//! Starts the system checker on the main thread. AppKit checks the paragraphs in the background.

use tauri::AppHandle;
use vivarium_engine::{EngineError, SpellingContext, SpellingParagraph, SpellingResult};

#[cfg(target_os = "macos")]
mod mac;

pub(crate) fn check(
    app: &AppHandle,
    context: &SpellingContext,
    paragraphs: Vec<SpellingParagraph>,
) -> Result<Vec<SpellingResult>, EngineError> {
    if !context.enabled() || paragraphs.is_empty() {
        return Ok(paragraphs
            .iter()
            .map(|paragraph| context.result(paragraph, Vec::new()))
            .collect());
    }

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

    #[cfg(target_os = "macos")]
    return mac::check(app, context, paragraphs);

    #[cfg(not(target_os = "macos"))]
    {
        let _ = app;
        Err(EngineError::Io("spelling requires macOS".into()))
    }
}
