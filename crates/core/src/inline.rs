//! The text of one paragraph as the editor shows it: characters with bold and italic, and for each
//! shown character the bytes of the source it stands for. That map is what lets an edit be written
//! back as a splice into the original bytes instead of as a re-serialized paragraph.

use std::collections::BTreeMap;
use std::ops::Range;

use crate::blocks::{Kind, classify, starts_block};
use crate::diff::{Change, changes};
use crate::error::EditError;

/// A stretch of text with the marks it carries.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Run {
    /// The shown text.
    pub text: String,
    /// Whether it is bold.
    pub bold: bool,
    /// Whether it is italic.
    pub italic: bool,
}

/// One shown character and the source bytes it stands for.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Atom {
    ch: char,
    src: Range<usize>,
    bold: bool,
    italic: bool,
}

impl Atom {
    fn marks(&self) -> Marked {
        (self.ch, self.bold, self.italic)
    }
}

type Marked = (char, bool, bool);

enum Token {
    Plain(char, Range<usize>),
    Soft(Range<usize>),
    Delim(char, usize),
}

struct DelimRun {
    ch: char,
    first: usize,
    len: usize,
    can_open: bool,
    can_close: bool,
    used_start: usize,
    used_end: usize,
}

impl DelimRun {
    fn remaining(&self) -> usize {
        self.len - self.used_start - self.used_end
    }
}

struct Emphasis {
    consumed: Vec<bool>,
    bold: Vec<bool>,
    italic: Vec<bool>,
}

/// The runs a paragraph's source shows: bold and italic applied, escapes and soft line breaks resolved.
#[must_use]
pub fn parse_runs(source: &str) -> Vec<Run> {
    runs_of(&atoms(source))
}

/// Each shown character of a paragraph with the source bytes it stands for, in order. The map the
/// norm rules use to place a slip found in the source onto the text the editor shows.
pub(crate) fn plain_map(source: &str) -> Vec<(char, Range<usize>)> {
    atoms(source)
        .into_iter()
        .map(|atom| (atom.ch, atom.src))
        .collect()
}

fn atoms(source: &str) -> Vec<Atom> {
    let (tokens, mut delims) = tokenize(source);
    let emphasis = emphasis(tokens.len(), &mut delims);
    let mut out = Vec::new();
    for (i, token) in tokens.into_iter().enumerate() {
        if emphasis.consumed[i] {
            continue;
        }
        let (ch, src) = match token {
            Token::Plain(ch, src) => (ch, src),
            Token::Soft(src) => (' ', src),
            Token::Delim(ch, at) => (ch, at..at + 1),
        };
        out.push(Atom {
            ch,
            src,
            bold: emphasis.bold[i],
            italic: emphasis.italic[i],
        });
    }
    out
}

fn runs_of(atoms: &[Atom]) -> Vec<Run> {
    collect_runs(atoms, |atom, text| text.push(atom.ch))
}

pub(crate) fn publishing_runs(source: &str) -> Vec<Run> {
    collect_runs(&atoms(source), |atom, text| {
        let bytes = &source[atom.src.clone()];
        if bytes.contains('\n') {
            text.push_str(bytes);
        } else {
            text.push(atom.ch);
        }
    })
}

fn collect_runs(atoms: &[Atom], append: impl Fn(&Atom, &mut String)) -> Vec<Run> {
    let mut runs: Vec<Run> = Vec::new();
    for atom in atoms {
        if let Some(last) = runs.last_mut()
            && last.bold == atom.bold
            && last.italic == atom.italic
        {
            append(atom, &mut last.text);
        } else {
            let mut text = String::new();
            append(atom, &mut text);
            runs.push(Run {
                text,
                bold: atom.bold,
                italic: atom.italic,
            });
        }
    }
    runs
}

fn normalize(runs: &[Run]) -> Vec<Run> {
    let mut out: Vec<Run> = Vec::new();
    for run in runs.iter().filter(|run| !run.text.is_empty()) {
        match out.last_mut() {
            Some(last) if last.bold == run.bold && last.italic == run.italic => {
                last.text.push_str(&run.text)
            }
            _ => out.push(run.clone()),
        }
    }
    out
}

