//! Facts a root keeps under a heading of its text, each with a Markdown footnote that names where it
//! comes from:
//!
//! ```text
//! ## Cómo se siente estar ahí
//!
//! La luz de la cocina se enciende y se apaga.[^1]
//!
//! [^1]: [8 (III)](../../branches/part-3.md), borrador
//! ```
//!
//! Adding one splices only the new lines into the file; every other byte, the header included, stays.

use crate::text::document::closing_of;
use std::cmp::Reverse;
use std::ops::{Range, RangeInclusive};

use crate::base::lines::{Fences, heading};
use crate::front::frontmatter::split;

/// What a new fact is made of.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewFact<'a> {
    /// The heading it goes under; the section is made when the text has none by that name.
    pub heading: &'a str,
    /// The words kept, or whole blocks of Markdown (a table, an image) when `whole`.
    pub text: &'a str,
    /// Whether the text is kept line by line, as the blocks of another file are.
    pub whole: bool,
    /// Whether it is kept as a quotation.
    pub quoted: bool,
    /// What the footnote says: the link to the source and the words after it.
    pub note: &'a str,
}

/// A fact of the text, as its footnote names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fact {
    /// The heading it sits under, or empty before the first one.
    pub heading: String,
    /// The words, without the footnote's mark.
    pub text: String,
    /// The footnote's label.
    pub label: String,
    /// The words of the footnote's link and where it goes, when the footnote starts with one.
    pub link: Option<(String, String)>,
    /// What the footnote says after the link (or the whole of it without one).
    pub tail: String,
    pub quoted: bool,
}

struct Line<'a> {
    range: Range<usize>,
    text: &'a str,
}

fn lines(body: &str) -> Vec<Line<'_>> {
    crate::base::lines::lines(body)
        .into_iter()
        .map(|line| Line {
            range: line.start..line.end,
            text: line.text(body),
        })
        .collect()
}

