//! Finds the phrases a decision retired wherever the text still says them.
//!
//! The match is deterministic: it ignores capitals, accents (not the tilde of the ñ) and how much white space sits
//! between words, and it only takes whole words. A hit says where it is and carries the sentence it
//! is in, exactly as the text writes it, so a replacement can quote it.

use crate::base::letters::keeping_enye_chars;

/// One place a retired phrase is still told.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RetiredHit {
    /// The retired phrase that matched, as the decision wrote it.
    pub phrase: String,
    /// Where the match starts and ends in the text, in bytes.
    pub start: usize,
    /// Where the match ends.
    pub end: usize,
    /// The paragraph it is in, from zero.
    pub block: usize,
    /// The sentence that holds it, exactly as written, with its edges trimmed.
    pub quote: String,
}

/// A text as it compares, with the byte each character comes from: the letters of [`keeping_enye_chars`], and
/// any white space as one.
fn folded(text: &str) -> Vec<(usize, char)> {
    let spaced = |(at, c): (usize, char)| (at, if c.is_whitespace() { ' ' } else { c });
    keeping_enye_chars(text).into_iter().map(spaced).collect()
}

/// The characters a phrase is looked for by: one space between its words and none around it.
fn needle_of(phrase: &str) -> Vec<char> {
    let mut out: Vec<char> = Vec::new();
    for (_, c) in folded(phrase) {
        if c == ' ' && out.last().is_none_or(|last| *last == ' ') {
            continue;
        }
        out.push(c);
    }
    while out.last() == Some(&' ') {
        out.pop();
    }
    out
}

/// Every place of `text` that tells one of `phrases`, in the order of the text. A place that two
/// phrases share is reported once, for the longer phrase.
#[must_use]
pub fn find_retired(text: &str, phrases: &[String]) -> Vec<RetiredHit> {
    let hay = folded(text);
    let mut wanted: Vec<(&String, Vec<char>)> = phrases
        .iter()
        .map(|phrase| (phrase, needle_of(phrase)))
        .filter(|(_, needle)| !needle.is_empty())
        .collect();
    wanted.sort_by_key(|(_, needle)| std::cmp::Reverse(needle.len()));
    let mut spans: Vec<(usize, usize, &String)> = Vec::new();
    for (phrase, needle) in &wanted {
        let mut at = 0;
        while at < hay.len() {
            if let Some(end) = matches_at(&hay, at, needle, text) {
                let (start, stop) = (hay[at].0, end);
                if spans.iter().all(|(s, e, _)| stop <= *s || start >= *e) {
                    spans.push((start, stop, phrase));
                }
                at += needle.len().max(1);
            } else {
                at += 1;
            }
        }
    }
    spans.sort_by_key(|(start, _, _)| *start);
    spans
        .into_iter()
        .map(|(start, end, phrase)| RetiredHit {
            phrase: phrase.clone(),
            start,
            end,
            block: block_of(text, start),
            quote: sentence(text, start, end),
        })
        .collect()
}

/// The byte where a whole-word match of `needle` that starts at `hay[at]` ends, when there is one.
fn matches_at(hay: &[(usize, char)], at: usize, needle: &[char], text: &str) -> Option<usize> {
    if !starts_whole(hay, at, needle) {
        return None;
    }
    let mut index = at;
    for want in needle {
        if *want == ' ' {
            if !hay.get(index).is_some_and(|(_, c)| *c == ' ') {
                return None;
            }
            while hay.get(index).is_some_and(|(_, c)| *c == ' ') {
                index += 1;
            }
            continue;
        }
        if hay.get(index).map(|(_, c)| c) != Some(want) {
            return None;
        }
        index += 1;
    }
    let end = hay.get(index).map_or(text.len(), |(offset, _)| *offset);
    ends_whole(hay, index, needle).then_some(end)
}

/// Whether a match that starts at `hay[at]` does not begin in the middle of a word.
fn starts_whole(hay: &[(usize, char)], at: usize, needle: &[char]) -> bool {
    let word = needle.first().is_some_and(|c| c.is_alphanumeric());
    !word || at == 0 || !hay[at - 1].1.is_alphanumeric()
}