fn marked_chars(runs: &[Run]) -> Vec<Marked> {
    runs.iter()
        .flat_map(|run| run.text.chars().map(|ch| (ch, run.bold, run.italic)))
        .collect()
}

// ── Tokens ──────────────────────────────────────────────────────────────────────────────────────

fn tokenize(source: &str) -> (Vec<Token>, Vec<DelimRun>) {
    let chars: Vec<(usize, char)> = source.char_indices().collect();
    let mut tokens = Vec::new();
    let mut delims = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        i = step(source, &chars, i, &mut tokens, &mut delims);
    }
    (tokens, delims)
}

fn step(
    source: &str,
    chars: &[(usize, char)],
    i: usize,
    tokens: &mut Vec<Token>,
    delims: &mut Vec<DelimRun>,
) -> usize {
    let (at, ch) = chars[i];
    match ch {
        '\\' => escape(source, chars, i, tokens),
        '`' => code_span(chars, i, tokens),
        '*' | '_' => delimiter_run(chars, i, tokens, delims),
        '\n' | '\r' => line_break(source, chars, i, tokens),
        _ => {
            tokens.push(Token::Plain(ch, at..at + ch.len_utf8()));
            i + 1
        }
    }
}

fn byte_end(source: &str, chars: &[(usize, char)], i: usize) -> usize {
    chars.get(i).map_or(source.len(), |(at, _)| *at)
}

fn escape(source: &str, chars: &[(usize, char)], i: usize, tokens: &mut Vec<Token>) -> usize {
    let (at, _) = chars[i];
    match chars.get(i + 1) {
        Some(&(_, next)) if next.is_ascii_punctuation() => {
            tokens.push(Token::Plain(next, at..byte_end(source, chars, i + 2)));
            i + 2
        }
        _ => {
            tokens.push(Token::Plain('\\', at..at + 1));
            i + 1
        }
    }
}

fn backtick_run(chars: &[(usize, char)], from: usize) -> usize {
    chars[from..].iter().take_while(|(_, c)| *c == '`').count()
}

fn code_span(chars: &[(usize, char)], i: usize, tokens: &mut Vec<Token>) -> usize {
    let open = backtick_run(chars, i);
    let end = closing_run(chars, i + open, open).unwrap_or(i + open);
    for &(at, ch) in &chars[i..end] {
        tokens.push(Token::Plain(ch, at..at + ch.len_utf8()));
    }
    end
}

fn closing_run(chars: &[(usize, char)], from: usize, open: usize) -> Option<usize> {
    let mut j = from;
    while j < chars.len() {
        if chars[j].1 != '`' {
            j += 1;
            continue;
        }
        let run = backtick_run(chars, j);
        if run == open {
            return Some(j + run);
        }
        j += run;
    }
    None
}

fn line_break(source: &str, chars: &[(usize, char)], i: usize, tokens: &mut Vec<Token>) -> usize {
    let (at, ch) = chars[i];
    let newline = ch == '\n' || chars.get(i + 1).is_some_and(|(_, next)| *next == '\n');
    if !newline {
        tokens.push(Token::Plain(ch, at..at + 1));
        return i + 1;
    }
    let mut start = at;
    while let Some(Token::Plain(' ' | '\t', range)) = tokens.last() {
        start = range.start;
        tokens.pop();
    }
    let mut next = i + if ch == '\r' { 2 } else { 1 };
    while chars
        .get(next)
        .is_some_and(|(_, c)| matches!(c, ' ' | '\t'))
    {
        next += 1;
    }
    tokens.push(Token::Soft(start..byte_end(source, chars, next)));
    next
}

fn is_punct(c: char) -> bool {
    !c.is_alphanumeric() && !c.is_whitespace()
}

fn is_space(c: Option<char>) -> bool {
    c.is_none_or(char::is_whitespace)
}

fn is_mark(c: Option<char>) -> bool {
    c.is_some_and(is_punct)
}

fn left_flanking(prev: Option<char>, next: Option<char>) -> bool {
    !is_space(next) && (!is_mark(next) || is_space(prev) || is_mark(prev))
}

