use std::cell::LazyCell;
use std::ops::Range;
use std::ptr::NonNull;
use std::sync::{Arc, mpsc};
use std::time::Duration;

use block2::RcBlock;
use objc2::rc::{Retained, autoreleasepool};
use objc2::runtime::AnyObject;
use objc2_app_kit::{NSSpellChecker, NSTextCheckingOptionKey, NSTextCheckingOrthographyKey};
use objc2_foundation::{
    NSArray, NSDictionary, NSOrthography, NSRange, NSString, NSTextCheckingResult,
    NSTextCheckingType,
};
use tauri::AppHandle;
use vivarium_engine::{EngineError, SpellingContext, SpellingParagraph, SpellingResult};

type Options = NSDictionary<NSTextCheckingOptionKey, AnyObject>;
type NativeReply = Result<(usize, Vec<Range<usize>>), EngineError>;

thread_local! {
    static TAG: LazyCell<isize> = LazyCell::new(NSSpellChecker::uniqueSpellDocumentTag);
}

pub(super) fn check(
    app: &AppHandle,
    context: &SpellingContext,
    paragraphs: Vec<SpellingParagraph>,
) -> Result<Vec<SpellingResult>, EngineError> {
    let paragraphs = Arc::new(paragraphs);
    let request = Arc::clone(&paragraphs);
    let (send, receive) = mpsc::channel();
    app.run_on_main_thread(move || autoreleasepool(|_| request_ranges(&request, &send)))
        .map_err(|error| EngineError::Io(error.to_string()))?;
    (0..paragraphs.len())
        .map(|_| {
            let (index, ranges) =
                receive
                    .recv_timeout(Duration::from_secs(10))
                    .map_err(|_| {
                        EngineError::Io("the macOS spelling checker did not respond".into())
                    })??;
            Ok(context.result(&paragraphs[index], ranges))
        })
        .collect()
}

fn request_ranges(paragraphs: &[SpellingParagraph], send: &mpsc::Sender<NativeReply>) {
    let checker = NSSpellChecker::sharedSpellChecker();
    let spanish = NSString::from_str("es");
    if !checker.availableLanguages().containsObject(&spanish) {
        let _ = send.send(Err(EngineError::Io(
            "the macOS Spanish spelling dictionary is unavailable".into(),
        )));
        return;
    }
    let options = spanish_options(&spanish);
    TAG.with(|tag| {
        for (index, paragraph) in paragraphs.iter().enumerate() {
            request(
                &checker,
                &options,
                **tag,
                &paragraph.text,
                index,
                send.clone(),
            );
        }
    });
}

#[allow(unsafe_code)]
fn spanish_options(spanish: &NSString) -> Retained<Options> {
    let script = NSString::from_str("Latn");
    let languages = NSArray::from_slice(&[spanish]);
    let map = NSDictionary::from_slices::<NSString>(&[&script], &[languages.as_ref()]);
    let orthography = NSOrthography::orthographyWithDominantScript_languageMap(&script, &map);
    let object: &AnyObject = &orthography;
    // SAFETY: AppKit exports a static NSString key for the orthography option.
    NSDictionary::from_slices(&[unsafe { NSTextCheckingOrthographyKey }], &[object])
}

#[allow(unsafe_code)]
fn request(
    checker: &NSSpellChecker,
    options: &Options,
    tag: isize,
    text: &str,
    index: usize,
    send: mpsc::Sender<NativeReply>,
) {
    if text.trim().is_empty() {
        let _ = send.send(Ok((index, Vec::new())));
        return;
    }
    let text = NSString::from_str(text);
    let complete = RcBlock::new(
        move |_, results: NonNull<NSArray<NSTextCheckingResult>>, _, _| {
            // SAFETY: AppKit supplies a live array of results for the duration of this callback.
            let ranges = unsafe { results.as_ref() }
                .iter()
                .filter(|result| result.resultType() == NSTextCheckingType::Spelling)
                .filter_map(|result| {
                    let range = result.range();
                    Some(range.location..range.location.checked_add(range.length)?)
                })
                .collect();
            let _ = send.send(Ok((index, ranges)));
        },
    );
    // SAFETY: the options contain only the documented NSOrthography value, the range spans
    // the NSString in UTF-16, and the callback shares only a thread-safe sender and an index.
    unsafe {
        checker
            .requestCheckingOfString_range_types_options_inSpellDocumentWithTag_completionHandler(
                &text,
                NSRange::new(0, text.length()),
                NSTextCheckingType::Spelling.0,
                Some(options),
                tag,
                Some(&complete),
            );
    }
}

pub(super) fn suggestions(app: &AppHandle, word: &str) -> Result<Vec<String>, EngineError> {
    let word = word.to_owned();
    let (send, receive) = mpsc::channel();
    app.run_on_main_thread(move || {
        let guesses = autoreleasepool(|_| guesses(&word));
        let _ = send.send(guesses);
    })
    .map_err(|error| EngineError::Io(error.to_string()))?;
    receive
        .recv_timeout(Duration::from_secs(10))
        .map_err(|_| EngineError::Io("the macOS spelling checker did not respond".into()))
}

fn guesses(word: &str) -> Vec<String> {
    let checker = NSSpellChecker::sharedSpellChecker();
    let spanish = NSString::from_str("es");
    if !checker.availableLanguages().containsObject(&spanish) {
        return Vec::new();
    }
    let text = NSString::from_str(word);
    let found = TAG.with(|tag| {
        checker.guessesForWordRange_inString_language_inSpellDocumentWithTag(
            NSRange::new(0, text.length()),
            &text,
            Some(&spanish),
            **tag,
        )
    });
    found
        .map(|list| list.iter().map(|guess| guess.to_string()).collect())
        .unwrap_or_default()
}
