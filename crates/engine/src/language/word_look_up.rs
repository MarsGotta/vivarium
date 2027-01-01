//! What crosses to the window for the menu on the text: a word in the Mac's dictionary, what the clipboard holds and what is
//! done with the selection. macOS does it; the app crate asks it.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// A word of the Mac's dictionary, for the card of «Consultar».
#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct WordEntry {
    /// The word the dictionary found, which may be another form of the one asked.
    pub word: String,
    /// Its first sense, without examples.
    pub definition: String,
}

/// Where a word is looked up outside Vivarium.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum LookUpIn {
    /// The app Diccionario of the Mac.
    Dictionary,
    /// The web, in the author's browser.
    Web,
}

/// What is done with the selection, as the Edición menu does it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum EditAction {
    Cut,
    Copy,
    Paste,
}

/// What the clipboard holds that a text can take.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct PasteOffer {
    /// Words, which every text and field takes.
    pub words: bool,
    /// A picture or a file, which only a text with blocks takes.
    pub files: bool,
}

/// Reads what the dictionary answered for `asked`.
#[must_use]
pub fn word_entry(asked: &str, text: &str) -> Option<WordEntry> {
    vivarium_core::dictionary_entry(asked, text).map(|entry| WordEntry {
        word: entry.word,
        definition: entry.definition,
    })
}

/// The address that opens a word outside Vivarium.
#[must_use]
pub fn look_up_address(word: &str, place: LookUpIn) -> String {
    match place {
        LookUpIn::Dictionary => vivarium_core::dictionary_address(word),
        LookUpIn::Web => vivarium_core::web_address(word),
    }
}

/// Debug builds only: a dictionary fixed by a check, a line for each entry, `word=what it says`.
#[cfg(debug_assertions)]
#[must_use]
pub fn fixed_definition(asked: &str, lines: &str) -> Option<String> {
    lines.lines().find_map(|line| {
        let (word, text) = line.split_once('=')?;
        (word.to_lowercase() == asked.to_lowercase()).then(|| text.to_owned())
    })
}