fn right_flanking(prev: Option<char>, next: Option<char>) -> bool {
    !is_space(prev) && (!is_mark(prev) || is_space(next) || is_mark(next))
}

/// Whether a run of `*` or `_` may open and may close emphasis, by CommonMark's flanking rules.
fn flanking(ch: char, prev: Option<char>, next: Option<char>) -> (bool, bool) {
    let (left, right) = (left_flanking(prev, next), right_flanking(prev, next));
    if ch == '*' {
        return (left, right);
    }
    (
        left && (!right || is_mark(prev)),
        right && (!left || is_mark(next)),
    )
}

fn delimiter_run(
    chars: &[(usize, char)],
    i: usize,
    tokens: &mut Vec<Token>,
    delims: &mut Vec<DelimRun>,
) -> usize {
    let ch = chars[i].1;
    let len = chars[i..].iter().take_while(|(_, c)| *c == ch).count();
    let prev = i.checked_sub(1).map(|k| chars[k].1);
    let next = chars.get(i + len).map(|(_, c)| *c);
    let (can_open, can_close) = flanking(ch, prev, next);
    delims.push(DelimRun {
        ch,
        first: tokens.len(),
        len,
        can_open,
        can_close,
        used_start: 0,
        used_end: 0,
    });
    for &(at, _) in &chars[i..i + len] {
        tokens.push(Token::Delim(ch, at));
    }
    i + len
}

// ── Emphasis ────────────────────────────────────────────────────────────────────────────────────

fn emphasis(token_count: usize, delims: &mut [DelimRun]) -> Emphasis {
    let mut out = Emphasis {
        consumed: vec![false; token_count],
        bold: vec![false; token_count],
        italic: vec![false; token_count],
    };
    for closer in 0..delims.len() {
        while delims[closer].can_close && delims[closer].remaining() > 0 {
            let Some(opener) = find_opener(delims, closer) else {
                break;
            };
            pair(delims, opener, closer, &mut out);
        }
    }
    out
}

fn find_opener(delims: &[DelimRun], closer: usize) -> Option<usize> {
    let c = &delims[closer];
    (0..closer).rev().find(|&o| {
        let d = &delims[o];
        let odd_match = (d.can_close || c.can_open)
            && (d.len + c.len).is_multiple_of(3)
            && !(d.len.is_multiple_of(3) && c.len.is_multiple_of(3));
        d.ch == c.ch && d.can_open && d.remaining() > 0 && !odd_match
    })
}

fn pair(delims: &mut [DelimRun], opener: usize, closer: usize, out: &mut Emphasis) {
    let used = if delims[opener].remaining() >= 2 && delims[closer].remaining() >= 2 {
        2
    } else {
        1
    };
    let open_last = delims[opener].first + delims[opener].len - delims[opener].used_end - 1;
    let close_first = delims[closer].first + delims[closer].used_start;
    for k in 0..used {
        out.consumed[open_last - k] = true;
        out.consumed[close_first + k] = true;
    }
    let marks = if used == 2 {
        &mut out.bold
    } else {
        &mut out.italic
    };
    marks[open_last + 1..close_first]
        .iter_mut()
        .for_each(|mark| *mark = true);
    delims[opener].used_end += used;
    delims[closer].used_start += used;
    for between in &mut delims[opener + 1..closer] {
        between.can_open = false;
    }
}

// ── Writing an edit back ────────────────────────────────────────────────────────────────────────

/// The source of a paragraph after the author's edit: the original bytes with only the changed
/// characters spliced in, or, when that cannot read back as typed, the paragraph written afresh.
///
/// Whatever is returned has been read back: it is one paragraph that shows exactly `wanted`.
pub(crate) fn apply(source: &str, wanted: &[Run]) -> Result<String, EditError> {
    let wanted = normalize(wanted);
    let old = atoms(source);
    if runs_of(&old) == wanted {
        return Ok(source.to_owned());
    }
    let marked = marked_chars(&wanted);
    // Each stretch the author changed is spliced on its own, so what lies between two of them keeps
    // its bytes, line endings included. When that cannot be written, the one stretch from the first
    // change to the last is tried, and then the paragraph is written afresh, keeping the line
    // endings that stood where the text did not change.
    let spliced = [
        splice_changes(source, &old, &marked),
        splice_span(source, &old, &marked),
    ];
    if let Some(candidate) = spliced
        .into_iter()
        .flatten()
        .find(|candidate| reads_back(candidate, &wanted))
    {
        return Ok(candidate);
    }
    rewrite(&wanted, &kept_breaks(source, &old, &marked))
}

