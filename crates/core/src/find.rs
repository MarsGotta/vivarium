//! «Buscar en toda la obra» (P24): where a text says exactly what the author wrote. Whole words, one right
//! after another; capitals, accents and diaeresis do not matter, but ñ is another letter; signs and dashes
//! do not count. What is searched is the text as it is shown, so no Markdown mark is found or seen.
//!
//! This is not the search the agents' tools use (`search`), which matches the start of words anywhere in a
//! passage. Only the way a letter is stripped of its marks is shared.

use std::ops::Range;

use unicode_normalization::{UnicodeNormalization, char::is_combining_mark};
use unicode_segmentation::UnicodeSegmentation;

use crate::craft::content_word;
use crate::search::letters_of;

const TILDE: char = '\u{303}';

/// The words looked for, one right after another.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Phrase {
    /// The folded words, with a space around each.
    needle: String,
    words: usize,
}

impl Phrase {
    /// Reads what the author wrote; none when it holds no word.
    #[must_use]
    pub fn parse(asked: &str) -> Option<Self> {
        let words: Vec<String> = word_spans(asked)
            .into_iter()
            .map(|span| folded(&asked[span]))
            .collect();
        (!words.is_empty()).then(|| Self {
            needle: format!(" {} ", words.join(" ")),
            words: words.len(),
        })
    }
}

/// The words of a phrase of several that are worth looking for one by one, as written and in lower case,
/// each once: not the short ones nor the function words, which are everywhere.
#[must_use]
pub fn words_alone(asked: &str) -> Vec<String> {
    let spans = word_spans(asked);
    if spans.len() < 2 {
        return Vec::new();
    }
    let mut seen = Vec::new();
    let mut words = Vec::new();
    for span in spans {
        let word = asked[span].nfc().collect::<String>().to_lowercase();
        let key = folded(&word);
        if content_word(&word) && !seen.contains(&key) {
            seen.push(key);
            words.push(word);
        }
    }
    words
}

/// Characters that are in a word without being seen: they neither end it nor count.
fn unseen(ch: char) -> bool {
    matches!(
        ch,
        '\u{ad}' | '\u{200b}'..='\u{200d}' | '\u{2060}' | '\u{feff}'
    )
}

/// The bytes of each word of a text: letters and digits with their marks. Anything else parts two words.
fn word_spans(text: &str) -> Vec<Range<usize>> {
    let mut spans = Vec::new();
    let mut open: Option<Range<usize>> = None;
    for (at, ch) in text.char_indices() {
        let end = at + ch.len_utf8();
        match &mut open {
            Some(span) if ch.is_alphanumeric() || is_combining_mark(ch) || unseen(ch) => {
                span.end = end;
            }
            None if ch.is_alphanumeric() => open = Some(at..end),
            _ => spans.extend(open.take()),
        }
    }
    spans.extend(open);
    spans
}

/// A word as it compares. The tilde of an ñ stays, whether the text writes it as one character or two.
fn folded(word: &str) -> String {
    let mut out = String::with_capacity(word.len());
    for part in word.nfd().filter(|ch| !unseen(*ch)) {
        if part == TILDE && out.ends_with('n') {
            out.push(TILDE);
        } else {
            out.extend(letters_of(part));
        }
    }
    out
}

/// A piece cut where a line of dialogue opens after the end of a sentence. The Unicode rules take a dash
/// as going on with what came before («calla. —¿Vienes?»).
fn before_dialogue(start: usize, piece: &str) -> Vec<(usize, &str)> {
    let mut cuts = vec![0];
    for (at, _) in piece.match_indices(['—', '–']) {
        let before = &piece[..at];
        let ended = before.trim_end().len() < before.len()
            && before.trim_end().ends_with(['.', '!', '?', '…']);
        let opens = piece[at..]
            .chars()
            .find(|ch| ch.is_alphabetic())
            .is_some_and(char::is_uppercase);
        if ended && opens {
            cuts.push(at);
        }
    }
    cuts.push(piece.len());
    cuts.windows(2)
        .map(|cut| (start + cut[0], &piece[cut[0]..cut[1]]))
        .collect()
}

