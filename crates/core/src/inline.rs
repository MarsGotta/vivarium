//! The text of one paragraph as the editor shows it: characters with bold and italic, and for each
//! shown character the bytes of the source it stands for. That map is what lets an edit be written
//! back as a splice into the original bytes instead of as a re-serialized paragraph.

mod sayable;

use std::collections::BTreeMap;
use std::ops::Range;
use std::rc::Rc;

use crate::blocks::{Kind, classify_in, starts_block};
use crate::diff::{Change, changes};
use crate::error::EditError;

/// A stretch of text with the marks it carries.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Run {
    /// The shown text.
    pub text: String,
    /// Whether it is bold.
    pub bold: bool,
    /// Whether it is italic.
    pub italic: bool,
    /// Whether it is struck through (`~~text~~`).
    pub strike: bool,
    /// Whether it is inline code (`` `text` ``).
    pub code: bool,
    /// Where it links to, when it is the text of a link (`[text](url)`).
    pub link: Option<String>,
}

impl Run {
    /// Plain text with no marks.
    #[must_use]
    pub fn plain(text: &str) -> Self {
        Self {
            text: text.to_owned(),
            ..Self::default()
        }
    }

    fn marks(&self) -> Marks {
        Marks {
            bold: self.bold,
            italic: self.italic,
            strike: self.strike,
            code: self.code,
            link: self.link.as_deref().map(Rc::from),
        }
    }
}

/// The marks one shown character carries.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct Marks {
    bold: bool,
    italic: bool,
    strike: bool,
    code: bool,
    link: Option<Rc<str>>,
}

impl Marks {
    /// Whether the marks include none that the splice machinery cannot write around a stretch:
    /// anything beyond bold and italic.
    fn has_extras(&self) -> bool {
        self.strike || self.code || self.link.is_some()
    }

    fn emphasis(&self) -> (bool, bool) {
        (self.bold, self.italic)
    }

    fn is_plain(&self) -> bool {
        self.emphasis() == (false, false) && !self.has_extras()
    }
}

/// One shown character and the source bytes it stands for.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Atom {
    ch: char,
    src: Range<usize>,
    marks: Marks,
}

impl Atom {
    fn marked(&self) -> Marked {
        (self.ch, self.marks.clone())
    }
}

type Marked = (char, Marks);

enum Token {
    Plain(char, Range<usize>),
    Soft(Range<usize>),
    Delim(char, usize),
    /// A character of a code span.
    Code(char, Range<usize>),
    /// Source that shows nothing: the brackets and destination of a link, the ticks of a code span.
    Gone,
}

/// A link the tokens hold: the tokens of its text and where it points.
struct LinkSpan {
    tokens: Range<usize>,
    url: Rc<str>,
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
    strike: Vec<bool>,
}

/// The runs a paragraph's source shows: marks applied, escapes and soft line breaks resolved.
#[must_use]
pub fn parse_runs(source: &str) -> Vec<Run> {
    parse_runs_in(source, false)
}

/// [`parse_runs`] for a paragraph of verse: each line break of the source is a line of the poem, shown
/// as a newline, and the spaces that indent a line stay. The two spaces that end a line in Markdown
/// to mean a break show nothing: the newline is the break.
pub(crate) fn parse_runs_in(source: &str, verse: bool) -> Vec<Run> {
    runs_of(&atoms_in(source, verse))
}

/// Each shown character of a paragraph with the source bytes it stands for, in order. The map the
/// norm rules use to place a slip found in the source onto the text the editor shows.
pub(crate) fn plain_map_in(source: &str, verse: bool) -> Vec<(char, Range<usize>)> {
    atoms_in(source, verse)
        .into_iter()
        .map(|atom| (atom.ch, atom.src))
        .collect()
}

fn atoms(source: &str) -> Vec<Atom> {
    atoms_in(source, false)
}

