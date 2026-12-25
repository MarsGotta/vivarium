//! Looking for words in the author's text: diacritics and capitals do not matter, every word has to
//! be in the same passage, and what comes back is cut from the saved text itself, so it can be quoted.

use std::ops::Range;

use unicode_normalization::{UnicodeNormalization, char::is_combining_mark};
use unicode_segmentation::UnicodeSegmentation;

/// The pairs of marks that make a phrase of what is between them.
const QUOTES: [(char, char); 3] = [('«', '»'), ('“', '”'), ('"', '"')];

/// What is looked for: words that may stand anywhere in a passage, and phrases that stand as written.
#[derive(Debug, PartialEq, Eq)]
pub struct SearchWords {
    words: Vec<String>,
    phrases: Vec<String>,
}

/// A passage that holds everything looked for.
#[derive(Debug, PartialEq, Eq)]
pub struct SearchMatch {
    /// How well it holds it: a whole word counts twice as much as the start of a longer one.
    pub score: usize,
    /// The bytes of the passage where the first of it stands.
    pub at: Range<usize>,
}

impl SearchWords {
    /// Reads what was asked for; none when there is nothing to look for.
    #[must_use]
    pub fn parse(asked: &str) -> Option<Self> {
        let (rest, quoted) = phrases_of(asked);
        let words: Vec<String> = rest
            .split_whitespace()
            .map(|word| Folded::of(word.trim_matches(|ch: char| !ch.is_alphanumeric())).text)
            .filter(|word| !word.is_empty())
            .collect();
        let phrases: Vec<String> = quoted
            .iter()
            .map(|phrase| Folded::of(phrase.trim()).text)
            .filter(|phrase| !phrase.is_empty())
            .collect();
        (!words.is_empty() || !phrases.is_empty()).then_some(Self { words, phrases })
    }

    /// Whether `passage` holds every word, at the start of a word of its own, and every phrase whole.
    #[must_use]
    pub fn find(&self, passage: &str) -> Option<SearchMatch> {
        let folded = Folded::of(passage);
        let words = self.words.iter().map(|word| (word, false));
        let phrases = self.phrases.iter().map(|phrase| (phrase, true));
        let mut score = 0;
        let mut first: Option<Range<usize>> = None;
        for (wanted, whole) in words.chain(phrases) {
            let found = folded.occurrences(wanted, whole);
            let (at, _) = found.first()?;
            if first.as_ref().is_none_or(|held| at.start < held.start) {
                first = Some(at.clone());
            }
            score += found
                .iter()
                .map(|(_, ends)| 1 + usize::from(*ends))
                .sum::<usize>();
        }
        first.map(|at| SearchMatch { score, at })
    }
}

/// What is outside quotation marks, and each phrase inside them. A mark that is never closed is a
/// mark like any other.
fn phrases_of(asked: &str) -> (String, Vec<String>) {
    let mut rest = String::new();
    let mut phrases = Vec::new();
    let mut left = asked;
    while let Some((at, open, close)) = next_quote(left) {
        let inside = &left[at + open.len_utf8()..];
        let Some(end) = inside.find(close) else {
            break;
        };
        rest.push_str(&left[..at]);
        rest.push(' ');
        phrases.push(inside[..end].to_owned());
        left = &inside[end + close.len_utf8()..];
    }
    rest.push_str(left);
    (rest, phrases)
}

fn next_quote(text: &str) -> Option<(usize, char, char)> {
    text.char_indices().find_map(|(at, ch)| {
        QUOTES
            .iter()
            .find(|(open, _)| *open == ch)
            .map(|(open, close)| (at, *open, *close))
    })
}

/// What a character compares as: its letters in lower case, without the marks over or under them.
pub(crate) fn letters_of(ch: char) -> impl Iterator<Item = char> {
    std::iter::once(ch)
        .nfd()
        .filter(|part| !is_combining_mark(*part))
        .flat_map(char::to_lowercase)
}

/// A passage as it compares: lower case, without accents or emphasis marks, one space for any run of
/// them, and for each of its bytes the bytes of the passage it came from.
struct Folded {
    text: String,
    from: Vec<Range<usize>>,
}

impl Folded {
    fn of(passage: &str) -> Self {
        let mut folded = Self {
            text: String::new(),
            from: Vec::new(),
        };
        for (at, ch) in passage.char_indices() {
            let source = at..at + ch.len_utf8();
            if ch.is_whitespace() {
                if !folded.text.ends_with(' ') {
                    folded.push(' ', &source);
                }
            } else if !matches!(ch, '*' | '_') {
                for part in letters_of(ch) {
                    folded.push(part, &source);
                }
            }
        }
        folded
    }

    fn push(&mut self, ch: char, source: &Range<usize>) {
        self.text.push(ch);
        self.from
            .extend(std::iter::repeat_n(source.clone(), ch.len_utf8()));
    }

    /// Where `wanted` starts a word, with whether it also ends one; only those when `whole`.
    fn occurrences(&self, wanted: &str, whole: bool) -> Vec<(Range<usize>, bool)> {
        let letter = |ch: Option<char>| ch.is_some_and(char::is_alphanumeric);
        self.text
            .match_indices(wanted)
            .filter(|(at, _)| {
                !(letter(wanted.chars().next()) && letter(self.text[..*at].chars().next_back()))
            })
            .filter_map(|(at, _)| {
                let end = at + wanted.len();
                let ends = !letter(self.text[end..].chars().next());
                (ends || !whole).then(|| (self.from[at].start..self.from[end - 1].end, ends))
            })
            .collect()
    }
}