/// Which lines are inside a code fence, fences included.
fn fenced(lines: &[Line<'_>]) -> Vec<bool> {
    let mut fences = Fences::default();
    lines.iter().map(|line| fences.code(line.text)).collect()
}

fn heading_of(line: &str) -> Option<&str> {
    heading(line).map(|(_, words)| words.trim_end_matches('#').trim())
}

fn definition(line: &str) -> Option<(&str, &str)> {
    let rest = line.strip_prefix("[^")?;
    let (label, note) = rest.split_once("]:")?;
    Some((label, note.trim()))
}

fn same_heading(found: &str, wanted: &str) -> bool {
    crate::base::letters::exact(found) == crate::base::letters::exact(wanted)
}

/// The end of the line that ends the section under `heading`: its last line with words.
fn section_end(lines: &[Line<'_>], code: &[bool], heading: &str) -> Option<usize> {
    let at = lines.iter().zip(code).position(|(line, code)| {
        !code && heading_of(line.text).is_some_and(|found| same_heading(found, heading))
    })?;
    let mut last = at;
    for (index, line) in lines.iter().enumerate().skip(at + 1) {
        if !code[index] && (heading_of(line.text).is_some() || definition(line.text).is_some()) {
            break;
        }
        if !line.text.trim().is_empty() {
            last = index;
        }
    }
    Some(lines[last].range.start + lines[last].text.len())
}

/// The line ending the file uses.
fn ending(source: &str) -> &'static str {
    if source.contains("\r\n") {
        "\r\n"
    } else {
        "\n"
    }
}

/// The next free number among the footnotes the text already has.
fn next_label(body: &str) -> u64 {
    body.match_indices("[^")
        .filter_map(|(at, _)| body[at + 2..].split_once(']')?.0.parse::<u64>().ok())
        .max()
        .map_or(1, |highest| highest.saturating_add(1))
}

/// The fact's own lines, with its mark.
fn block(fact: &NewFact<'_>, label: u64, eol: &str) -> String {
    let mark = format!("[^{label}]");
    if fact.whole {
        let text = fact
            .text
            .trim_end_matches(['\n', '\r'])
            .replace("\r\n", "\n")
            .replace('\n', eol);
        // A mark at the end of a table's or a list's line would break it: it stands on its own.
        return format!("{text}{eol}{eol}{mark}");
    }
    let words = fact.text.split_whitespace().collect::<Vec<_>>().join(" ");
    let quote = if fact.quoted { "> " } else { "" };
    format!("{quote}{words}{mark}")
}

/// Puts the block where the section ends, or at the end of the text, before its footnotes, under a
/// new heading.
fn placed(body: &str, heading: &str, block: &str, eol: &str) -> String {
    let lines = lines(body);
    let code = fenced(&lines);
    if let Some(at) = section_end(&lines, &code, heading) {
        let closing = closing_of(&body[..at]);
        return format!("{}{closing}{eol}{eol}{block}{}", &body[..at], &body[at..]);
    }
    let notes = lines
        .iter()
        .zip(&code)
        .find(|(line, code)| !**code && definition(line.text).is_some())
        .map_or(body.len(), |(line, _)| line.range.start);
    let (before, after) = body.split_at(notes);
    let kept = before.trim_end_matches(['\n', '\r']);
    let gap = if kept.is_empty() {
        String::new()
    } else {
        format!("{kept}{}{eol}{eol}", closing_of(kept))
    };
    let section = format!("{gap}## {heading}{eol}{eol}{block}{eol}");
    if after.is_empty() {
        section
    } else {
        format!("{section}{eol}{after}")
    }
}

/// Adds the footnote's definition at the end, on its own: a definition she wrote stays a block apart.
fn with_definition(body: &str, label: u64, note: &str, eol: &str) -> String {
    let kept = body.trim_end_matches(['\n', '\r']);
    let closing = closing_of(kept);
    format!("{kept}{closing}{eol}{eol}[^{label}]: {note}{eol}")
}

/// The whole file with the fact added under its heading and its footnote at the end.
#[must_use]
pub fn add_fact(source: &str, fact: &NewFact<'_>) -> String {
    let body = split(source).body;
    let front = &source[..source.len() - body.len()];
    let eol = ending(source);
    let label = next_label(body);
    let next = placed(body, fact.heading, &block(fact, label, eol), eol);
    let next = with_definition(&next, label, fact.note, eol);
    let lead = if body.is_empty() && !front.is_empty() {
        eol
    } else {
        ""
    };
    format!("{front}{lead}{next}")
}

fn linked(note: &str) -> (Option<(String, String)>, &str) {
    let parsed = note.strip_prefix('[').and_then(|rest| {
        let (words, rest) = rest.split_once("](")?;
        let (href, tail) = rest.split_once(')')?;
        Some(((words.to_owned(), href.to_owned()), tail))
    });
    parsed.map_or((None, note), |(link, tail)| (Some(link), tail))
}

/// The lines of the block that carries the mark: the paragraph down to it, or the block above a
/// mark that stands alone.
fn block_of(lines: &[Line<'_>], at: usize, mark: &str) -> RangeInclusive<usize> {
    let blank = |index: usize| lines[index].text.trim().is_empty();
    let start = |end: usize| (0..end).rev().find(|&i| blank(i)).map_or(0, |i| i + 1);
    if lines[at].text.trim() != mark {
        return start(at)..=at;
    }
    let above = (0..at).rev().find(|&i| !blank(i)).unwrap_or(at);
    start(above)..=above
}

/// The words of the block that carries the mark, and whether they are a quotation.
fn words_of(lines: &[Line<'_>], at: usize, mark: &str) -> (String, bool) {
    let held: Vec<&str> = lines[block_of(lines, at, mark)]
        .iter()
        .map(|line| line.text)
        .filter(|text| heading_of(text).is_none())
        .collect();
    let quoted = held.iter().all(|text| text.starts_with('>'));
    let text = held
        .iter()
        .map(|text| {
            if quoted {
                text.trim_start_matches('>').trim_start()
            } else {
                text
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
        .replace(mark, "");
    (text.trim().to_owned(), quoted)
}

/// Every fact of the text that has a footnote, in reading order.
#[must_use]
pub fn facts(source: &str) -> Vec<Fact> {
    let lines = lines(split(source).body);
    let code = fenced(&lines);
    let notes: Vec<(&str, &str)> = lines
        .iter()
        .zip(&code)
        .filter(|(_, code)| !**code)
        .filter_map(|(line, _)| definition(line.text))
        .collect();
    let mut heading = String::new();
    let mut found = Vec::new();
    for (index, line) in lines.iter().enumerate() {
        if code[index] || definition(line.text).is_some() {
            continue;
        }
        if let Some(name) = heading_of(line.text) {
            name.clone_into(&mut heading);
        }
        for (label, note) in &notes {
            let mark = format!("[^{label}]");
            if line.text.contains(&mark) {
                let (text, quoted) = words_of(&lines, index, &mark);
                let (link, tail) = linked(note);
                found.push(Fact {
                    heading: heading.clone(),
                    text,
                    label: (*label).to_owned(),
                    link,
                    tail: tail.to_owned(),
                    quoted,
                });
            }
        }
    }
    found
}

/// Takes `word` (with its comma) out of every footnote whose link `goes` accepts. `None` when no
/// footnote says it: nothing is to be written.
#[must_use]
pub fn without_note_word(source: &str, word: &str, goes: impl Fn(&str) -> bool) -> Option<String> {
    let body = split(source).body;
    let front = &source[..source.len() - body.len()];
    let lines = lines(body);
    let code = fenced(&lines);
    let said = format!(", {word}");
    let mut next = body.to_owned();
    for (line, code) in lines.iter().zip(&code).rev() {
        let Some((_, note)) = definition(line.text).filter(|_| !code) else {
            continue;
        };
        let (Some((_, href)), tail) = linked(note) else {
            continue;
        };
        if goes(&href)
            && let Some(at) = tail.find(&said)
        {
            let start = line.range.start + line.text.trim_end().len() - tail.len() + at;
            next.replace_range(start..start + said.len(), "");
        }
    }
    (next != body).then(|| format!("{front}{next}"))
}

/// The words after a list mark, when the line opens with one.
fn list_item(line: &str) -> Option<&str> {
    let number = line.trim_start_matches(|c: char| c.is_ascii_digit());
    let rest = line.strip_prefix(['-', '*', '+']).or_else(|| {
        number
            .strip_prefix(['.', ')'])
            .filter(|_| number.len() < line.len())
    })?;
    rest.starts_with(' ').then(|| rest.trim_start())
}

/// A line without its indent and its quote marks.
fn unquoted(line: &str) -> &str {
    line.trim_start_matches([' ', '\t', '>'])
}

/// What a line opens with that is not its words: its indent, its quote marks and its list mark.
fn opening(line: &str) -> &str {
    let inside = unquoted(line);
    &line[..line.len() - list_item(inside).unwrap_or(inside).len()]
}

/// Whether a line is a block, or a piece of one, that a sentence cannot take the place of: a
/// heading or its underline, a footnote, a table's row or a comment.
fn stands_apart(line: &str) -> bool {
    let inside = unquoted(line);
    heading_of(inside).is_some()
        || definition(inside).is_some()
        || inside.starts_with('|')
        || inside.starts_with("<!--")
        || inside
            .chars()
            .all(|c| matches!(c, '-' | '=' | '*' | '_' | ' '))
}

/// Whether the lines hold the words of one fact and nothing else.
fn holds_one_fact(lines: &[Line<'_>], code: &[bool], mark: &str) -> bool {
    let quote = |line: &Line<'_>| line.text.trim_start().starts_with('>');
    let quoted = lines.first().is_some_and(quote);
    let starts_another =
        |line: &Line<'_>| list_item(unquoted(line.text)).is_some() || (quote(line) && !quoted);
    !code.contains(&true)
        && !lines.iter().skip(1).any(starts_another)
        && !lines
            .iter()
            .any(|line| stands_apart(line.text) || line.text.replace(mark, "").contains("[^"))
}

/// The one line that says the mark, outside code and footnotes. `None` when none or several do.
fn marked_line(lines: &[Line<'_>], code: &[bool], mark: &str) -> Option<usize> {
    let mut marked = lines
        .iter()
        .zip(code)
        .enumerate()
        .filter(|(_, (line, code))| !**code && definition(line.text).is_none())
        .flat_map(|(at, (line, _))| line.text.matches(mark).map(move |_| at));
    let first = marked.next()?;
    marked.next().is_none().then_some(first)
}

/// The lines a replacement takes the place of: the ones `facts` reads as the fact's words.
fn replaced_lines(lines: &[Line<'_>], code: &[bool], mark: &str) -> Option<RangeInclusive<usize>> {
    let at = marked_line(lines, code, mark)?;
    if lines[at].text.trim() == mark {
        return None;
    }
    // A heading right above is not part of the fact: it stays.
    let first = block_of(lines, at, mark).find(|&i| heading_of(lines[i].text).is_none())?;
    holds_one_fact(&lines[first..=at], &code[first..=at], mark).then_some(first..=at)
}

/// Puts other words in the place of a fact's, keeping its mark and its footnote's number. The words
/// replaced are all the ones `facts` reads for it, over however many lines. `None` when something
/// else is among them: another fact, another item of a list, a table, code or a heading.
#[must_use]
pub fn replace_fact(source: &str, label: &str, text: &str, note: &str) -> Option<String> {
    let body = split(source).body;
    let front = &source[..source.len() - body.len()];
    let mark = format!("[^{label}]");
    let lines = lines(body);
    let code = fenced(&lines);
    let held = replaced_lines(&lines, &code, &mark)?;
    let (first, last) = (&lines[*held.start()], &lines[*held.end()]);
    let defined = lines.iter().zip(&code).find(|(line, code)| {
        !**code && definition(line.text).is_some_and(|(found, _)| found == label)
    })?;
    let words = text.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut cuts = [
        (
            first.range.start..last.range.start + last.text.len(),
            format!("{}{words}{mark}", opening(first.text)),
        ),
        (
            defined.0.range.start..defined.0.range.start + defined.0.text.len(),
            format!("{mark}: {note}"),
        ),
    ];
    // The later one first, so that the other's place still holds: a footnote may stand above.
    cuts.sort_by_key(|(range, _)| Reverse(range.start));
    let mut next = body.to_owned();
    for (range, new) in cuts {
        next.replace_range(range, &new);
    }
    Some(format!("{front}{next}"))
}

#[cfg(test)]
mod tests;
