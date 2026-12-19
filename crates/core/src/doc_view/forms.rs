//! The forms themselves: the bold lead, the status marker, what is kept for the end, the days, the parts and the
//! roots of one paragraph. Words are compared without case and without accents, as the author may write them.

use std::ops::Range;

use unicode_normalization::{UnicodeNormalization, char::is_combining_mark};

use super::{Day, Mark, ViewWords};
use crate::inline::Run;
use crate::mentions::MentionNames;

/// A text folded for comparison (no case, no accents), with the byte of the original each folded byte comes from.
pub(super) struct Folded {
    pub(super) text: String,
    map: Vec<usize>,
}

impl Folded {
    pub(super) fn of(source: &str) -> Self {
        let mut text = String::with_capacity(source.len());
        let mut map = Vec::with_capacity(source.len() + 1);
        for (at, ch) in source.char_indices() {
            for folded in ch.to_string().nfd().filter(|c| !is_combining_mark(*c)) {
                for lower in folded.to_lowercase() {
                    let before = text.len();
                    text.push(lower);
                    map.extend(std::iter::repeat_n(at, text.len() - before));
                }
            }
        }
        map.push(source.len());
        Self { text, map }
    }

    /// The bytes of the original a range of the folded text stands for.
    pub(super) fn source(&self, range: Range<usize>) -> Range<usize> {
        let end = self
            .map
            .get(range.end)
            .copied()
            .unwrap_or_else(|| self.map.last().copied().unwrap_or(0));
        self.map.get(range.start).copied().unwrap_or(end)..end
    }
}

pub(super) fn fold(text: &str) -> String {
    Folded::of(text).text
}

pub(super) fn same(a: &str, b: &str) -> bool {
    fold(a.trim()) == fold(b.trim())
}

/// The bold run or runs a paragraph opens with, up to its point or colon, and the runs after them, without the space
/// between. A paragraph all in bold is a lead with nothing after it.
pub(super) fn split_lead(runs: &[Run]) -> Option<(String, Vec<Run>)> {
    let first = runs.iter().position(|run| !run.text.is_empty())?;
    let bold = runs[first..]
        .iter()
        .take_while(|run| run.bold || run.text.is_empty())
        .count();
    if bold == 0 {
        return None;
    }
    let mut lead: String = runs[first..first + bold]
        .iter()
        .map(|run| run.text.as_str())
        .collect();
    let mut body: Vec<Run> = runs[first + bold..].to_vec();
    let closed = lead.trim_end().ends_with(['.', ':']);
    let follows = body
        .first()
        .and_then(|run| run.text.chars().next())
        .filter(|c| matches!(c, '.' | ':'));
    match (closed, follows) {
        (true, _) => {}
        (false, Some(point)) => {
            lead.push(point);
            if let Some(next) = body.first_mut() {
                next.text.remove(0);
            }
        }
        (false, None) if plain_of(&body).trim().is_empty() => {}
        _ => return None,
    }
    trim_start(&mut body);
    Some((lead.trim().to_owned(), body))
}

pub(super) fn plain_of(runs: &[Run]) -> String {
    runs.iter().map(|run| run.text.as_str()).collect()
}

fn trim_start(runs: &mut Vec<Run>) {
    while let Some(first) = runs.first_mut() {
        let kept = first.text.trim_start().len();
        first.text.drain(..first.text.len() - kept);
        if !first.text.is_empty() {
            break;
        }
        runs.remove(0);
    }
}

/// The lead's name and the marker it holds: a lead that is only a marker («Decidido.», «Propuesta.») names
/// nothing; one with a marker in brackets («El centro (decidido).») keeps its name without it.
pub(super) fn read_lead(lead: &str, words: &ViewWords) -> (Option<String>, Option<Mark>) {
    let name = lead.trim().trim_end_matches(['.', ':']).trim();
    if let Some(mark) = marker(name, words) {
        return (None, Some(mark));
    }
    match bracketed(name, words) {
        Some((range, mark)) => {
            let without = format!("{}{}", &name[..range.start], &name[range.end..]);
            (Some(without.trim().to_owned()), Some(mark))
        }
        None => (Some(name.to_owned()), None),
    }
}

