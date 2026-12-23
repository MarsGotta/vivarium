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

    /// All whole names, with shared aliases: where a name stands inside a longer name of the paragraph («Atkinson» inside
    /// «Charlotte Atkinson», «Barnes» inside «Casa de los Barnes»), the longer one wins and the shorter does not count.
    pub fn appearances<'a>(&'a self, paragraph: &'a str) -> Vec<Appearance<'a>> {
        outermost(self.every_appearance(paragraph))
    }

    /// Every whole name at each position, overlapping ones included.
    fn every_appearance<'a>(&'a self, paragraph: &'a str) -> Vec<Appearance<'a>> {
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

/// The appearances no longer appearance holds: a name inside another, longer one is part of it. Two roots that share the
/// very same words both keep them.
fn outermost(found: Vec<Appearance<'_>>) -> Vec<Appearance<'_>> {
    let spans: Vec<Range<usize>> = found.iter().map(|hit| hit.range.clone()).collect();
    found
        .into_iter()
        .filter(|hit| {
            !spans.iter().any(|span| {
                span.start <= hit.range.start
                    && hit.range.end <= span.end
                    && span.len() > hit.range.len()
            })
        })
        .collect()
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

/// A capitalised word in the prose that looks like the name of a root and is not one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnknownName {
    /// The word as the author wrote it the first time.
    pub word: String,
    /// How many times it appears in the prose, capitalised in the middle of a sentence.
    pub count: usize,
    /// The block of its first appearance, counting every block of the branch from 0.
    pub block: usize,
    /// The root whose name or alias it abbreviates, and the word of that name it sits in.
    pub root: Option<(String, String)>,
}

/// The fewest letters a word needs to be taken for the abbreviation of a name.
const ABBREVIATION_LETTERS: usize = 3;
/// How many times a word the dictionary does not know has to appear before it is taken for a name.
const REPEATED_UNKNOWN: usize = 2;

/// Finds the capitalised words, in the middle of a sentence, that look like a root's name and are
/// not one. A word qualifies when it sits inside a word of a root name or alias (Ris in Iris), or
/// when `flagged` (the words the dictionary does not know) holds it and it appears twice or more.
/// Names, aliases and the words in `skip` never qualify. The same text always gives the same list.
#[must_use]
pub fn unknown_names(
    document: &crate::Document,
    names: &[(&str, &str)],
    flagged: &[String],
    skip: &[String],
) -> Vec<UnknownName> {
    let known: BTreeSet<String> = names
        .iter()
        .flat_map(|(_, name)| name.unicode_words().map(fold))
        .chain(skip.iter().map(|word| fold(word)))
        .collect();
    let flagged: BTreeSet<String> = flagged.iter().map(|word| fold(word)).collect();
    let mut found: BTreeMap<String, UnknownName> = BTreeMap::new();
    for (index, block) in document.blocks().iter().enumerate() {
        if block.kind != crate::BlockKind::Paragraph
            && !crate::blocks::fixed_is_prose(document.text_of(block))
        {
            continue;
        }
        let prose: String = crate::inline::publishing_runs(document.text_of(block))
            .into_iter()
            .map(|run| run.text)
            .collect();
        for (at, word) in prose.unicode_word_indices() {
            if !capitalised(word) || starts_sentence(&prose[..at]) {
                continue;
            }
            let key = fold(word);
            if known.contains(&key) {
                continue;
            }
            found
                .entry(key.clone())
                .and_modify(|entry| entry.count += 1)
                .or_insert_with(|| UnknownName {
                    word: word.to_owned(),
                    count: 1,
                    block: index,
                    root: abbreviated(&key, names),
                });
        }
    }
    let mut list: Vec<_> = found
        .into_iter()
        .filter(|(key, entry)| {
            entry.root.is_some() || (entry.count >= REPEATED_UNKNOWN && flagged.contains(key))
        })
        .map(|(_, entry)| entry)
        .collect();
    list.sort_by_key(|entry| entry.block);
    list
}

fn capitalised(word: &str) -> bool {
    word.chars().next().is_some_and(char::is_uppercase)
        && word.chars().skip(1).all(char::is_lowercase)
}

/// Whether the text before a word closes a sentence, or opens the paragraph or a line of dialogue.
pub(crate) fn starts_sentence(before: &str) -> bool {
    match before
        .trim_end_matches(|ch: char| ch.is_whitespace() || "—–-«»\"“”¿¡([".contains(ch))
        .chars()
        .next_back()
    {
        None => true,
        Some(ch) => matches!(ch, '.' | '!' | '?' | '…' | ':'),
    }
}

fn abbreviated(key: &str, names: &[(&str, &str)]) -> Option<(String, String)> {
    if key.chars().count() < ABBREVIATION_LETTERS {
        return None;
    }
    // Only a capitalised word of a name is a name a word can shorten: «Ris» in «Iris», never «Ada» in «cada».
    names.iter().find_map(|(root, name)| {
        name.unicode_words()
            .find(|word| {
                word.chars().next().is_some_and(char::is_uppercase)
                    && fold(word).len() > key.len()
                    && fold(word).contains(key)
            })
            .map(|word| ((*root).to_owned(), word.to_owned()))
    })
}

/// Whether two spellings are equivalent to the name matcher.
#[must_use]
pub fn same_name(a: &str, b: &str) -> bool {
    fold(a.trim()) == fold(b.trim())
}

/// Folds case and Unicode composition while preserving accents.
#[must_use]
pub fn fold(text: &str) -> String {
    CaseMapper::new()
        .fold_string(&composed(text))
        .nfc()
        .collect()
}

/// A text with each accent in one character with its letter: two names that a Mac's or an iPhone's disk takes for the same one,
/// whichever way each was written, come to the same.
#[must_use]
pub fn composed(text: &str) -> String {
    text.nfc().collect()
}

/// Whether an alias (in its folded form) is a whole word, or a run of whole words, of a root's name:
/// «Atkinson» in «Charlotte Atkinson», never in «Atkinsons» nor «Casa de los Atkinson-Pérez».
#[must_use]
pub fn alias_in_name(alias: &str, name: &str) -> bool {
    let words = |text: &str| -> Vec<String> {
        fold(text)
            .split(|ch: char| !ch.is_alphanumeric())
            .filter(|word| !word.is_empty())
            .map(str::to_owned)
            .collect()
    };
    let wanted = words(alias);
    let name = words(name);
    !wanted.is_empty()
        && name
            .windows(wanted.len())
            .any(|run| run == wanted.as_slice())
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

    #[test]
    fn an_alias_is_in_a_name_only_as_whole_words() {
        assert!(super::alias_in_name("atkinson", "Charlotte Atkinson"));
        assert!(super::alias_in_name("atkinson", "Lucinda  Atkinson"));
        assert!(super::alias_in_name("la casa", "La Casa del faro"));
        assert!(!super::alias_in_name("atkinson", "Los Atkinsons"));
        assert!(!super::alias_in_name("atkin", "Charlotte Atkinson"));
        assert!(!super::alias_in_name("", "Charlotte Atkinson"));
        assert!(super::alias_in_name("zoë", "Zoe Ëlling Zoë"));
    }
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
    fn a_name_inside_a_longer_one_counts_for_the_longer_and_folding_is_full_unicode() {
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
                ("sigma", "ος"),
                ("street", "STRASSE")
            ],
            "«Río» inside «Río Grande» is part of the longer name"
        );
        let hits: Vec<_> = names
            .appearances("El Río bajaba.")
            .into_iter()
            .map(|hit| hit.root)
            .collect();
        assert_eq!(
            hits,
            ["river", "shared"],
            "the same words keep every root that shares them"
        );
    }

    #[test]
    fn a_name_inside_a_longer_name_of_another_root_does_not_count() {
        let names = MentionNames::new([
            ("house", "Casa de los Vance"),
            ("house", "Vance"),
            ("nora", "Nora Vance"),
            ("nora", "Nora"),
            ("iris", "Iris Calloway"),
            ("iris", "Calloway"),
        ]);
        let roots = |text: &str| -> Vec<(String, String)> {
            names
                .appearances(text)
                .into_iter()
                .map(|hit| (hit.root.to_owned(), text[hit.range].to_owned()))
                .collect()
        };
        let pair = |root: &str, words: &str| (root.to_owned(), words.to_owned());
        assert_eq!(roots("Nora Vance llegó."), [pair("nora", "Nora Vance")]);
        assert_eq!(
            roots("Entró en la casa de los Vance."),
            [pair("house", "casa de los Vance")]
        );
        assert_eq!(
            roots("Iris Calloway miró a los dos Vance."),
            [pair("iris", "Iris Calloway"), pair("house", "Vance")],
            "a short name alone still counts; inside its own root's longer name it counts once"
        );
    }
}