/// The source of a paragraph that has none yet.
pub(crate) fn write_new(wanted: &[Run]) -> Result<String, EditError> {
    rewrite(&normalize(wanted), &Breaks::new())
}

/// The paragraph written afresh from its runs, with `breaks` for the line endings it keeps. When
/// that does not read back, the line endings are written as the spaces they show as.
fn rewrite(wanted: &[Run], breaks: &Breaks) -> Result<String, EditError> {
    [breaks, &Breaks::new()]
        .into_iter()
        .map(|kept| serialize(wanted, kept))
        .find(|candidate| reads_back(candidate, wanted))
        .ok_or(EditError::NotRepresentable)
}

/// The line endings of a paragraph that an edit leaves where they were: for the index of a shown
/// space in the new text, the source bytes of the line ending that stood there.
type Breaks = BTreeMap<usize, String>;

fn kept_breaks(source: &str, old: &[Atom], wanted: &[Marked]) -> Breaks {
    // The characters are compared without their marks: a line ending stays where it was when the
    // author only formats the text around it or across it.
    let before: Vec<char> = old.iter().map(|atom| atom.ch).collect();
    let after: Vec<char> = wanted.iter().map(|&(ch, _, _)| ch).collect();
    let Some(found) = changes(&before, &after, MAX_DIFFERENCES) else {
        return Breaks::new();
    };
    let mut kept = Breaks::new();
    let (mut at_old, mut at_new) = (0, 0);
    let ends = std::iter::once((old.len(), wanted.len(), old.len(), wanted.len()));
    for (old_start, new_start, old_end, new_end) in found
        .iter()
        .map(|c| (c.old.start, c.new.start, c.old.end, c.new.end))
        .chain(ends)
    {
        for (i, j) in (at_old..old_start).zip(at_new..new_start) {
            let bytes = &source[old[i].src.clone()];
            if bytes.contains('\n') {
                kept.insert(j, bytes.to_owned());
            }
        }
        (at_old, at_new) = (old_end, new_end);
    }
    kept
}

/// Whether `candidate` is one paragraph that shows exactly `wanted`.
///
/// A paragraph the author hard-wrapped keeps its line endings: an edit never types one (a typed line
/// break is written as a space), so the only ones a candidate can hold are the file's own. What must
/// not happen is that the edit turns them into something else: a blank line that splits the
/// paragraph in two, or a line that starts a list, a heading or a quote.
fn reads_back(candidate: &str, wanted: &[Run]) -> bool {
    one_block(candidate)
        && classify(candidate) == Kind::Paragraph
        && parse_runs(candidate) == wanted
}

/// Whether the text is lines of prose with no blank line and no line break at either end.
fn one_block(candidate: &str) -> bool {
    let blank = |line: &str| line.chars().all(|c| matches!(c, ' ' | '\t'));
    !candidate.starts_with(['\n', '\r'])
        && !candidate.ends_with(['\n', '\r'])
        && candidate
            .split('\n')
            .all(|line| !blank(line.trim_end_matches('\r')))
}

/// The most insertions and deletions between the old text and the new one that are still told apart
/// stretch by stretch; a paragraph rewritten beyond that is one change.
const MAX_DIFFERENCES: usize = 600;

fn splice_changes(source: &str, old: &[Atom], wanted: &[Marked]) -> Option<String> {
    let before: Vec<Marked> = old.iter().map(Atom::marks).collect();
    write_changes(
        source,
        old,
        wanted,
        &changes(&before, wanted, MAX_DIFFERENCES)?,
    )
}

