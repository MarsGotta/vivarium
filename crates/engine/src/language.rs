//! The author space's spelling preferences and the words accepted in a work.

use std::{cell::OnceCell, collections::HashSet, ops::Range, path::Path, sync::Arc};

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use ts_rs::TS;
use unicode_normalization::UnicodeNormalization;
use unicode_segmentation::UnicodeSegmentation;
use vivarium_core::TextOffsets;

use crate::{
    EngineError,
    roots::RootNames,
    store::{self, Store},
};

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize, TS)]
#[serde(default)]
pub struct SpellingSettings {
    pub enabled: bool,
    pub words: Vec<String>,
}

impl Default for SpellingSettings {
    fn default() -> Self {
        Self {
            enabled: true,
            words: Vec::new(),
        }
    }
}

#[derive(Deserialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum SpellingEdit {
    Enable { enabled: bool },
    Add { word: String },
    Remove { word: String },
}

/// One editable paragraph as it appears in the editor.
#[derive(Deserialize, TS)]
pub struct SpellingParagraph {
    pub id: String,
    pub text: String,
}

#[derive(Serialize, TS)]
pub struct SpellingRange {
    pub start: u32,
    pub end: u32,
    pub word: String,
}

#[derive(Serialize, TS)]
pub struct SpellingResult {
    pub id: String,
    pub ranges: Vec<SpellingRange>,
}

#[derive(Serialize, TS)]
pub struct SpellingCheck {
    pub context: String,
    pub enabled: bool,
    pub results: Vec<SpellingResult>,
}

/// The accepted words for one request, from the space settings and the open work's roots.
pub struct SpellingContext {
    enabled: bool,
    accepted: HashSet<String>,
    names: Arc<RootNames>,
}

impl SpellingContext {
    pub(crate) fn new(settings: SpellingSettings, names: Arc<RootNames>) -> Self {
        let mut accepted: HashSet<_> = settings.words.iter().map(|word| normalized(word)).collect();
        for (_, name) in names.entries() {
            accepted.extend(name.unicode_words().map(normalized));
        }
        Self {
            enabled: settings.enabled,
            accepted,
            names,
        }
    }

    #[must_use]
    pub fn enabled(&self) -> bool {
        self.enabled
    }

    /// Identifies the accepted vocabulary shared by every paragraph in the reply.
    #[must_use]
    pub fn checked(&self, results: Vec<SpellingResult>) -> SpellingCheck {
        let mut words: Vec<_> = self.accepted.iter().collect();
        words.sort_unstable();
        SpellingCheck {
            context: store::hash(
                format!("{:?}:{words:?}:{:?}", self.enabled, self.names.entries()).as_bytes(),
            ),
            enabled: self.enabled,
            results,
        }
    }

    /// Converts the native UTF-16 ranges, dropping words accepted by the work and author space.
    #[must_use]
    pub fn result(
        &self,
        paragraph: &SpellingParagraph,
        ranges: Vec<Range<usize>>,
    ) -> SpellingResult {
        SpellingResult {
            id: paragraph.id.clone(),
            ranges: self.ranges(&paragraph.text, ranges),
        }
    }

    fn ranges(&self, text: &str, ranges: Vec<Range<usize>>) -> Vec<SpellingRange> {
        if ranges.is_empty() {
            return Vec::new();
        }
        let offsets = TextOffsets::new(text);
        let appearances = OnceCell::new();
        ranges
            .into_iter()
            .filter_map(|range| {
                let from = offsets.byte_at(range.start)?;
                let to = offsets.byte_at(range.end)?;
                let word = text.get(from..to)?;
                if word.is_empty() || self.accepted.contains(&normalized(word)) {
                    return None;
                }
                // Native word boundaries and casing can differ from the mention matcher's.
                let overlaps_name = appearances
                    .get_or_init(|| self.names.appearances(text))
                    .iter()
                    .any(|hit| hit.range.start < to && from < hit.range.end);
                (!overlaps_name).then_some(SpellingRange {
                    start: u32::try_from(range.start).ok()?,
                    end: u32::try_from(range.end).ok()?,
                    word: word.to_owned(),
                })
            })
            .collect()
    }
}

/// A fixed local dictionary for whole tests. The release checker only uses AppKit.
#[cfg(debug_assertions)]
pub fn fixed_misspellings(text: &str, dictionary: &str) -> Vec<Range<usize>> {
    let words: HashSet<_> = dictionary.unicode_words().map(normalized).collect();
    let offsets = TextOffsets::new(text);
    text.unicode_word_indices()
        .filter(|(_, word)| {
            word.chars().any(char::is_alphabetic) && !words.contains(&normalized(word))
        })
        .map(|(byte, word)| offsets.units_at(byte)..offsets.units_at(byte + word.len()))
        .collect()
}

fn normalized(word: &str) -> String {
    word.to_lowercase().nfc().collect()
}

pub(crate) fn settings(
    root: &Path,
    store: &mut Store,
    edit: Option<SpellingEdit>,
) -> Result<SpellingSettings, EngineError> {
    let (_lock, mut file) = store::review::space_settings(root)?;
    let mut data = file.decode::<Map<String, Value>>()?.unwrap_or_default();
    let mut fields = data
        .get("spelling")
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default();
    let current = serde_json::from_value::<SpellingSettings>(Value::Object(fields.clone()))
        .map_err(std::io::Error::other)?;
    let Some(edit) = edit else { return Ok(current) };
    let next = apply_edit(current.clone(), edit)?;
    if next != current {
        fields.insert("enabled".into(), Value::Bool(next.enabled));
        fields.insert("words".into(), serde_json::json!(next.words));
        data.insert("spelling".into(), Value::Object(fields));
        file.save(store, &data)?;
    }
    Ok(next)
}

fn apply_edit(
    mut current: SpellingSettings,
    edit: SpellingEdit,
) -> Result<SpellingSettings, EngineError> {
    match edit {
        SpellingEdit::Enable { enabled } => current.enabled = enabled,
        SpellingEdit::Add { word } => {
            let word = word.trim();
            if word.unicode_words().next() != Some(word) || !word.chars().any(char::is_alphabetic) {
                return Err(EngineError::Invalid("expected one dictionary word".into()));
            }
            if !current
                .words
                .iter()
                .any(|entry| normalized(entry) == normalized(word))
            {
                current.words.push(word.nfc().collect());
            }
        }
        SpellingEdit::Remove { word } => current.words.retain(|entry| entry != &word),
    }
    Ok(current)
}