/// Whether a match that ends before `hay[index]` does not end in the middle of a word.
fn ends_whole(hay: &[(usize, char)], index: usize, needle: &[char]) -> bool {
    let word = needle.last().is_some_and(|c| c.is_alphanumeric());
    !word || !hay.get(index).is_some_and(|(_, c)| c.is_alphanumeric())
}

fn block_of(text: &str, at: usize) -> usize {
    let mut block = 0;
    let mut blank = false;
    let mut started = false;
    for (offset, line) in line_offsets(text) {
        if offset > at {
            break;
        }
        if line.trim().is_empty() {
            blank = true;
        } else {
            if blank && started {
                block += 1;
            }
            blank = false;
            started = true;
        }
    }
    block
}

fn line_offsets(text: &str) -> impl Iterator<Item = (usize, &str)> {
    let mut offset = 0;
    text.split_inclusive('\n').map(move |line| {
        let here = offset;
        offset += line.len();
        (here, line)
    })
}

/// The sentence around `start..end`: from after the previous full stop, question or exclamation mark,
/// or line break, to its own end, with the white space at the edges left out.
fn sentence(text: &str, start: usize, end: usize) -> String {
    let stops = |c: char| matches!(c, '.' | '!' | '?' | '\n' | '…');
    let from = text[..start]
        .char_indices()
        .rev()
        .find(|(_, c)| stops(*c))
        .map_or(0, |(at, c)| at + c.len_utf8());
    let to = text[end..]
        .char_indices()
        .find(|(_, c)| stops(*c))
        .map_or(text.len(), |(at, c)| {
            end + at + if c == '\n' { 0 } else { c.len_utf8() }
        });
    text[from..to].trim().to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn phrases(list: &[&str]) -> Vec<String> {
        list.iter().map(|phrase| (*phrase).to_owned()).collect()
    }

    #[test]
    fn an_n_with_a_tilde_is_one_however_the_text_and_the_phrase_write_it() {
        for text in ["La pen\u{303}a blanca.", "La peña blanca."] {
            for phrase in ["peñ\u{61} blanca", "PEN\u{303}A BLANCA"] {
                let found = find_retired(text, &phrases(&[phrase]));
                assert_eq!(found.len(), 1, "{phrase:?} in {text:?}");
                assert_eq!(found[0].end, text.len() - 1);
            }
            assert!(
                find_retired(text, &phrases(&["pena blanca"])).is_empty(),
                "{text:?}"
            );
        }
    }

    #[test]
    fn a_phrase_is_found_whatever_the_capitals_accents_and_spaces() {
        let text = "Nora llegó tarde.\n\nEdith PIDE  otra\npareja de baile. Nadie contestó.";
        let found = find_retired(text, &phrases(&["Edith pide otra pareja de bailé"]));
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].block, 1);
        assert_eq!(found[0].quote, "Edith PIDE  otra\npareja de baile.");
        assert!(text.contains(&found[0].quote));
    }

    #[test]
    fn only_whole_words_count() {
        let found = find_retired("El casamiento y su mar.", &phrases(&["asa", "mar"]));
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].phrase, "mar");
    }

    #[test]
    fn the_longer_phrase_takes_a_place_two_phrases_share() {
        let found = find_retired(
            "Dejó el farol encendido.",
            &phrases(&["farol", "el farol encendido"]),
        );
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].phrase, "el farol encendido");
    }

    #[test]
    fn the_quote_is_the_sentence_and_hits_come_in_text_order() {
        let text = "Primera frase. Iris dijo «nunca»! Luego, nunca más. Fin.";
        let found = find_retired(text, &phrases(&["nunca más", "nunca"]));
        assert_eq!(found.len(), 2);
        assert_eq!(found[0].quote, "Iris dijo «nunca»!");
        assert_eq!(found[1].quote, "Luego, nunca más.");
        assert!(found[0].start < found[1].start);
    }

    #[test]
    fn nothing_is_found_for_an_empty_phrase_or_a_text_without_it() {
        assert!(find_retired("Texto limpio.", &phrases(&["", "  ", "otra pareja"])).is_empty());
        assert!(find_retired("", &phrases(&["a"])).is_empty());
    }

    #[test]
    fn a_decomposed_accent_matches_the_composed_one() {
        let found = find_retired("Iri\u{301}s volvió al muelle.", &phrases(&["Iris volvió"]));
        assert_eq!(found.len(), 1);
    }
}