/// What the words inside a marker say: a proposal, or a decision with who decided and when.
pub(super) fn marker(inner: &str, words: &ViewWords) -> Option<Mark> {
    let inner = inner.trim();
    if words.proposed.iter().any(|word| same(word, inner)) {
        return Some(Mark::Proposed);
    }
    let folded = fold(inner);
    let word = words
        .decided
        .iter()
        .map(|word| fold(word))
        .find(|word| starts_word(&folded, word))?;
    let rest = inner[Folded::of(inner).source(0..word.len()).end..].trim();
    decided(rest, words)
}

fn starts_word(text: &str, word: &str) -> bool {
    !word.is_empty()
        && text.starts_with(word)
        && !text[word.len()..].starts_with(char::is_alphanumeric)
}

/// A decision's marker after its first word: nothing, who decided, when, or both.
fn decided(rest: &str, words: &ViewWords) -> Option<Mark> {
    if rest.is_empty() {
        return Some(Mark::Decided { by: None, on: None });
    }
    let first = rest.split_whitespace().next().unwrap_or_default();
    let by_word = words.by.iter().any(|word| same(word, first));
    let on_word = words.on.iter().any(|word| same(word, first));
    let on = dates(rest, words).into_iter().next();
    if !by_word && !on_word && !rest.starts_with(|c: char| c.is_ascii_digit()) {
        return None;
    }
    let by = by_word.then(|| who(&rest[first.len()..], words)).flatten();
    Some(Mark::Decided { by, on })
}

/// Who decided: the words after «por» up to «el», a comma or a day.
fn who(rest: &str, words: &ViewWords) -> Option<String> {
    let mut name = Vec::new();
    for word in rest.split_whitespace() {
        let bare = word.trim_end_matches([',', ';', ':']);
        if words.on.iter().any(|on| same(on, bare))
            || bare.starts_with(|c: char| c.is_ascii_digit())
        {
            break;
        }
        name.push(bare);
        if bare.len() < word.len() {
            break;
        }
    }
    (!name.is_empty()).then(|| name.join(" "))
}

/// The first marker in brackets a text holds, with the bytes it takes.
pub(super) fn bracketed(text: &str, words: &ViewWords) -> Option<(Range<usize>, Mark)> {
    let mut from = 0;
    while let Some(open) = text[from..].find('(').map(|at| at + from) {
        let close = text[open..].find(')').map(|at| at + open)?;
        if let Some(mark) = marker(&text[open + 1..close], words) {
            return Some((open..close + 1, mark));
        }
        from = close + 1;
    }
    None
}

/// The runs without their marker in brackets, and the marker; the space before the marker goes with it.
pub(super) fn take_mark(runs: &[Run], words: &ViewWords) -> (Vec<Run>, Option<Mark>) {
    let text = plain_of(runs);
    let Some((mut range, mark)) = bracketed(&text, words) else {
        return (runs.to_vec(), None);
    };
    if text[..range.start].ends_with(' ') {
        range.start -= 1;
    } else if text[range.end..].starts_with(' ') {
        range.end += 1;
    }
    (cut(runs, &range), Some(mark))
}

/// The runs with the bytes `range` of their joined text taken out.
pub(super) fn cut(runs: &[Run], range: &Range<usize>) -> Vec<Run> {
    let mut at = 0;
    let mut kept = Vec::with_capacity(runs.len());
    for run in runs {
        let span = at..at + run.text.len();
        at = span.end;
        let start = range.start.clamp(span.start, span.end) - span.start;
        let end = range.end.clamp(span.start, span.end) - span.start;
        let text = format!("{}{}", &run.text[..start], &run.text[end..]);
        if !text.is_empty() {
            kept.push(Run {
                text,
                ..run.clone()
            });
        }
    }
    kept
}

