//! How two words are compared. Each fold gives the same answer whether an accent is written in one
//! character with its letter or in two, as text that comes from another program may write it.
//!
//! What they do with accents, and above all with the ñ, is what sets them apart:
//! - [`exact`] keeps every accent. For the names in a work, where «mama» is not «mamá».
//! - [`keeping_enye`] sets accents aside and keeps the ñ, a letter of its own in Spanish («peña» is
//!   not «pena»). For what the author wrote against what she, the kit or a decision names.
//! - [`bare`] sets every mark aside, so ñ is n. For what is typed in a hurry or by an assistant, where
//!   «otono» must find «otoño», and for the words a part is counted by.

use std::ops::Range;

use icu_casemap::CaseMapper;
use unicode_normalization::{UnicodeNormalization, char::is_combining_mark};

const TILDE: char = '\u{303}';

/// A text without its case, however its accents are written.
#[must_use]
pub fn exact(text: &str) -> String {
    CaseMapper::new()
        .fold_string(&composed(text))
        .nfc()
        .collect()
}

/// A text with each accent in one character with its letter: two names that a Mac's or an iPhone's disk
/// takes for the same one, whichever way each was written, come to the same.
#[must_use]
pub fn composed(text: &str) -> String {
    text.nfc().collect()
}

/// A text without case and accents, the ñ aside.
#[must_use]
pub fn keeping_enye(text: &str) -> String {
    keeping_enye_chars(text)
        .into_iter()
        .map(|(_, ch)| ch)
        .collect()
}

/// The characters of [`keeping_enye`], each with the byte of the text it comes from. A tilde written
/// apart joins its n.
pub(crate) fn keeping_enye_chars(text: &str) -> Vec<(usize, char)> {
    let mut out: Vec<(usize, char)> = Vec::new();
    for (at, ch) in text.char_indices() {
        for part in std::iter::once(ch).nfd() {
            match out.last_mut() {
                Some((_, last)) if part == TILDE && *last == 'n' => *last = 'ñ',
                _ if is_combining_mark(part) => {}
                _ => out.extend(part.to_lowercase().map(|lower| (at, lower))),
            }
        }
    }
    out
}

/// A text without case and without any mark, ñ included.
#[must_use]
pub fn bare(text: &str) -> String {
    exact(text)
        .nfd()
        .filter(|ch| !is_combining_mark(*ch))
        .collect()
}

/// What one character compares as in [`bare`], for a fold that has to know where each letter was.
pub fn bare_letters(ch: char) -> impl Iterator<Item = char> {
    std::iter::once(ch)
        .nfd()
        .filter(|part| !is_combining_mark(*part))
        .flat_map(char::to_lowercase)
}

/// A text as it is compared, with where in the original each of its bytes came from. Each search says
/// what a character compares as, and leaves out the ones that count for nothing.
#[derive(Debug, Default)]
pub struct Folded {
    text: String,
    from: Vec<Range<usize>>,
}

impl Folded {
    #[must_use]
    pub fn text(&self) -> &str {
        &self.text
    }

    /// Writes `letters` for the character `ch` that starts at byte `at` of the original. A mark that
    /// writes none stays with the letter before it, as an accent written apart does.
    pub fn add(&mut self, at: usize, ch: char, letters: impl IntoIterator<Item = char>) {
        let source = at..at + ch.len_utf8();
        let before = self.text.len();
        self.text.extend(letters);
        let written = self.text.len() - before;
        self.from
            .extend(std::iter::repeat_n(source.clone(), written));
        if written == 0 && is_combining_mark(ch) {
            self.keep(source);
        }
    }

    fn keep(&mut self, mark: Range<usize>) {
        let touching = self.from.iter_mut().rev();
        for letter in touching.take_while(|letter| letter.end == mark.start) {
            letter.end = mark.end;
        }
    }

    /// The bytes of the original that a range of the folded text stands for.
    #[must_use]
    pub fn source(&self, range: Range<usize>) -> Range<usize> {
        let end_of_all = self.from.last().map_or(0, |last| last.end);
        let start = self
            .from
            .get(range.start)
            .map_or(end_of_all, |from| from.start);
        let last = range.end.checked_sub(1).and_then(|at| self.from.get(at));
        start..last.map_or(start, |from| from.end).max(start)
    }
}

/// A word as what the author wrote and what the kit says are compared.
pub(crate) fn word_fold(word: &str) -> String {
    keeping_enye(word.trim())
}

/// A file name made of a title: lowercase, no accents, words joined by hyphens.
#[must_use]
pub fn slug(title: &str) -> String {
    let mut out = String::new();
    for c in title.chars().flat_map(bare_letters) {
        if c.is_alphanumeric() {
            out.push(c);
        } else if !out.ends_with('-') && !out.is_empty() {
            out.push('-');
        }
    }
    out.trim_end_matches('-').to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_fold_reads_an_accent_the_same_written_together_or_apart() {
        for text in ["PEÑA Víspera", "PEN\u{303}A Vi\u{301}spera", "peña víspera"] {
            assert_eq!(exact(text), "peña víspera", "{text:?}");
            assert_eq!(keeping_enye(text), "peña vispera", "{text:?}");
            assert_eq!(bare(text), "pena vispera", "{text:?}");
        }
    }

    #[test]
    fn a_folded_text_leads_back_to_the_letters_it_came_from_with_their_accents() {
        for source in ["un café, sí", "un cafe\u{301}, si\u{301}"] {
            let mut folded = Folded::default();
            for (at, ch) in source.char_indices() {
                folded.add(at, ch, bare_letters(ch));
            }
            assert_eq!(folded.text(), "un cafe, si");
            let found = folded.source(3..7);
            assert_eq!(bare(&source[found.clone()]), "cafe", "{source:?}");
            assert_eq!(
                &source[found.end..],
                &source[source.find(',').unwrap_or(0)..]
            );
        }
    }

    #[test]
    fn a_title_becomes_a_file_name_without_accents() {
        assert_eq!(slug("Theo y Nora, después"), "theo-y-nora-despues");
        assert_eq!(slug("Nora Vance"), "nora-vance");
    }
}