fn atoms_in(source: &str, verse: bool) -> Vec<Atom> {
    let (tokens, mut delims, links) = tokenize(source, verse);
    let emphasis = emphasis(tokens.len(), &mut delims);
    let linked = link_marks(tokens.len(), &links);
    let mut out = Vec::new();
    for (i, token) in tokens.into_iter().enumerate() {
        if emphasis.consumed[i] {
            continue;
        }
        let (ch, src, code) = match token {
            Token::Plain(ch, src) => (ch, src, false),
            Token::Soft(src) => (' ', src, false),
            Token::Delim(ch, at) => (ch, at..at + 1, false),
            Token::Code(ch, src) => (ch, src, true),
            Token::Gone => continue,
        };
        out.push(Atom {
            ch,
            src,
            marks: Marks {
                bold: emphasis.bold[i],
                italic: emphasis.italic[i],
                strike: emphasis.strike[i],
                code,
                link: linked[i].clone(),
            },
        });
    }
    out
}

fn link_marks(count: usize, links: &[LinkSpan]) -> Vec<Option<Rc<str>>> {
    let mut linked = vec![None; count];
    for link in links {
        for slot in &mut linked[link.tokens.clone()] {
            *slot = Some(link.url.clone());
        }
    }
    linked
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

fn run_of(text: String, marks: &Marks) -> Run {
    Run {
        text,
        bold: marks.bold,
        italic: marks.italic,
        strike: marks.strike,
        code: marks.code,
        link: marks.link.as_deref().map(str::to_owned),
    }
}

fn collect_runs(atoms: &[Atom], append: impl Fn(&Atom, &mut String)) -> Vec<Run> {
    let mut runs: Vec<Run> = Vec::new();
    let mut marks: Vec<&Marks> = Vec::new();
    for atom in atoms {
        if let (Some(last), Some(same)) = (runs.last_mut(), marks.last())
            && **same == atom.marks
        {
            append(atom, &mut last.text);
        } else {
            let mut text = String::new();
            append(atom, &mut text);
            runs.push(run_of(text, &atom.marks));
            marks.push(&atom.marks);
        }
    }
    runs
}

/// The runs with the empty ones dropped and neighbours that carry the same marks joined.
pub(crate) fn normalize(runs: &[Run]) -> Vec<Run> {
    let mut out: Vec<Run> = Vec::new();
    for run in runs.iter().filter(|run| !run.text.is_empty()) {
        match out.last_mut() {
            Some(last) if last.marks() == run.marks() => last.text.push_str(&run.text),
            _ => out.push(run.clone()),
        }
    }
    out
}

fn marked_chars(runs: &[Run]) -> Vec<Marked> {
    runs.iter()
        .flat_map(|run| {
            let marks = run.marks();
            run.text.chars().map(move |ch| (ch, marks.clone()))
        })
        .collect()
}

// ── Tokens ──────────────────────────────────────────────────────────────────────────────────────

/// A link whose text is being read: where its text ends, where the whole link ends and where it points.
struct Pending {
    text_end: usize,
    close: usize,
    url: Rc<str>,
    first: usize,
}

struct Lexer<'a> {
    verse: bool,
    source: &'a str,
    chars: Vec<(usize, char)>,
    tokens: Vec<Token>,
    delims: Vec<DelimRun>,
    links: Vec<LinkSpan>,
    pending: Option<Pending>,
}

fn tokenize(source: &str, verse: bool) -> (Vec<Token>, Vec<DelimRun>, Vec<LinkSpan>) {
    let mut lexer = Lexer {
        verse,
        source,
        chars: source.char_indices().collect(),
        tokens: Vec::new(),
        delims: Vec::new(),
        links: Vec::new(),
        pending: None,
    };
    let mut i = 0;
    while i < lexer.chars.len() {
        i = lexer.step(i);
    }
    (lexer.tokens, lexer.delims, lexer.links)
}

