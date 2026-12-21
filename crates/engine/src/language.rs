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
    payload::NormKind,
    roots::RootNames,
    store::{self, Store},
};

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize, TS)]
#[serde(default, rename_all = "camelCase")]
pub struct SpellingSettings {
    pub enabled: bool,
    pub words: Vec<String>,
    /// The norm rules the author turned off, kept apart from the dictionary under `norm.disabled`.
    pub norm_disabled: Vec<NormKind>,
}

impl Default for SpellingSettings {
    fn default() -> Self {
        Self {
            enabled: true,
            words: Vec::new(),
            norm_disabled: Vec::new(),
        }
    }
}

#[derive(Clone, Debug, Deserialize, Serialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum SpellingEdit {
    Enable {
        enabled: bool,
    },
    Add {
        word: String,
    },
    Remove {
        word: String,
    },
    /// Turns one of the norm rules on or off.
    #[serde(rename_all = "camelCase")]
    NormRule {
        rule: NormKind,
        enabled: bool,
    },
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

/// What the author told one work to leave alone: misspelt words and names that look like roots.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize, TS)]
#[serde(default)]
pub struct IgnoredWords {
    /// Words the spelling check no longer marks in this work.
    pub words: Vec<String>,
    /// Capitalised words the check no longer offers as names in this work.
    pub names: Vec<String>,
}

/// Which of the work's ignored lists changes, and how.
#[derive(Clone, Debug, Deserialize, Serialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum IgnoreEdit {
    /// Stops marking a misspelt word in this work.
    Word { word: String },
    /// Stops offering a capitalised word as a root's name in this work.
    Name { word: String },
    /// Marks the word again.
    Restore { word: String },
}

/// The sidecar of a work that holds what its author ignored.
const IGNORED_FILE: &str = ".vivarium/spelling-ignored.json";

pub(crate) fn ignored(work: &Path) -> Result<IgnoredWords, EngineError> {
    let directory = store::Directory::open(work)?;
    Ok(store::review::space_file(&directory, IGNORED_FILE)?
        .decode()?
        .unwrap_or_default())
}

pub(crate) fn ignore(
    work: &Path,
    store: &mut Store,
    edit: IgnoreEdit,
) -> Result<IgnoredWords, EngineError> {
    let directory = store::Directory::open(work)?;
    let _files = store::review::lock_at(&directory)?;
    let mut file = store::review::space_file(&directory, IGNORED_FILE)?;
    let mut list: IgnoredWords = file.decode()?.unwrap_or_default();
    match edit {
        IgnoreEdit::Word { word } => remember(&mut list.words, &word)?,
        IgnoreEdit::Name { word } => remember(&mut list.names, &word)?,
        IgnoreEdit::Restore { word } => {
            list.words
                .retain(|entry| normalized(entry) != normalized(&word));
            list.names
                .retain(|entry| normalized(entry) != normalized(&word));
        }
    }
    file.save(store, &list)?;
    Ok(list)
}

/// Adds one word to a list unless the list already holds it, with any capitals.
fn remember(list: &mut Vec<String>, word: &str) -> Result<(), EngineError> {
    let word = single_word(word)?;
    if !list
        .iter()
        .any(|entry| normalized(entry) == normalized(&word))
    {
        list.push(word);
    }
    Ok(())
}

fn single_word(word: &str) -> Result<String, EngineError> {
    let word = word.trim();
    if word.unicode_words().next() != Some(word) || !word.chars().any(char::is_alphabetic) {
        return Err(EngineError::Invalid("expected one word".into()));
    }
    Ok(word.nfc().collect())
}

/// How many guesses the spelling menu offers.
const SUGGESTIONS: usize = 3;

/// Shapes the checker's guesses for a misspelt word: the word itself and repeats go, the
/// capitalisation of the word is kept, and at most three remain, in the checker's order.
#[must_use]
pub fn suggestions(word: &str, guesses: Vec<String>) -> Vec<String> {
    let capital = word.chars().next().is_some_and(char::is_uppercase);
    let mut shaped: Vec<String> = Vec::new();
    for guess in guesses {
        let guess = guess.trim().to_owned();
        let guess = match guess.chars().next() {
            Some(first) if capital && first.is_lowercase() => {
                first.to_uppercase().chain(guess.chars().skip(1)).collect()
            }
            _ => guess,
        };
        if guess.is_empty()
            || guess.unicode_words().count() != 1
            || guess == word
            || shaped.contains(&guess)
        {
            continue;
        }
        shaped.push(guess);
        if shaped.len() == SUGGESTIONS {
            break;
        }
    }
    shaped
}

/// The nearest words of a fixed local dictionary, for whole tests. The release checker only uses AppKit.
#[cfg(debug_assertions)]
pub fn fixed_suggestions(word: &str, dictionary: &str) -> Vec<String> {
    let wanted = normalized(word);
    let mut near: Vec<(usize, usize, &str)> = dictionary
        .unicode_words()
        .filter_map(|entry| {
            let distance = distance(&wanted, &normalized(entry));
            (distance > 0 && distance <= 2).then_some((
                distance,
                entry.chars().count().abs_diff(wanted.chars().count()),
                entry,
            ))
        })
        .collect();
    near.sort();
    near.into_iter()
        .map(|(_, _, entry)| entry.to_owned())
        .collect()
}