fn splice_span(source: &str, old: &[Atom], wanted: &[Marked]) -> Option<String> {
    let before: Vec<Marked> = old.iter().map(Atom::marks).collect();
    let prefix = before
        .iter()
        .zip(wanted)
        .take_while(|(a, b)| a == b)
        .count();
    let suffix = before[prefix..]
        .iter()
        .rev()
        .zip(wanted[prefix..].iter().rev())
        .take_while(|(a, b)| a == b)
        .count();
    let span = Change {
        old: prefix..before.len() - suffix,
        new: prefix..wanted.len() - suffix,
    };
    write_changes(source, old, wanted, &[span])
}

/// The source with each change written in place of the bytes it replaces and every other byte as it was.
fn write_changes(
    source: &str,
    old: &[Atom],
    wanted: &[Marked],
    changes: &[Change],
) -> Option<String> {
    let mut out = String::new();
    let mut done = 0;
    for change in changes {
        let (range, text) = piece(source, old, &wanted[change.new.clone()], change)?;
        out.push_str(source.get(done..range.start)?);
        out.push_str(&text);
        done = range.end;
    }
    out.push_str(&source[done..]);
    Some(out)
}

/// The bytes a change replaces, and the text that goes there instead.
fn piece(
    source: &str,
    old: &[Atom],
    inserted: &[Marked],
    change: &Change,
) -> Option<(Range<usize>, String)> {
    let marks = uniform(inserted)?;
    let text: String = inserted.iter().map(|&(ch, _, _)| escaped(ch)).collect();
    if let Some(range) = source_range(source, old, &change.old, marks) {
        return Some((range, text));
    }
    let marks = marks?;
    if change.old.is_empty() {
        let at = plain_boundary(source, old, change.old.start)?;
        return Some((at..at, delimited(&text, marks)));
    }
    marking(source, &old[change.old.clone()], inserted, marks)
}

/// A stretch that gains or loses bold or italic: the marks go around it, or the marks around it go,
/// and its own bytes, line endings included, stay as they were when its text did not change.
fn marking(
    source: &str,
    removed: &[Atom],
    inserted: &[Marked],
    marks: (bool, bool),
) -> Option<(Range<usize>, String)> {
    let (first, last) = (removed.first()?, removed.last()?);
    let have = (first.bold, first.italic);
    if !removed.iter().all(|atom| (atom.bold, atom.italic) == have) {
        return None;
    }
    let range = first.src.start..last.src.end;
    let unchanged = removed
        .iter()
        .map(|atom| atom.ch)
        .eq(inserted.iter().map(|&(ch, _, _)| ch));
    let inner: String = if unchanged {
        source[range.clone()].to_owned()
    } else {
        inserted.iter().map(|&(ch, _, _)| escaped(ch)).collect()
    };
    if let Some(extra) = added(have, marks) {
        let edges = [first.ch, last.ch, inserted.first()?.0, inserted.last()?.0];
        let spaced = edges.iter().any(|ch| ch.is_whitespace());
        return (!spaced).then(|| (range, delimited(&inner, extra)));
    }
    if marks != (false, false) {
        return None;
    }
    let around = around(source, &range, have)?;
    Some((around, inner))
}

/// The bytes from the mark before a stretch to the mark after it, when the stretch is all that the
/// marks of `have` enclose: those are the ones to take off.
fn around(source: &str, range: &Range<usize>, have: (bool, bool)) -> Option<Range<usize>> {
    let candidates: &[&str] = match have {
        (true, true) => &["***", "___"],
        (true, false) => &["**", "__"],
        (false, true) => &["*", "_"],
        (false, false) => return None,
    };
    candidates.iter().find_map(|mark| {
        let (before, after) = (&source[..range.start], &source[range.end..]);
        (before.ends_with(mark) && after.starts_with(mark))
            .then(|| range.start - mark.len()..range.end + mark.len())
    })
}

/// The marks a stretch gains when it goes from `have` to `now`, or nothing when it loses one or none changes.
fn added(have: (bool, bool), now: (bool, bool)) -> Option<(bool, bool)> {
    if (have.0 && !now.0) || (have.1 && !now.1) {
        return None;
    }
    let extra = (now.0 && !have.0, now.1 && !have.1);
    (extra != (false, false)).then_some(extra)
}