impl Lexer<'_> {
    fn step(&mut self, i: usize) -> usize {
        if self.pending.as_ref().is_some_and(|p| p.text_end == i) {
            return self.close_link();
        }
        let (at, ch) = self.chars[i];
        match ch {
            '\\' => escape(self.source, &self.chars, i, &mut self.tokens),
            '`' => code_span(&self.chars, i, &mut self.tokens),
            '*' | '_' => delimiter_run(&self.chars, i, &mut self.tokens, &mut self.delims),
            '~' => self.tilde_run(i),
            '[' => self.open_link(i),
            '\n' | '\r' if self.verse => verse_break(self.source, &self.chars, i, &mut self.tokens),
            '\n' | '\r' => line_break(self.source, &self.chars, i, &mut self.tokens),
            _ => {
                self.tokens.push(Token::Plain(ch, at..at + ch.len_utf8()));
                i + 1
            }
        }
    }

    fn tilde_run(&mut self, i: usize) -> usize {
        let len = self.chars[i..]
            .iter()
            .take_while(|(_, c)| *c == '~')
            .count();
        if len == 2 {
            return delimiter_run(&self.chars, i, &mut self.tokens, &mut self.delims);
        }
        for &(at, ch) in &self.chars[i..i + len] {
            self.tokens.push(Token::Plain(ch, at..at + 1));
        }
        i + len
    }

    fn open_link(&mut self, i: usize) -> usize {
        let (at, ch) = self.chars[i];
        let found = self
            .pending
            .is_none()
            .then(|| link_at(&self.chars, i))
            .flatten();
        let Some((text_end, close, url)) = found else {
            self.tokens.push(Token::Plain(ch, at..at + 1));
            return i + 1;
        };
        self.tokens.push(Token::Gone);
        self.pending = Some(Pending {
            text_end,
            close,
            url: Rc::from(url),
            first: self.tokens.len(),
        });
        i + 1
    }

    fn close_link(&mut self) -> usize {
        let Some(pending) = self.pending.take() else {
            return self.chars.len();
        };
        let last = self.tokens.len();
        self.tokens.push(Token::Gone);
        self.links.push(LinkSpan {
            tokens: pending.first..last,
            url: pending.url,
        });
        pending.close
    }
}

fn byte_end(source: &str, chars: &[(usize, char)], i: usize) -> usize {
    chars.get(i).map_or(source.len(), |(at, _)| *at)
}

fn char_at(chars: &[(usize, char)], i: usize) -> Option<char> {
    chars.get(i).map(|&(_, c)| c)
}

// ── Links ───────────────────────────────────────────────────────────────────────────────────────

/// Where the link that opens at `chars[i]` (`[text](url)`) has its text end, where it ends and what it
/// points to. Images, links with a title, references and empty links are plain text.
fn link_at(chars: &[(usize, char)], i: usize) -> Option<(usize, usize, String)> {
    if i > 0 && char_at(chars, i - 1) == Some('!') {
        return None;
    }
    let text_end = bracket_end(chars, i)?;
    if text_end == i + 1 || char_at(chars, text_end + 1) != Some('(') {
        return None;
    }
    let (url, close) = destination(chars, text_end + 2)?;
    Some((text_end, close, url))
}

/// The index of the `]` that closes the `[` at `chars[open]`, skipping escapes and code spans.
fn bracket_end(chars: &[(usize, char)], open: usize) -> Option<usize> {
    let mut depth = 0_usize;
    let mut j = open;
    while j < chars.len() {
        match chars[j].1 {
            '\\' => j += 1,
            '`' => j = after_code(chars, j) - 1,
            '[' => depth += 1,
            ']' => {
                depth -= 1;
                if depth == 0 {
                    return Some(j);
                }
            }
            _ => {}
        }
        j += 1;
    }
    None
}

/// The index after the code span that opens at `chars[i]`, or after its ticks when it does not close.
fn after_code(chars: &[(usize, char)], i: usize) -> usize {
    let open = backtick_run(chars, i);
    closing_run(chars, i + open, open).unwrap_or(i + open)
}

/// The destination that starts at `chars[from]` and the index after the `)` that ends the link.
fn destination(chars: &[(usize, char)], from: usize) -> Option<(String, usize)> {
    if char_at(chars, from) == Some('<') {
        return angled_destination(chars, from);
    }
    let mut depth = 0_usize;
    let mut url = String::new();
    let mut j = from;
    while j < chars.len() {
        let c = chars[j].1;
        match c {
            ')' if depth == 0 => return (!url.is_empty()).then_some((url, j + 1)),
            ')' => depth -= 1,
            '(' => depth += 1,
            _ if c.is_whitespace() || c.is_control() => return None,
            _ => {}
        }
        url.push(c);
        j += 1;
    }
    None
}