/// A sentence that holds what is looked for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sentence {
    /// Which sentences of the text it is, first to last: more than one only when a match runs over them.
    pub sentences: Range<usize>,
    /// Its bytes in the text.
    pub at: Range<usize>,
    /// The bytes of the text each match takes, in order, without overlaps.
    pub matches: Vec<Range<usize>>,
}

/// A stretch of shown text made ready to be searched many times.
#[derive(Debug, Clone, Default)]
pub struct Findable {
    text: String,
    /// The folded words with a space around each.
    folded: String,
    /// For each word, where it starts in `folded` and the bytes it takes in `text`.
    words: Vec<(usize, Range<usize>)>,
}

impl Findable {
    #[must_use]
    pub fn new(text: String) -> Self {
        let mut all = String::from(" ");
        let words = word_spans(&text)
            .into_iter()
            .map(|span| {
                let start = all.len();
                all.push_str(&folded(&text[span.clone()]));
                all.push(' ');
                (start, span)
            })
            .collect();
        Self {
            text,
            folded: all,
            words,
        }
    }

    /// The text as it is shown.
    #[must_use]
    pub fn text(&self) -> &str {
        &self.text
    }

    /// The bytes of each place the phrase stands, in order; two that overlap are one.
    #[must_use]
    pub fn matches(&self, phrase: &Phrase) -> Vec<Range<usize>> {
        let mut found: Vec<Range<usize>> = Vec::new();
        let mut from = 0;
        while let Some(at) = self.folded[from..].find(&phrase.needle) {
            let space = from + at;
            let first = self.words.partition_point(|(start, _)| *start <= space);
            let range = self.words[first].1.start..self.words[first + phrase.words - 1].1.end;
            match found.last_mut() {
                Some(last) if range.start < last.end => last.end = range.end,
                _ => found.push(range),
            }
            from = space + 1;
        }
        found
    }

    /// The bytes of each sentence, without the spaces around it. What goes on in lower case, as the
    /// words after a line of dialogue do, is the same sentence.
    #[must_use]
    pub fn sentences(&self) -> Vec<Range<usize>> {
        let mut sentences: Vec<Range<usize>> = Vec::new();
        let mut broken = true;
        let pieces = self.text.split_sentence_bound_indices();
        for (start, piece) in pieces.flat_map(|(start, piece)| before_dialogue(start, piece)) {
            let trimmed = piece.trim();
            if !trimmed.is_empty() {
                let from = start + (piece.len() - piece.trim_start().len());
                let goes_on = trimmed
                    .chars()
                    .find(|ch| ch.is_alphabetic())
                    .is_some_and(char::is_lowercase);
                match sentences.last_mut() {
                    Some(last) if goes_on && !broken => last.end = from + trimmed.len(),
                    _ => sentences.push(from..from + trimmed.len()),
                }
                broken = false;
            }
            broken |= piece.contains('\n');
        }
        sentences
    }

    /// The sentences that hold the phrase, each once with every match in it.
    #[must_use]
    pub fn find(&self, phrase: &Phrase) -> Vec<Sentence> {
        let matches = self.matches(phrase);
        if matches.is_empty() {
            return Vec::new();
        }
        let sentences = self.sentences();
        let mut found: Vec<Sentence> = Vec::new();
        for hit in matches {
            let first = sentences.partition_point(|sentence| sentence.end <= hit.start);
            let after = sentences.partition_point(|sentence| sentence.start < hit.end);
            match found.last_mut() {
                Some(last) if first < last.sentences.end => {
                    last.sentences.end = last.sentences.end.max(after);
                    last.at.end = sentences[last.sentences.end - 1].end;
                    last.matches.push(hit);
                }
                _ => found.push(Sentence {
                    sentences: first..after,
                    at: sentences[first].start..sentences[after - 1].end,
                    matches: vec![hit],
                }),
            }
        }
        found
    }
}

#[cfg(test)]
#[path = "find_tests.rs"]
mod tests;