/// What a paragraph keeps for the end: its body when its lead says it, or else the words after the phrase in the
/// sentence that holds it, without the word that joins them («es que …» becomes «Que …»).
pub(super) fn kept(lead: Option<&str>, body: &str, words: &ViewWords) -> Option<String> {
    let phrases: Vec<String> = words
        .kept_for_end
        .iter()
        .map(|phrase| fold(phrase))
        .filter(|p| !p.is_empty())
        .collect();
    if lead.is_some_and(|lead| {
        phrases
            .iter()
            .any(|phrase| fold(lead).contains(phrase.as_str()))
    }) {
        return Some(body.trim().to_owned()).filter(|body| !body.is_empty());
    }
    if let Some(range) = bracketed_phrase(body, &phrases) {
        let rest = format!("{}{}", &body[..range.start], &body[range.end..]);
        return Some(rest.trim().to_owned()).filter(|rest| !rest.is_empty());
    }
    let folded = Folded::of(body);
    let (at, phrase) = phrases
        .iter()
        .find_map(|phrase| folded.text.find(phrase.as_str()).map(|at| (at, phrase)))?;
    let after = folded.source(at..at + phrase.len()).end;
    let sentence = &body[after..sentence_end(body, after)];
    let rest = without_joiner(sentence.trim_start_matches([' ', ':', ',']), words);
    Some(capitalized(rest.trim())).filter(|rest| !rest.is_empty())
}

/// Where the phrase stands in brackets in a paragraph's body («… (se guarda para el final).»), with the space that joins it:
/// the marker «Preparar para la vista» adds, which keeps the whole paragraph for the end.
fn bracketed_phrase(body: &str, phrases: &[String]) -> Option<Range<usize>> {
    let folded = Folded::of(body);
    let (at, len) = phrases.iter().find_map(|phrase| {
        let marker = format!("({phrase})");
        folded.text.find(&marker).map(|at| (at, marker.len()))
    })?;
    let mut range = folded.source(at..at + len);
    if body[..range.start].ends_with(' ') {
        range.start -= 1;
    } else if body[range.end..].starts_with(' ') {
        range.end += 1;
    }
    Some(range)
}

/// The bytes of the sentence of a paragraph's body that keeps something for the end, with the space before it: what the
/// card of the paragraph leaves out once that sentence has a card of its own.
pub(super) fn kept_sentence(body: &str, words: &ViewWords) -> Option<Range<usize>> {
    let folded = Folded::of(body);
    let at = words
        .kept_for_end
        .iter()
        .map(|phrase| fold(phrase))
        .filter(|phrase| !phrase.is_empty())
        .find_map(|phrase| folded.text.find(phrase.as_str()))?;
    let inside = folded.source(at..at).start;
    let start = sentence_start(body, inside);
    let start = if body[..start].ends_with(' ') {
        start - 1
    } else {
        start
    };
    Some(start..sentence_end(body, inside))
}

/// Where the sentence that holds byte `at` starts.
fn sentence_start(text: &str, at: usize) -> usize {
    let before = &text[..at];
    before
        .char_indices()
        .rev()
        .find(|&(index, c)| {
            matches!(c, '.' | '?' | '!')
                && before[index + c.len_utf8()..].starts_with(char::is_whitespace)
        })
        .map_or(0, |(index, c)| {
            let after = index + c.len_utf8();
            after + (before[after..].len() - before[after..].trim_start().len())
        })
}

/// Where the sentence that goes on at `from` ends, its point included.
pub(super) fn sentence_end(text: &str, from: usize) -> usize {
    let mut chars = text[from..].char_indices().peekable();
    while let Some((at, c)) = chars.next() {
        let ends = matches!(c, '.' | '?' | '!');
        if ends && chars.peek().is_none_or(|(_, next)| next.is_whitespace()) {
            return from + at + c.len_utf8();
        }
    }
    text.len()
}

fn without_joiner<'a>(text: &'a str, words: &ViewWords) -> &'a str {
    let first = text.split_whitespace().next().unwrap_or_default();
    if words.joiners.iter().any(|joiner| same(joiner, first)) {
        return text[first.len()..].trim_start();
    }
    text
}

pub(super) fn capitalized(text: &str) -> String {
    let mut chars = text.chars();
    chars.next().map_or_else(String::new, |first| {
        first.to_uppercase().chain(chars).collect()
    })
}