/// A destination between angle brackets, which may hold spaces.
fn angled_destination(chars: &[(usize, char)], from: usize) -> Option<(String, usize)> {
    let end = (from + 1..chars.len()).find(|&k| matches!(chars[k].1, '>' | '<' | '\n'))?;
    let url: String = chars[from + 1..end].iter().map(|&(_, c)| c).collect();
    let closed = char_at(chars, end) == Some('>') && char_at(chars, end + 1) == Some(')');
    (closed && !url.is_empty()).then_some((url, end + 2))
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

/// A code span: its ticks and the one space it may pad itself with show nothing, and what lies
/// between shows as it is. A run of ticks that never closes is text.
fn code_span(chars: &[(usize, char)], i: usize, tokens: &mut Vec<Token>) -> usize {
    let open = backtick_run(chars, i);
    let Some(end) = closing_run(chars, i + open, open) else {
        for &(at, ch) in &chars[i..i + open] {
            tokens.push(Token::Plain(ch, at..at + ch.len_utf8()));
        }
        return i + open;
    };
    let (mut from, mut to) = (i + open, end - open);
    let padded = to > from + 1
        && char_at(chars, from) == Some(' ')
        && char_at(chars, to - 1) == Some(' ')
        && chars[from..to].iter().any(|&(_, c)| c != ' ');
    if padded {
        from += 1;
        to -= 1;
    }
    tokens.push(Token::Gone);
    for &(at, ch) in &chars[from..to] {
        tokens.push(code_char(ch, at));
    }
    tokens.push(Token::Gone);
    end
}

fn code_char(ch: char, at: usize) -> Token {
    match ch {
        '\n' => Token::Code(' ', at..at + 1),
        '\r' => Token::Gone,
        _ => Token::Code(ch, at..at + ch.len_utf8()),
    }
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

/// A line break of verse: a newline that shows as one. The spaces that end the line, which Markdown
/// reads as a hard break, are part of it and show nothing; the spaces that start the next line are the
/// author's indentation and stay.
fn verse_break(source: &str, chars: &[(usize, char)], i: usize, tokens: &mut Vec<Token>) -> usize {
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
    let next = i + if ch == '\r' { 2 } else { 1 };
    tokens.push(Token::Plain('\n', start..byte_end(source, chars, next)));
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

/// Whether a run of `*`, `_` or `~` may open and may close emphasis, by CommonMark's flanking rules.
fn flanking(ch: char, prev: Option<char>, next: Option<char>) -> (bool, bool) {
    let (left, right) = (left_flanking(prev, next), right_flanking(prev, next));
    if ch != '_' {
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
        strike: vec![false; token_count],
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
    let marks = if delims[opener].ch == '~' {
        &mut out.strike
    } else if used == 2 {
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

/// Where a text lives, which decides what it must not read back as.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Place {
    /// A paragraph, or the first paragraph of a list item: its text must not start another block.
    Paragraph,
    /// A line of a heading or a table cell: the text is read as it stands.
    Line,
    /// A paragraph of verse: a newline in its text is a line break of the poem, written as one.
    Verse,
}

impl Place {
    fn verse(self) -> bool {
        self == Place::Verse
    }
}

/// The source of a text after the author's edit: the original bytes with only the changed characters
/// spliced in, or, when that cannot read back as typed, the text written afresh.
///
/// Whatever is returned has been read back: it shows exactly `wanted`, but for the marks Markdown cannot say ([`sayable`]).
pub(crate) fn apply_in(source: &str, wanted: &[Run], place: Place) -> Result<String, EditError> {
    sayable::written(wanted, |runs| apply_runs(source, runs, place))
}

fn apply_runs(source: &str, wanted: &[Run], place: Place) -> Result<String, EditError> {
    let verse = place.verse();
    let old = atoms_in(source, verse);
    if runs_of(&old) == wanted {
        return Ok(source.to_owned());
    }
    let marked = marked_chars(wanted);
    // Each stretch the author changed is spliced on its own, so what lies between two of them keeps
    // its bytes, line endings included. When that cannot be written, the one stretch from the first
    // change to the last is tried, and then the paragraph is written afresh, keeping the line
    // endings that stood where the text did not change.
    let spliced = [
        splice_changes(source, &old, &marked, verse),
        splice_span(source, &old, &marked, verse),
    ];
    if let Some(candidate) = spliced
        .into_iter()
        .flatten()
        .find(|candidate| reads_back(candidate, wanted, place))
    {
        return Ok(candidate);
    }
    rewrite(wanted, &kept_breaks(source, &old, &marked), place)
}

/// The source of a paragraph that has none yet.
pub(crate) fn write_new(wanted: &[Run]) -> Result<String, EditError> {
    write_new_in(wanted, Place::Paragraph)
}

/// [`write_new`] for a text in `place`.
pub(crate) fn write_new_in(wanted: &[Run], place: Place) -> Result<String, EditError> {
    sayable::written(wanted, |runs| rewrite(runs, &Breaks::new(), place))
}

/// The paragraph written afresh from its runs, with `breaks` for the line endings it keeps. When
/// that does not read back, the line endings are written as the spaces they show as.
fn rewrite(wanted: &[Run], breaks: &Breaks, place: Place) -> Result<String, EditError> {
    [breaks, &Breaks::new()]
        .into_iter()
        .map(|kept| serialize(wanted, kept, place))
        .find(|candidate| reads_back(candidate, wanted, place))
        .ok_or(EditError::NotRepresentable)
}

/// The line endings of a paragraph that an edit leaves where they were: for the index of a shown
/// space in the new text, the source bytes of the line ending that stood there.
type Breaks = BTreeMap<usize, String>;

fn kept_breaks(source: &str, old: &[Atom], wanted: &[Marked]) -> Breaks {
    // The characters are compared without their marks: a line ending stays where it was when the
    // author only formats the text around it or across it.
    let before: Vec<char> = old.iter().map(|atom| atom.ch).collect();
    let after: Vec<char> = wanted.iter().map(|(ch, _)| *ch).collect();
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
fn reads_back(candidate: &str, wanted: &[Run], place: Place) -> bool {
    if place == Place::Line {
        return !candidate.contains('\n') && parse_runs(candidate) == wanted;
    }
    let verse = place.verse();
    one_block(candidate)
        && classify_in(candidate, verse) == Kind::Paragraph
        && parse_runs_in(candidate, verse) == wanted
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

fn splice_changes(source: &str, old: &[Atom], wanted: &[Marked], verse: bool) -> Option<String> {
    let before: Vec<Marked> = old.iter().map(Atom::marked).collect();
    write_changes(
        source,
        old,
        wanted,
        &changes(&before, wanted, MAX_DIFFERENCES)?,
        verse,
    )
}

fn splice_span(source: &str, old: &[Atom], wanted: &[Marked], verse: bool) -> Option<String> {
    let before: Vec<Marked> = old.iter().map(Atom::marked).collect();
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
    write_changes(source, old, wanted, &[span], verse)
}

/// The source with each change written in place of the bytes it replaces and every other byte as it was.
fn write_changes(
    source: &str,
    old: &[Atom],
    wanted: &[Marked],
    changes: &[Change],
    verse: bool,
) -> Option<String> {
    let mut out = String::new();
    let mut done = 0;
    for change in changes {
        let (range, text) = piece(source, old, &wanted[change.new.clone()], change, verse)?;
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
    verse: bool,
) -> Option<(Range<usize>, String)> {
    let Some(marks) = uniform(inserted) else {
        return mixed_insertion(source, old, inserted, change, verse);
    };
    let text = written(inserted, marks.as_ref(), verse)?;
    if let Some(range) = source_range(source, old, &change.old, marks.as_ref()) {
        return Some((range, text));
    }
    let marks = marks?;
    if change.old.is_empty() {
        let at = plain_boundary(source, old, change.old.start)?;
        return Some((at..at, insertion(inserted, &marks, verse)));
    }
    if marks.has_extras() {
        return None;
    }
    marking(source, &old[change.old.clone()], inserted, &marks, verse)
}

/// New text that carries more than one set of marks, written where no mark is open: each stretch
/// with its own.
fn mixed_insertion(
    source: &str,
    old: &[Atom],
    inserted: &[Marked],
    change: &Change,
    verse: bool,
) -> Option<(Range<usize>, String)> {
    if !change.old.is_empty() {
        return None;
    }
    let at = plain_boundary(source, old, change.old.start)?;
    let mut text = String::new();
    for group in inserted.chunk_by(|a, b| a.1 == b.1) {
        text.push_str(&insertion(group, &group[0].1, verse));
    }
    Some((at..at, text))
}

/// New text with marks, written where no mark is open: the marks around it.
fn insertion(inserted: &[Marked], marks: &Marks, verse: bool) -> String {
    let run = run_of(inserted.iter().map(|(ch, _)| *ch).collect(), marks);
    let guard = guard_of(std::slice::from_ref(&run), verse);
    marked(&run, 0, &Breaks::new(), guard)
}

/// The inserted characters as source: escaped, except inside a code span, where nothing is and a
/// tick or a line ending cannot be written at all.
fn written(inserted: &[Marked], marks: Option<&Marks>, verse: bool) -> Option<String> {
    if marks.is_some_and(|m| m.code) {
        let raw = inserted
            .iter()
            .all(|(ch, _)| !matches!(ch, '`' | '\n' | '\r'));
        return raw.then(|| inserted.iter().map(|(ch, _)| *ch).collect());
    }
    Some(
        inserted
            .iter()
            .map(|(ch, _)| escaped_in(*ch, verse))
            .collect(),
    )
}

/// A stretch that gains or loses bold or italic: the marks go around it, or the marks around it go,
/// and its own bytes, line endings included, stay as they were when its text did not change.
fn marking(
    source: &str,
    removed: &[Atom],
    inserted: &[Marked],
    marks: &Marks,
    verse: bool,
) -> Option<(Range<usize>, String)> {
    let (first, last) = (removed.first()?, removed.last()?);
    let have = first.marks.emphasis();
    if !removed
        .iter()
        .all(|atom| atom.marks == first.marks && !atom.marks.has_extras())
    {
        return None;
    }
    let range = first.src.start..last.src.end;
    let inner = inner_source(source, &range, removed, inserted, verse);
    let now = marks.emphasis();
    if let Some(extra) = added(have, now) {
        let edges = [first.ch, last.ch, inserted.first()?.0, inserted.last()?.0];
        let spaced = edges.iter().any(|ch| ch.is_whitespace());
        return (!spaced).then(|| (range, delimited(&inner, extra)));
    }
    if now != (false, false) {
        return None;
    }
    let around = around(source, &range, have)?;
    Some((around, inner))
}

/// What goes between the marks of a stretch: its own bytes when its text did not change.
fn inner_source(
    source: &str,
    range: &Range<usize>,
    removed: &[Atom],
    inserted: &[Marked],
    verse: bool,
) -> String {
    let unchanged = removed
        .iter()
        .map(|atom| atom.ch)
        .eq(inserted.iter().map(|(ch, _)| *ch));
    if unchanged {
        source[range.clone()].to_owned()
    } else {
        inserted
            .iter()
            .map(|(ch, _)| escaped_in(*ch, verse))
            .collect()
    }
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
    let plain = |atom: &&Atom| atom.marks.is_plain();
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

fn uniform(inserted: &[Marked]) -> Option<Option<Marks>> {
    let Some((_, first)) = inserted.first() else {
        return Some(None);
    };
    inserted
        .iter()
        .all(|(_, marks)| marks == first)
        .then(|| Some(first.clone()))
}

fn source_range(
    source: &str,
    old: &[Atom],
    removed: &Range<usize>,
    marks: Option<&Marks>,
) -> Option<Range<usize>> {
    if !removed.is_empty() {
        let (first, last) = (&old[removed.start], &old[removed.end - 1]);
        let same = marks.is_none_or(|m| *m == first.marks);
        return same.then_some(first.src.start..last.src.end);
    }
    let marks = marks?;
    let prev = removed.start.checked_sub(1).map(|k| &old[k]);
    let next = old.get(removed.start);
    let at = if let Some(prev) = prev.filter(|p| p.marks == *marks) {
        prev.src.end
    } else if let Some(next) = next.filter(|n| n.marks == *marks) {
        next.src.start
    } else if old.is_empty() && marks.is_plain() {
        source.len()
    } else {
        return None;
    };
    Some(at..at)
}

pub(crate) fn escaped(ch: char) -> String {
    escaped_in(ch, false)
}

/// A character as source: escaped when it would read as a mark, and a line break written as a space,
/// except in verse, where it is written as the newline it shows as.
fn escaped_in(ch: char, verse: bool) -> String {
    match ch {
        '\\' | '*' | '_' | '`' => format!("\\{ch}"),
        '\n' if verse => "\n".to_owned(),
        '\n' | '\r' => " ".to_owned(),
        _ => ch.to_string(),
    }
}

/// What typed text needs escaping beyond the usual so that it does not read back as a mark: `~~`
/// as strike-through, and `](` as the end of a link.
#[derive(Clone, Copy)]
struct Guard {
    tildes: bool,
    brackets: bool,
    verse: bool,
}

fn guard_of(runs: &[Run], verse: bool) -> Guard {
    let text: String = runs
        .iter()
        .filter(|run| !run.code)
        .map(|run| run.text.as_str())
        .collect();
    Guard {
        tildes: text.contains("~~"),
        brackets: text.contains("]("),
        verse,
    }
}

fn escaped_with(ch: char, guard: Guard) -> String {
    match ch {
        '~' if guard.tildes => "\\~".to_owned(),
        '[' | ']' if guard.brackets => format!("\\{ch}"),
        _ => escaped_in(ch, guard.verse),
    }
}

fn serialize(runs: &[Run], breaks: &Breaks, place: Place) -> String {
    let guard = guard_of(runs, place.verse());
    let mut offset = 0;
    let text: String = runs
        .iter()
        .map(|run| {
            let written = marked(run, offset, breaks, guard);
            offset += run.text.chars().count();
            written
        })
        .collect();
    match place {
        Place::Line => text,
        Place::Paragraph => protect_block_start(text),
        Place::Verse => text
            .split('\n')
            .map(|line| protect_block_start(line.to_owned()))
            .collect::<Vec<_>>()
            .join("\n"),
    }
}

fn emphasis_mark(bold: bool, italic: bool) -> &'static str {
    match (bold, italic) {
        (true, true) => "***",
        (true, false) => "**",
        (false, true) => "*",
        (false, false) => "",
    }
}

fn marked(run: &Run, offset: usize, breaks: &Breaks, guard: Guard) -> String {
    let core = run.text.trim();
    let bare = !(run.bold || run.italic || run.strike || run.code || run.link.is_some());
    if core.is_empty() || bare {
        return spelled(&run.text, offset, breaks, guard);
    }
    let start = run.text.len() - run.text.trim_start().len();
    let (lead, tail) = (&run.text[..start], &run.text[start + core.len()..]);
    let at_core = offset + lead.chars().count();
    let at_tail = at_core + core.chars().count();
    let inner = if run.code {
        code_text(core)
    } else {
        spelled(core, at_core, breaks, guard)
    };
    let (strike, emphasis) = (
        if run.strike { "~~" } else { "" },
        emphasis_mark(run.bold, run.italic),
    );
    let wrapped = format!("{strike}{emphasis}{inner}{emphasis}{strike}");
    let (lead, tail) = (
        spelled(lead, offset, breaks, guard),
        spelled(tail, at_tail, breaks, guard),
    );
    match &run.link {
        Some(url) => format!("[{lead}{wrapped}{tail}]({})", destination_text(url)),
        None => format!("{lead}{wrapped}{tail}"),
    }
}

/// A code span around `core`: ticks one longer than the longest run inside, and a space on each side
/// when the text begins or ends with a tick.
fn code_span_text(core: &str) -> (String, bool) {
    let longest = core
        .split(|c| c != '`')
        .map(str::len)
        .max()
        .unwrap_or_default();
    let ticks = "`".repeat(longest + 1);
    (ticks, core.starts_with('`') || core.ends_with('`'))
}

fn code_text(core: &str) -> String {
    let (ticks, pad) = code_span_text(core);
    let space = if pad { " " } else { "" };
    format!("{ticks}{space}{core}{space}{ticks}")
}

/// A link destination as written: bare when it can be, between angle brackets when it has spaces or
/// unbalanced parentheses.
fn destination_text(url: &str) -> String {
    let mut depth = 0_i32;
    let balanced = url.chars().all(|c| {
        depth += i32::from(c == '(') - i32::from(c == ')');
        depth >= 0
    }) && depth == 0;
    let bare = balanced
        && !url.starts_with('<')
        && !url.chars().any(|c| c.is_whitespace() || c.is_control());
    if bare {
        url.to_owned()
    } else {
        format!("<{url}>")
    }
}

/// The text as source: each character escaped, and each space that stands for a line ending the
/// paragraph keeps written as that line ending.
fn spelled(text: &str, offset: usize, breaks: &Breaks, guard: Guard) -> String {
    text.chars()
        .enumerate()
        .map(|(n, ch)| {
            breaks
                .get(&(offset + n))
                .map_or_else(|| escaped_with(ch, guard), Clone::clone)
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