fn delimited(inner: &str, (bold, italic): (bool, bool)) -> String {
    let mark = match (bold, italic) {
        (true, true) => "***",
        (true, false) => "**",
        (false, true) => "*",
        (false, false) => "",
    };
    format!("{mark}{inner}{mark}")
}

/// Where text with marks may be written in the source before atom `at`: outside any emphasis.
fn plain_boundary(source: &str, old: &[Atom], at: usize) -> Option<usize> {
    let plain = |atom: &&Atom| !atom.bold && !atom.italic;
    let before = at.checked_sub(1).map(|k| &old[k]).filter(plain);
    let after = old.get(at).filter(plain);
    if let Some(atom) = before {
        Some(atom.src.end)
    } else if let Some(atom) = after {
        Some(atom.src.start)
    } else if at == 0 {
        Some(0)
    } else {
        (at == old.len()).then_some(source.len())
    }
}

fn uniform(inserted: &[Marked]) -> Option<Option<(bool, bool)>> {
    let Some(&(_, bold, italic)) = inserted.first() else {
        return Some(None);
    };
    inserted
        .iter()
        .all(|&(_, b, i)| b == bold && i == italic)
        .then_some(Some((bold, italic)))
}

fn source_range(
    source: &str,
    old: &[Atom],
    removed: &Range<usize>,
    marks: Option<(bool, bool)>,
) -> Option<Range<usize>> {
    let of = |atom: &Atom| (atom.bold, atom.italic);
    if !removed.is_empty() {
        let (first, last) = (&old[removed.start], &old[removed.end - 1]);
        let same = marks.is_none_or(|m| m == of(first));
        return same.then_some(first.src.start..last.src.end);
    }
    let marks = marks?;
    let prev = removed.start.checked_sub(1).map(|k| &old[k]);
    let next = old.get(removed.start);
    let at = if let Some(prev) = prev.filter(|p| of(p) == marks) {
        prev.src.end
    } else if let Some(next) = next.filter(|n| of(n) == marks) {
        next.src.start
    } else if old.is_empty() && marks == (false, false) {
        source.len()
    } else {
        return None;
    };
    Some(at..at)
}

pub(crate) fn escaped(ch: char) -> String {
    match ch {
        '\\' | '*' | '_' | '`' => format!("\\{ch}"),
        '\n' | '\r' => " ".to_owned(),
        _ => ch.to_string(),
    }
}

fn serialize(runs: &[Run], breaks: &Breaks) -> String {
    let mut offset = 0;
    let text: String = runs
        .iter()
        .map(|run| {
            let written = marked(run, offset, breaks);
            offset += run.text.chars().count();
            written
        })
        .collect();
    protect_block_start(text)
}

fn marked(run: &Run, offset: usize, breaks: &Breaks) -> String {
    let core = run.text.trim();
    let mark = match (run.bold, run.italic) {
        _ if core.is_empty() => "",
        (true, true) => "***",
        (true, false) => "**",
        (false, true) => "*",
        (false, false) => "",
    };
    if mark.is_empty() {
        return spelled(&run.text, offset, breaks);
    }
    let start = run.text.len() - run.text.trim_start().len();
    let (lead, tail) = (&run.text[..start], &run.text[start + core.len()..]);
    let at_core = offset + lead.chars().count();
    let at_tail = at_core + core.chars().count();
    format!(
        "{}{mark}{}{mark}{}",
        spelled(lead, offset, breaks),
        spelled(core, at_core, breaks),
        spelled(tail, at_tail, breaks)
    )
}

/// The text as source: each character escaped, and each space that stands for a line ending the
/// paragraph keeps written as that line ending.
fn spelled(text: &str, offset: usize, breaks: &Breaks) -> String {
    text.chars()
        .enumerate()
        .map(|(n, ch)| {
            breaks
                .get(&(offset + n))
                .map_or_else(|| escaped(ch), Clone::clone)
        })
        .collect()
}

fn protect_block_start(text: String) -> String {
    if !starts_block(&text, true) {
        return text;
    }
    let lead = text.len() - text.trim_start_matches(' ').len();
    let digits = text[lead..]
        .chars()
        .take_while(char::is_ascii_digit)
        .count();
    let at = lead + digits;
    format!("{}\\{}", &text[..at], &text[at..])
}