#[cfg(test)]
mod unknown_name_tests {
    use super::*;
    use crate::Document;

    fn document(body: &str) -> Document {
        Document::parse(format!("---\ntype: Branch\n---\n\n{body}"))
    }

    const NAMES: [(&str, &str); 2] = [("iris", "Iris Calloway"), ("nora", "Nora")];

    #[test]
    fn an_abbreviation_of_a_name_is_found_with_its_root() {
        let found = unknown_names(&document("—Me quedo, Ris. Iris asintió."), &NAMES, &[], &[]);
        assert_eq!(
            found,
            vec![UnknownName {
                word: "Ris".to_owned(),
                count: 1,
                block: 0,
                root: Some(("iris".to_owned(), "Iris".to_owned())),
            }]
        );
    }

    #[test]
    fn a_word_inside_a_lowercase_word_of_a_name_is_no_abbreviation() {
        let names = [("devocion", "La devoción de cada día")];
        assert!(unknown_names(&document("Le digo a Ada que venga."), &names, &[], &[]).is_empty());
    }

    #[test]
    fn names_aliases_skipped_words_and_sentence_starts_never_count() {
        let body = "Ris abrió. Dijo Nora. Vio a Iris. Era tarde. —Ris, ven.";
        assert!(unknown_names(&document(body), &NAMES, &[], &[]).is_empty());
        let body = "Dijo Ris.";
        assert!(unknown_names(&document(body), &NAMES, &[], &["ris".to_owned()]).is_empty());
    }

    #[test]
    fn a_word_the_dictionary_does_not_know_needs_two_appearances() {
        let body = "Vio a Zeb. Luego llamó a Zeb. Y a Tomás.";
        assert!(unknown_names(&document(body), &NAMES, &[], &[]).is_empty());
        let flagged = ["Zeb".to_owned(), "Tomás".to_owned()];
        let found = unknown_names(&document(body), &NAMES, &flagged, &[]);
        assert_eq!(found.len(), 1);
        assert_eq!(
            (
                found[0].word.as_str(),
                found[0].count,
                found[0].root.is_none()
            ),
            ("Zeb", 2, true)
        );
    }
}
