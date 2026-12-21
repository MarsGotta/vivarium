//! `UITextChecker`, the checker every iOS text field uses. It is asked on the main thread (the type is main-thread-only), and the
//! answer is the misspelt ranges of each text in UTF-16 units, as the desktop's `NSSpellChecker` call gives them.

use std::ops::Range;

use dispatch2::run_on_main;
use objc2::rc::autoreleasepool;
use objc2_foundation::{NSRange, NSString};
use objc2_ui_kit::UITextChecker;
use vivarium_engine::EngineError;

use super::{Ranges, spanish};

/// `NSNotFound` as the checker answers a search with no more misspelt words.
const NOT_FOUND: usize = isize::MAX as usize;

fn unavailable() -> EngineError {
    EngineError::Io("the iOS Spanish spelling dictionary is unavailable".into())
}

/// The Spanish dictionary this device has, as the checker names it.
fn language(mtm: objc2::MainThreadMarker) -> Option<String> {
    let names: Vec<String> = UITextChecker::availableLanguages(mtm)
        .iter()
        .map(|name| name.to_string())
        .collect();
    spanish(&names).map(str::to_owned)
}

/// The misspelt ranges of each text, in UTF-16 units.
pub(super) fn misspellings(texts: &[&str]) -> Result<Ranges, EngineError> {
    let owned: Vec<String> = texts.iter().map(|text| (*text).to_owned()).collect();
    run_on_main(move |mtm| {
        autoreleasepool(|_| {
            let language = language(mtm).ok_or_else(unavailable)?;
            let language = NSString::from_str(&language);
            let checker = UITextChecker::new(mtm);
            Ok(owned
                .iter()
                .map(|text| ranges_of(&checker, text, &language))
                .collect())
        })
    })
}

fn ranges_of(checker: &UITextChecker, text: &str, language: &NSString) -> Vec<Range<usize>> {
    let string = NSString::from_str(text);
    let length = string.length();
    let mut found = Vec::new();
    let mut offset = 0;
    while offset < length {
        let range = checker.rangeOfMisspelledWordInString_range_startingAt_wrap_language(
            &string,
            NSRange::new(0, length),
            offset as isize,
            false,
            language,
        );
        if range.location == NOT_FOUND || range.length == 0 {
            break;
        }
        let Some(end) = range.location.checked_add(range.length) else {
            break;
        };
        found.push(range.location..end);
        offset = end;
    }
    found
}

/// The checker's guesses for one word, best first.
pub(super) fn guesses(word: &str) -> Result<Vec<String>, EngineError> {
    let word = word.to_owned();
    run_on_main(move |mtm| {
        autoreleasepool(|_| {
            let language = language(mtm).ok_or_else(unavailable)?;
            let language = NSString::from_str(&language);
            let checker = UITextChecker::new(mtm);
            let text = NSString::from_str(&word);
            Ok(checker
                .guessesForWordRange_inString_language(
                    NSRange::new(0, text.length()),
                    &text,
                    &language,
                )
                .map(|list| list.iter().map(|guess| guess.to_string()).collect())
                .unwrap_or_default())
        })
    })
}