/// The root a lead names when the whole lead is that root's name.
pub(super) fn whole_root(lead: &str, names: &MentionNames) -> Option<String> {
    let lead = lead.trim();
    names
        .appearances(lead)
        .into_iter()
        .find(|hit| hit.range == (0..lead.len()))
        .map(|hit| hit.root.to_owned())
}

/// The roots a text names, in order, each once.
pub(super) fn mentions(text: &str, names: &MentionNames) -> Vec<String> {
    let mut roots: Vec<String> = Vec::new();
    for hit in names.appearances(text) {
        if !roots.iter().any(|root| root == hit.root) {
            roots.push(hit.root.to_owned());
        }
    }
    roots
}

/// The parts a text names as numbers with a Roman numeral in brackets («8 (II)», «10 (III)»).
pub(super) fn parts(text: &str) -> Vec<String> {
    let bytes = text.as_bytes();
    let mut found = Vec::new();
    let mut at = 0;
    while at < bytes.len() {
        let starts =
            bytes[at].is_ascii_digit() && (at == 0 || !text[..at].ends_with(char::is_alphanumeric));
        if let Some(end) = starts.then(|| part_end(bytes, at)).flatten() {
            found.push(text[at..end].to_owned());
            at = end;
        } else {
            at += 1;
        }
    }
    found
}

fn part_end(bytes: &[u8], start: usize) -> Option<usize> {
    let mut at = start;
    while bytes.get(at).is_some_and(u8::is_ascii_digit) {
        at += 1;
    }
    if bytes.get(at) == Some(&b' ') {
        at += 1;
    }
    if bytes.get(at) != Some(&b'(') {
        return None;
    }
    let numeral = at + 1;
    let mut end = numeral;
    while bytes.get(end).is_some_and(|b| b"IVXLCDM".contains(b)) {
        end += 1;
    }
    (end > numeral && bytes.get(end) == Some(&b')')).then_some(end + 1)
}

/// The words of a folded text, in order.
fn words_of(folded: &str) -> Vec<&str> {
    folded
        .split(|c: char| !c.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .collect()
}

/// Every day a text says, in order: «14 de noviembre», «14 de noviembre de 2026», «14 nov», «14 nov. 2026».
pub(super) fn dates(text: &str, words: &ViewWords) -> Vec<Day> {
    let folded = fold(text);
    let tokens = words_of(&folded);
    let months: Vec<String> = words.months.iter().map(|month| fold(month)).collect();
    let of = fold(&words.of);
    let mut found = Vec::new();
    let mut at = 0;
    while at < tokens.len() {
        match day_at(&tokens[at..], &months, &of) {
            Some((day, used)) => {
                found.push(day);
                at += used;
            }
            None => at += 1,
        }
    }
    found
}

/// The day the words starting at `tokens[0]` say, and how many words it takes.
fn day_at(tokens: &[&str], months: &[String], of: &str) -> Option<(Day, usize)> {
    let day: u8 = tokens
        .first()?
        .parse()
        .ok()
        .filter(|day| (1..=31).contains(day))?;
    let word = |n: usize| tokens.get(n).copied();
    let (month, used, year_at) = if word(1) == Some(of) {
        let month = full_month(word(2)?, months)?;
        (month, 3, (word(3) == Some(of)).then_some(4))
    } else {
        (short_month(word(1)?, months)?, 2, Some(2))
    };
    let year = year_at.and_then(word).and_then(year_of);
    let used = match (year, year_at) {
        (Some(_), Some(at)) => at + 1,
        _ => used,
    };
    Some((Day { year, month, day }, used))
}

fn year_of(word: &str) -> Option<u16> {
    (word.len() == 4).then(|| word.parse().ok()).flatten()
}

fn full_month(word: &str, months: &[String]) -> Option<u8> {
    let at = months.iter().position(|month| month == word)?;
    u8::try_from(at + 1).ok()
}

fn short_month(word: &str, months: &[String]) -> Option<u8> {
    if word.chars().count() < 3 {
        return None;
    }
    let at = months.iter().position(|month| month.starts_with(word))?;
    u8::try_from(at + 1).ok()
}