/// The words of `passage` around `at`, exactly as they are written and in at most `limit` characters:
/// the whole passage when it fits, else the sentences around the place, else a stretch of one.
#[must_use]
pub fn excerpt<'a>(passage: &'a str, at: &Range<usize>, limit: usize) -> &'a str {
    let fits = |range: &Range<usize>| passage[range.clone()].trim().chars().count() <= limit;
    let whole = 0..passage.len();
    if fits(&whole) {
        return passage.trim();
    }
    let sentences: Vec<Range<usize>> = passage
        .split_sentence_bound_indices()
        .map(|(start, sentence)| start..start + sentence.len())
        .collect();
    let first = sentences.iter().position(|range| range.end > at.start);
    let last = sentences.iter().position(|range| range.end >= at.end);
    let (Some(mut first), Some(mut last)) = (first, last) else {
        return stretch(passage, at, limit);
    };
    if !fits(&(sentences[first].start..sentences[last].end)) {
        return stretch(passage, at, limit);
    }
    while last + 1 < sentences.len() && fits(&(sentences[first].start..sentences[last + 1].end)) {
        last += 1;
    }
    while first > 0 && fits(&(sentences[first - 1].start..sentences[last].end)) {
        first -= 1;
    }
    passage[sentences[first].start..sentences[last].end].trim()
}

/// At most `limit` characters from a little before the place, starting and ending between words.
fn stretch<'a>(passage: &'a str, at: &Range<usize>, limit: usize) -> &'a str {
    let lead = passage[..at.start]
        .char_indices()
        .rev()
        .nth(limit / 3)
        .map_or(0, |(start, _)| start);
    let start = passage[lead..at.start]
        .find(char::is_whitespace)
        .filter(|_| lead > 0)
        .map_or(lead, |space| lead + space);
    let rest = passage[start..].trim_start();
    let Some((end, _)) = rest.char_indices().nth(limit) else {
        return rest.trim_end();
    };
    let cut = rest[..end].rfind(char::is_whitespace).unwrap_or(end);
    rest[..cut].trim_end()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn found<'a>(asked: &str, passage: &'a str) -> Option<&'a str> {
        let hit = SearchWords::parse(asked)?.find(passage)?;
        Some(&passage[hit.at])
    }

    #[test]
    fn accents_and_capitals_do_not_decide_a_match_and_the_saved_words_come_back() {
        assert_eq!(found("GASOLEO", "Olía a gasóleo frío."), Some("gasóleo"));
        assert_eq!(found("gasóleo", "OLIA A GASOLEO."), Some("GASOLEO"));
    }

    #[test]
    fn every_word_has_to_be_there_and_starts_a_word_of_its_own() {
        assert!(found("faro apagado", "El faro seguía apagado.").is_some());
        assert_eq!(found("faro barca", "El faro seguía apagado."), None);
        assert_eq!(found("mar", "La marea sube."), Some("mar"));
        assert_eq!(found("mar", "Vino a tomar algo."), None);
    }

    #[test]
    fn a_phrase_stands_as_written_between_either_quotation_marks() {
        let passage = "Cuando la campana dio las diez, Iris se volvió.";
        assert!(found("«campana dio las diez»", passage).is_some());
        assert!(found("\"las diez\" iris", passage).is_some());
        assert_eq!(found("«diez las»", passage), None);
        assert_eq!(found("«campa»", passage), None);
    }

    #[test]
    fn emphasis_marks_and_line_breaks_do_not_part_a_phrase() {
        assert_eq!(
            found("«nunca más»", "Dijo *nunca*\nmás."),
            Some("nunca*\nmás")
        );
    }

    #[test]
    fn nothing_to_look_for_is_no_search() {
        for empty in ["", "  ", "«»", "¿?"] {
            assert_eq!(SearchWords::parse(empty), None, "{empty}");
        }
    }

    #[test]
    fn a_whole_word_weighs_more_than_the_start_of_one() {
        let words = SearchWords::parse("mar").map(|words| {
            let score = |passage| words.find(passage).map(|hit| hit.score);
            (score("El mar."), score("La marea."))
        });
        assert_eq!(words, Some((Some(2), Some(1))));
    }

    #[test]
    fn a_long_passage_is_cut_to_its_sentences_without_changing_a_letter() {
        let filler = "El agua golpeaba los pilotes sin descanso. ".repeat(12);
        let passage = format!("{filler}La campana dio las diez. {filler}");
        let at = passage.find("campana").unwrap_or_default();
        let cut = excerpt(&passage, &(at..at + 7), 120);
        assert!(cut.chars().count() <= 120, "{cut}");
        assert!(cut.contains("La campana dio las diez."), "{cut}");
        assert!(passage.contains(cut));
    }

    #[test]
    fn a_sentence_longer_than_the_limit_is_cut_between_words() {
        let passage = format!("{}campana {}", "agua ".repeat(100), "sal ".repeat(100));
        let at = passage.find("campana").unwrap_or_default();
        let cut = excerpt(&passage, &(at..at + 7), 100);
        assert!(cut.chars().count() <= 100, "{cut}");
        assert!(cut.contains("campana"), "{cut}");
        assert!(passage.contains(cut));
        assert!(cut.starts_with("agua") && cut.ends_with("sal"), "{cut}");
    }
}
