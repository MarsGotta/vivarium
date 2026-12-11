//! Deterministic name matching over the plain text the editor shows.

use std::{
    collections::{BTreeMap, BTreeSet},
    ops::Range,
};

use icu_casemap::CaseMapper;
use unicode_normalization::{UnicodeNormalization, char::is_combining_mark};
use unicode_segmentation::UnicodeSegmentation;

/// An occurrence in a paragraph, with its source text range and enclosing sentence.
#[derive(Debug, PartialEq, Eq)]
pub struct Appearance<'a> {
    /// The matching root.
    pub root: &'a str,
    /// The UTF-8 byte range in the original paragraph.
    pub range: Range<usize>,
    /// The sentence as the author wrote it.
    pub sentence: &'a str,
}

/// Names and aliases indexed by their first character.
#[derive(Default)]
pub struct MentionNames(BTreeMap<char, Vec<(String, String)>>);

impl MentionNames {
    /// Makes a matcher from pairs of root ids and declared names.
    pub fn new<'a>(names: impl IntoIterator<Item = (&'a str, &'a str)>) -> Self {
        let mut entries = BTreeMap::<_, Vec<_>>::new();
        for (root, name) in names {
            let name = fold(name.trim());
            if let Some(first) = name.chars().next() {
                entries
                    .entry(first)
                    .or_default()
                    .push((name, root.to_owned()));
            }
        }
        for group in entries.values_mut() {
            group.sort_by(|(a, ar), (b, br)| {
                b.len()
                    .cmp(&a.len())
                    .then_with(|| ar.cmp(br))
                    .then_with(|| a.cmp(b))
            });
            group.dedup();
        }
        Self(entries)
    }

    /// All whole names at each position, including overlapping names and shared aliases.
    pub fn appearances<'a>(&'a self, paragraph: &'a str) -> Vec<Appearance<'a>> {
        let (folded, edges) = projection(paragraph);
        let mut sentences = paragraph.split_sentence_bound_indices().peekable();
        let mut result = Vec::new();
        for (start, first) in folded.char_indices() {
            if folded[..start].chars().next_back().is_some_and(word) {
                continue;
            }
            let Some(from) = edges.get(&start) else {
                continue;
            };
            let Some(names) = self.0.get(&first) else {
                continue;
            };
            let mut matched = BTreeSet::new();
            for (name, root) in names {
                let Some(to) = match_end(&folded, start, name, &edges) else {
                    continue;
                };
                if !matched.insert(root) {
                    continue;
                }
                while sentences
                    .peek()
                    .is_some_and(|(at, text)| at + text.len() <= *from)
                {
                    sentences.next();
                }
                let sentence = sentences.peek().map_or(paragraph, |(_, text)| text.trim());
                result.push(Appearance {
                    root,
                    range: *from..to,
                    sentence,
                });
            }
        }
        result
    }
}

fn match_end(
    folded: &str,
    start: usize,
    name: &str,
    edges: &BTreeMap<usize, usize>,
) -> Option<usize> {
    let end = start + name.len();
    (folded[start..].starts_with(name) && !folded[end..].chars().next().is_some_and(word))
        .then(|| edges.get(&end).copied())
        .flatten()
}

fn word(ch: char) -> bool {
    ch.is_alphanumeric() || is_combining_mark(ch) || ch == '_'
}

/// Whether two spellings are equivalent to the name matcher.
#[must_use]
pub fn same_name(a: &str, b: &str) -> bool {
    fold(a.trim()) == fold(b.trim())
}

/// Folds case and Unicode composition while preserving accents.
#[must_use]
pub fn fold(text: &str) -> String {
    let canonical: String = text.nfc().collect();
    CaseMapper::new().fold_string(&canonical).nfc().collect()
}

fn projection(text: &str) -> (String, BTreeMap<usize, usize>) {
    let mut folded = String::new();
    let mut edges = BTreeMap::new();
    for (offset, cluster) in text.grapheme_indices(true) {
        edges.insert(folded.len(), offset);
        folded.push_str(&fold(cluster));
    }
    edges.insert(folded.len(), text.len());
    (folded, edges)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_names_use_spanish_accents_and_keep_original_ranges_and_sentences() {
        let names = MentionNames::new([
            ("a", "Año"),
            ("b", "Vigía"),
            ("c", "Nora"),
            ("c", "Nora Vance"),
        ]);
        let text = "👋 ¡AN\u{303}O! El ano y el año_2. VIGI\u{301}A vio a Nora Vance.";
        let actual: Vec<_> = names
            .appearances(text)
            .iter()
            .map(|m| (m.root, &text[m.range.clone()], m.sentence))
            .collect();
        assert_eq!(
            actual,
            [
                ("a", "AN\u{303}O", "👋 ¡AN\u{303}O!"),
                ("b", "VIGI\u{301}A", "VIGI\u{301}A vio a Nora Vance."),
                ("c", "Nora Vance", "VIGI\u{301}A vio a Nora Vance."),
            ]
        );
    }
    #[test]
    fn overlapping_names_keep_distinct_roots_and_use_full_unicode_folding() {
        let names = MentionNames::new([
            ("river", "Río"),
            ("place", "Río Grande"),
            ("shared", "Río"),
            ("sigma", "ΟΣ"),
            ("street", "Straße"),
        ]);
        let text = "RÍO Grande, ς, ος, STRASSE.";
        let hits: Vec<_> = names
            .appearances(text)
            .into_iter()
            .map(|hit| (hit.root, &text[hit.range]))
            .collect();
        assert_eq!(
            hits,
            [
                ("place", "RÍO Grande"),
                ("river", "RÍO"),
                ("shared", "RÍO"),
                ("sigma", "ος"),
                ("street", "STRASSE")
            ]
        );
    }
}