#[cfg(debug_assertions)]
fn distance(a: &str, b: &str) -> usize {
    let b: Vec<char> = b.chars().collect();
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, x) in a.chars().enumerate() {
        let mut previous = row[0];
        row[0] = i + 1;
        for (j, y) in b.iter().enumerate() {
            let next = (row[j + 1] + 1)
                .min(row[j] + 1)
                .min(previous + usize::from(x != *y));
            previous = row[j + 1];
            row[j + 1] = next;
        }
    }
    row[b.len()]
}

/// The tracked crutch words and phrases of the author space, in the order the author chose.
pub(crate) fn crutch_words(
    root: &Path,
    store: &mut Store,
    next: Option<Vec<String>>,
) -> Result<Vec<String>, EngineError> {
    let (_lock, mut file) = store::review::space_settings(root)?;
    let mut data = file.decode::<Map<String, Value>>()?.unwrap_or_default();
    let mut craft = data
        .get("craft")
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default();
    let current: Vec<String> = craft
        .get("crutchWords")
        .cloned()
        .and_then(|value| serde_json::from_value(value).ok())
        .unwrap_or_default();
    let Some(next) = next else { return Ok(current) };
    let mut cleaned: Vec<String> = Vec::new();
    for entry in next {
        let entry = entry.unicode_words().collect::<Vec<_>>().join(" ");
        if !entry.chars().any(char::is_alphabetic) {
            continue;
        }
        if !cleaned
            .iter()
            .any(|kept| normalized(kept) == normalized(&entry))
        {
            cleaned.push(entry.nfc().collect());
        }
    }
    if cleaned != current {
        craft.insert("crutchWords".into(), serde_json::json!(cleaned));
        data.insert("craft".into(), Value::Object(craft));
        file.save(store, &data)?;
    }
    Ok(cleaned)
}

/// The accepted words for one request, from the space settings and the open work's roots.
pub struct SpellingContext {
    enabled: bool,
    accepted: HashSet<String>,
    names: Arc<RootNames>,
}

impl SpellingContext {
    pub(crate) fn new(
        settings: SpellingSettings,
        names: Arc<RootNames>,
        ignored: &IgnoredWords,
    ) -> Self {
        let mut accepted: HashSet<_> = settings
            .words
            .iter()
            .chain(&ignored.words)
            .map(|word| normalized(word))
            .collect();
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
    let mut norm = data
        .get("norm")
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default();
    let mut current = serde_json::from_value::<SpellingSettings>(Value::Object(fields.clone()))
        .map_err(std::io::Error::other)?;
    current.norm_disabled = norm
        .get("disabled")
        .cloned()
        .and_then(|value| serde_json::from_value(value).ok())
        .unwrap_or_default();
    let Some(edit) = edit else { return Ok(current) };
    let next = apply_edit(current.clone(), edit)?;
    if next != current {
        fields.insert("enabled".into(), Value::Bool(next.enabled));
        fields.insert("words".into(), serde_json::json!(next.words));
        data.insert("spelling".into(), Value::Object(fields));
        if next.norm_disabled != current.norm_disabled {
            norm.insert("disabled".into(), serde_json::json!(next.norm_disabled));
            data.insert("norm".into(), Value::Object(norm));
        }
        file.save(store, &data)?;
    }
    Ok(next)
}

/// Puts `next` in place of the space's spelling settings, through the store: what another device keeps of her dictionary and the
/// norm rules. The other settings of the file stay as they are.
pub(crate) fn replace(
    root: &Path,
    store: &mut Store,
    next: &SpellingSettings,
) -> Result<SpellingSettings, EngineError> {
    let current = settings(root, store, None)?;
    if &current == next {
        return Ok(current);
    }
    let (_lock, mut file) = store::review::space_settings(root)?;
    let mut data = file.decode::<Map<String, Value>>()?.unwrap_or_default();
    let mut fields = data
        .get("spelling")
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default();
    fields.insert("enabled".into(), Value::Bool(next.enabled));
    fields.insert("words".into(), serde_json::json!(next.words));
    data.insert("spelling".into(), Value::Object(fields));
    let mut norm = data
        .get("norm")
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default();
    norm.insert("disabled".into(), serde_json::json!(next.norm_disabled));
    data.insert("norm".into(), Value::Object(norm));
    file.save(store, &data)?;
    Ok(next.clone())
}

/// The settings with one change made, as the desktop's Ajustes makes it.
pub(crate) fn apply_edit(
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
        SpellingEdit::NormRule { rule, enabled } => {
            current.norm_disabled.retain(|entry| *entry != rule);
            if !enabled {
                current.norm_disabled.push(rule);
                current.norm_disabled.sort_by_key(|entry| *entry as u8);
            }
        }
    }
    Ok(current)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn guesses(list: &[&str]) -> Vec<String> {
        list.iter().map(|guess| (*guess).to_owned()).collect()
    }

