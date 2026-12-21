//! Spelling on the phone and tablet, as the desktop does it: the system's checker says which stretches of a paragraph are misspelt
//! (`UITextChecker` here, `NSSpellChecker` on the Mac), and the engine decides what the author sees of that: the words of her own
//! dictionary, the words she asked a work to leave alone and the names of the roots are not marked. The result has the desktop's shape
//! (`SpellingCheck` in `ui/src/engine/bindings.ts`), so the shared editor draws the same underlines and offers the same menu.
//! «Añadir al diccionario» and «Ignorar» write through the engine's store, exactly as the desktop's commands do. No model is asked.

use std::ops::Range;

use vivarium_engine::{
    EngineError, IgnoreEdit, SpellingCheck, SpellingEdit, SpellingParagraph, suggestions,
};

use super::{MobileError, Space};
use crate::review::{Reviewed, decoded, reviewed};

#[cfg(target_os = "ios")]
mod ios;

/// How many paragraphs the system checker is asked about in one go: it runs on the main thread, so it is kept short.
const BATCH: usize = 8;

/// The Spanish the checker is asked for among the languages the device has: plain «es» if it knows it, else Spain's, else any
/// Spanish. The desktop asks for «es» only; a device lists its dictionaries by region.
#[cfg_attr(not(any(target_os = "ios", test)), allow(dead_code))]
pub(crate) fn spanish(available: &[String]) -> Option<&str> {
    let find = |wanted: &str| available.iter().find(|name| name.as_str() == wanted);
    find("es")
        .or_else(|| find("es_ES"))
        .or_else(|| available.iter().find(|name| name.starts_with("es")))
        .map(String::as_str)
}

/// What the system's checker answers for each text it is given, in UTF-16 units, as `NSTextCheckingResult` ranges are.
type Ranges = Vec<Vec<Range<usize>>>;

/// The desktop's `check_spelling`: the paragraphs of the editor, checked with the work's context. `native` is the system's checker,
/// asked only when spelling is on and for the paragraphs that have words.
pub(crate) fn check_with<N>(
    context: &vivarium_engine::SpellingContext,
    paragraphs: &[SpellingParagraph],
    mut native: N,
) -> Result<SpellingCheck, EngineError>
where
    N: FnMut(&[&str]) -> Result<Ranges, EngineError>,
{
    if !context.enabled() {
        return Ok(context.checked(
            paragraphs
                .iter()
                .map(|paragraph| context.result(paragraph, Vec::new()))
                .collect(),
        ));
    }
    let mut found: Vec<Vec<Range<usize>>> = vec![Vec::new(); paragraphs.len()];
    let asked: Vec<usize> = (0..paragraphs.len())
        .filter(|index| !paragraphs[*index].text.trim().is_empty())
        .collect();
    for batch in asked.chunks(BATCH) {
        let texts: Vec<&str> = batch
            .iter()
            .map(|index| paragraphs[*index].text.as_str())
            .collect();
        let answered = native(&texts)?;
        if answered.len() != texts.len() {
            return Err(EngineError::Io(
                "the spelling checker answered for another number of paragraphs".into(),
            ));
        }
        for (index, ranges) in batch.iter().zip(answered) {
            found[*index] = ranges;
        }
    }
    let results = paragraphs
        .iter()
        .zip(found)
        .map(|(paragraph, ranges)| context.result(paragraph, ranges))
        .collect();
    Ok(context.checked(results))
}

#[cfg(target_os = "ios")]
fn native_ranges(texts: &[&str]) -> Result<Ranges, EngineError> {
    ios::misspellings(texts)
}

#[cfg(not(target_os = "ios"))]
fn native_ranges(_texts: &[&str]) -> Result<Ranges, EngineError> {
    Err(EngineError::Io("spelling requires iOS".into()))
}

#[cfg(target_os = "ios")]
fn native_guesses(word: &str) -> Result<Vec<String>, EngineError> {
    ios::guesses(word)
}

#[cfg(not(target_os = "ios"))]
fn native_guesses(_word: &str) -> Result<Vec<String>, EngineError> {
    Err(EngineError::Io("spelling requires iOS".into()))
}

#[uniffi::export]
impl Space {
    /// The desktop's `check_spelling` (`SpellingCheck`): the marked ranges of each paragraph (`{ id, text }[]` as JSON), in UTF-16
    /// units, with the context hash that says which dictionary and roots they were checked against. `work_id` is the work whose
    /// ignored words and root names count; none for a document of the space.
    pub fn check_spelling(
        &self,
        work_id: Option<String>,
        paragraphs_json: String,
    ) -> Result<Reviewed, MobileError> {
        let paragraphs = paragraphs_of(&paragraphs_json)?;
        Ok(reviewed(
            self.engine
                .spelling_context(work_id.as_deref())
                .and_then(|context| check_with(&context, &paragraphs, native_ranges)),
        ))
    }

    /// The checker's guesses for one misspelt word, as the desktop's `spelling_suggestions` shapes them for the menu (`string[]`, at
    /// most three). Offline.
    pub fn spelling_suggestions(&self, word: String) -> Reviewed {
        reviewed(native_guesses(&word).map(|guesses| suggestions(&word, guesses)))
    }

    /// The author's spelling settings, or the same after a change (`SpellingEdit` as JSON): turning the check off or on, adding a
    /// word to her own dictionary or taking one out. Saved through the store in the space's settings.
    pub fn spelling_settings(&self, edit_json: Option<String>) -> Result<Reviewed, MobileError> {
        let edit: Option<SpellingEdit> = edit_json.as_deref().map(decoded).transpose()?;
        Ok(reviewed(self.engine.spelling_settings(edit)))
    }

    /// Leaves a word alone in one work, or marks it again (`IgnoreEdit` as JSON; `IgnoredWords`). Saved through the store as the
    /// work's own sidecar.
    pub fn ignore_spelling(
        &self,
        work_id: String,
        edit_json: String,
    ) -> Result<Reviewed, MobileError> {
        let edit: IgnoreEdit = decoded(&edit_json)?;
        Ok(reviewed(self.engine.ignore_spelling(&work_id, edit)))
    }
}

fn paragraphs_of(text: &str) -> Result<Vec<SpellingParagraph>, MobileError> {
    #[derive(serde::Deserialize)]
    struct Paragraph {
        id: String,
        text: String,
    }
    let list: Vec<Paragraph> = decoded(text)?;
    Ok(list
        .into_iter()
        .map(|paragraph| SpellingParagraph {
            id: paragraph.id,
            text: paragraph.text,
        })
        .collect())
}

#[cfg(test)]
mod tests;
