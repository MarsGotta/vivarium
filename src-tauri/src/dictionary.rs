//! Asks the Mac's own dictionary what a word means. It is on the author's computer: no network and no AI.
//!
//! Debug builds started with `VIVARIUM_DEBUG_DICTIONARY` answer from that text instead (a line for each entry, `word=what it
//! says`), so a check does not depend on the dictionaries of the Mac it runs on.

use tauri::AppHandle;
use vivarium_engine::{EngineError, WordEntry, word_entry};

/// What the dictionary says of the word, or nothing when it does not have it.
pub(crate) fn look_up(app: &AppHandle, word: &str) -> Result<Option<WordEntry>, EngineError> {
    #[cfg(debug_assertions)]
    if let Ok(lines) = std::env::var("VIVARIUM_DEBUG_DICTIONARY") {
        return Ok(vivarium_engine::fixed_definition(word, &lines)
            .and_then(|text| word_entry(word, &text)));
    }
    Ok(ask(app, word)?.and_then(|text| word_entry(word, &text)))
}

#[cfg(target_os = "macos")]
fn ask(app: &AppHandle, word: &str) -> Result<Option<String>, EngineError> {
    use std::sync::mpsc;
    use std::time::Duration;

    let asked = word.to_owned();
    let (send, receive) = mpsc::channel();
    app.run_on_main_thread(move || {
        let _ = send.send(objc2::rc::autoreleasepool(|_| mac::definition(&asked)));
    })
    .map_err(|error| EngineError::Io(error.to_string()))?;
    receive
        .recv_timeout(Duration::from_secs(10))
        .map_err(|_| EngineError::Io("the macOS dictionary did not respond".into()))
}

#[cfg(not(target_os = "macos"))]
fn ask(_app: &AppHandle, _word: &str) -> Result<Option<String>, EngineError> {
    Err(EngineError::Io("the dictionary requires macOS".into()))
}

#[cfg(target_os = "macos")]
#[allow(unsafe_code)]
mod mac {
    use std::ffi::c_void;
    use std::ptr;

    use objc2::rc::Retained;
    use objc2_foundation::NSString;

    /// Core Foundation's range: a place and a length, in UTF-16 units.
    #[repr(C)]
    struct Range {
        location: isize,
        length: isize,
    }

    #[link(name = "CoreServices", kind = "framework")]
    unsafe extern "C" {
        fn DCSCopyTextDefinition(
            dictionary: *const c_void,
            text: *const NSString,
            range: Range,
        ) -> *mut NSString;
    }

    /// The entry of the active dictionaries for the word, as one run of text.
    pub(super) fn definition(word: &str) -> Option<String> {
        let text = NSString::from_str(word);
        let range = Range {
            location: 0,
            length: isize::try_from(text.length()).ok()?,
        };
        // SAFETY: NSString is the same object as CFString, the range spans the text, a null dictionary asks every active one, and
        // the answer is null or a string that is ours to release, which `Retained` does.
        let found = unsafe {
            Retained::from_raw(DCSCopyTextDefinition(
                ptr::null(),
                Retained::as_ptr(&text),
                range,
            ))
        };
        found.map(|text| text.to_string())
    }
}
