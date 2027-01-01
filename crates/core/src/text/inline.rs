//! The text of one paragraph as the editor shows it: characters with bold and italic, and for each
//! shown character the bytes of the source it stands for. That map is what lets `inline_write` splice
//! an edit into the original bytes instead of writing the paragraph again. It only reads: the blocks
//! are built on it.

mod edges;

use std::ops::Range;
use std::rc::Rc;

pub(crate) use edges::{is_silent, settled, stanzas};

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

    pub(crate) fn marks(&self) -> Marks {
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
pub(crate) struct Marks {
    pub(crate) bold: bool,
    pub(crate) italic: bool,
    pub(crate) strike: bool,
    pub(crate) code: bool,
    pub(crate) link: Option<Rc<str>>,
}

impl Marks {
    /// Whether the marks include none that the splice machinery cannot write around a stretch:
    /// anything beyond bold and italic.
    pub(crate) fn has_extras(&self) -> bool {
        self.strike || self.code || self.link.is_some()
    }

    pub(crate) fn emphasis(&self) -> (bool, bool) {
        (self.bold, self.italic)
    }

    pub(crate) fn is_plain(&self) -> bool {
        self.emphasis() == (false, false) && !self.has_extras()
    }
}

/// One shown character and the source bytes it stands for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Atom {
    pub(crate) ch: char,
    pub(crate) src: Range<usize>,
    pub(crate) marks: Marks,
}

impl Atom {
    pub(crate) fn marked(&self) -> Marked {
        (self.ch, self.marks.clone())
    }
}

pub(crate) type Marked = (char, Marks);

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
    parse_runs_in(source, Place::Paragraph)
}

/// [`parse_runs`] for a text in `place`. In verse each line break of the source is a line of the poem, shown
/// as a newline, and the spaces that indent a line stay. The two spaces that end a line in Markdown
/// to mean a break show nothing: the newline is the break.
pub(crate) fn parse_runs_in(source: &str, place: Place) -> Vec<Run> {
    runs_of(&atoms_in(source, place))
}

/// Each shown character of a paragraph with the source bytes it stands for, in order. The map the
/// norm rules use to place a slip found in the source onto the text the editor shows.
pub(crate) fn plain_map_in(source: &str, place: Place) -> Vec<(char, Range<usize>)> {
    atoms_in(source, place)
        .into_iter()
        .map(|atom| (atom.ch, atom.src))
        .collect()
}

fn atoms(source: &str) -> Vec<Atom> {
    atoms_in(source, Place::Paragraph)
}

/// How many texts `work` reads to know their marks: what opening and saving a long text costs.
#[cfg(test)]
pub(crate) fn texts_read(work: impl FnOnce()) -> usize {
    let before = TEXTS_READ.get();
    work();
    TEXTS_READ.get() - before
}

#[cfg(test)]
thread_local! {
    static TEXTS_READ: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

pub(crate) fn atoms_in(source: &str, place: Place) -> Vec<Atom> {
    #[cfg(test)]
    TEXTS_READ.set(TEXTS_READ.get() + 1);
    let (tokens, mut delims, links) = tokenize(source, place);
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

pub(crate) fn runs_of(atoms: &[Atom]) -> Vec<Run> {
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

pub(crate) fn run_of(text: String, marks: &Marks) -> Run {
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

pub(crate) fn marked_chars(runs: &[Run]) -> Vec<Marked> {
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
    place: Place,
    source: &'a str,
    chars: Vec<(usize, char)>,
    tokens: Vec<Token>,
    delims: Vec<DelimRun>,
    links: Vec<LinkSpan>,
    pending: Option<Pending>,
}

fn tokenize(source: &str, place: Place) -> (Vec<Token>, Vec<DelimRun>, Vec<LinkSpan>) {
    let mut lexer = Lexer {
        place,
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
            '\n' | '\r' if self.place.is_verse() => {
                verse_break(self.source, &self.chars, i, &mut self.tokens)
            }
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
        // After a `!` it is a picture, unless the `!` is escaped.
        let picture = matches!(self.tokens.last(), Some(Token::Plain('!', src)) if src.len() == 1);
        let opens = self.pending.is_none() && !picture;
        let found = opens.then(|| link_at(&self.chars, i)).flatten();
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
/// points to. Links with a title, references and empty links are plain text.
fn link_at(chars: &[(usize, char)], i: usize) -> Option<(usize, usize, String)> {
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

pub(crate) fn is_space(c: Option<char>) -> bool {
    c.is_none_or(char::is_whitespace)
}

fn is_mark(c: Option<char>) -> bool {
    c.is_some_and(is_punct)
}

pub(crate) fn left_flanking(prev: Option<char>, next: Option<char>) -> bool {
    !is_space(next) && (!is_mark(next) || is_space(prev) || is_mark(prev))
}

pub(crate) fn right_flanking(prev: Option<char>, next: Option<char>) -> bool {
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

/// Where a text lives, which decides what it must not read back as.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Place {
    /// A paragraph, or the first paragraph of a list item: its text must not start another block.
    Paragraph,
    /// A line of a heading or a table cell: the text is read as it stands.
    Line,
    /// A paragraph of verse: a newline in its text is a line break of the poem, written as this line ending.
    Verse(&'static str),
}

impl Place {
    pub(crate) fn is_verse(self) -> bool {
        matches!(self, Place::Verse(_))
    }
}