    #[test]
    fn suggestions_drop_the_word_and_repeats_keep_capitals_and_stop_at_three() {
        assert_eq!(
            suggestions(
                "Tristesa",
                guesses(&[
                    "tristeza", "Tristesa", "tristes", "tristeza", "triste", "tristura"
                ])
            ),
            ["Tristeza", "Tristes", "Triste"]
        );
        assert_eq!(
            suggestions("tristesa", guesses(&["dos palabras", ""])),
            Vec::<String>::new()
        );
    }

    #[test]
    fn the_fixed_dictionary_offers_its_nearest_words_first() {
        assert_eq!(
            fixed_suggestions("tristesa", "una otra tristeza triste tristes"),
            ["tristeza", "tristes", "triste"]
        );
    }

    #[test]
    fn norm_rules_are_switched_in_the_space_settings_and_kept_apart_from_the_dictionary()
    -> Result<(), Box<dyn std::error::Error>> {
        let space = tempfile::tempdir()?;
        let mut store = Store::default();
        let off = SpellingEdit::NormRule {
            rule: NormKind::Quotes,
            enabled: false,
        };
        let settings = settings(space.path(), &mut store, Some(off))?;
        assert_eq!(settings.norm_disabled, [NormKind::Quotes]);
        let saved: Value =
            serde_json::from_slice(&std::fs::read(space.path().join(".vivarium/space.json"))?)?;
        assert_eq!(saved["norm"]["disabled"], serde_json::json!(["quotes"]));
        let on = SpellingEdit::NormRule {
            rule: NormKind::Quotes,
            enabled: true,
        };
        assert!(
            self::settings(space.path(), &mut store, Some(on))?
                .norm_disabled
                .is_empty()
        );
        Ok(())
    }

    #[test]
    fn crutch_words_keep_the_authors_order_and_drop_blanks_and_repeats()
    -> Result<(), Box<dyn std::error::Error>> {
        let space = tempfile::tempdir()?;
        let mut store = Store::default();
        let wanted = guesses(&["mirar", " de   repente ", "Mirar", "...", "todavía"]);
        let saved = crutch_words(space.path(), &mut store, Some(wanted))?;
        assert_eq!(saved, ["mirar", "de repente", "todavía"]);
        assert_eq!(crutch_words(space.path(), &mut store, None)?, saved);
        let file: Value =
            serde_json::from_slice(&std::fs::read(space.path().join(".vivarium/space.json"))?)?;
        assert_eq!(file["craft"]["crutchWords"], serde_json::json!(saved));
        Ok(())
    }

    #[test]
    fn ignoring_a_word_is_kept_in_the_work_and_restoring_marks_it_again()
    -> Result<(), Box<dyn std::error::Error>> {
        let work = tempfile::tempdir()?;
        let mut store = Store::default();
        ignore(
            work.path(),
            &mut store,
            IgnoreEdit::Word {
                word: "tristesa".into(),
            },
        )?;
        ignore(
            work.path(),
            &mut store,
            IgnoreEdit::Word {
                word: "Tristesa".into(),
            },
        )?;
        ignore(
            work.path(),
            &mut store,
            IgnoreEdit::Name { word: "Ris".into() },
        )?;
        let list = ignored(work.path())?;
        assert_eq!(
            (list.words.as_slice(), list.names.as_slice()),
            (&["tristesa".to_owned()][..], &["Ris".to_owned()][..])
        );
        assert!(work.path().join(".vivarium/spelling-ignored.json").exists());
        assert!(
            ignore(
                work.path(),
                &mut store,
                IgnoreEdit::Word {
                    word: "dos palabras".into()
                }
            )
            .is_err()
        );
        ignore(
            work.path(),
            &mut store,
            IgnoreEdit::Restore {
                word: "tristesa".into(),
            },
        )?;
        assert!(ignored(work.path())?.words.is_empty());
        Ok(())
    }

    #[test]
    fn an_ignored_word_is_accepted_only_in_its_work() {
        let names = Arc::new(RootNames::from_roots(Vec::new()));
        let paragraph = SpellingParagraph {
            id: "a".into(),
            text: "una tristesa".into(),
        };
        let range: Vec<_> = std::iter::once(4..12).collect();
        let plain = SpellingContext::new(
            SpellingSettings::default(),
            Arc::clone(&names),
            &IgnoredWords::default(),
        );
        assert_eq!(plain.result(&paragraph, range.clone()).ranges.len(), 1);
        let ignored = IgnoredWords {
            words: vec!["tristesa".into()],
            names: Vec::new(),
        };
        let kept = SpellingContext::new(SpellingSettings::default(), names, &ignored);
        assert!(kept.result(&paragraph, range).ranges.is_empty());
    }
}
