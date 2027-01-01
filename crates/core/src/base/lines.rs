//! What one line of Markdown says. It is the bottom of the core: whatever reads or writes a text asks here.

use std::ops::Range;

/// What says nothing at the edges of a line of Markdown. Any other space, such as the one that keeps two
/// words together, is a character of the text.
pub(crate) const BLANKS: [char; 2] = [' ', '\t'];

/// Whether a line says nothing.
pub(crate) fn is_blank(line: &str) -> bool {
    line.trim_start_matches(BLANKS).is_empty()
}

/// One line of a text: where its content starts and ends, and where the next line starts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Line {
    pub(crate) start: usize,
    pub(crate) content_end: usize,
    pub(crate) end: usize,
}

impl Line {
    /// What the line says, without its line ending.
    pub(crate) fn text<'a>(&self, body: &'a str) -> &'a str {
        &body[self.start..self.content_end]
    }
}

/// Splits `text` into lines, keeping every byte accounted for: `\n` and `\r\n` end a line.
pub(crate) fn lines(text: &str) -> Vec<Line> {
    let mut out = Vec::new();
    let mut start = 0;
    while start < text.len() {
        let line = line_at(text, start);
        start = line.end;
        out.push(line);
    }
    out
}

fn line_at(text: &str, start: usize) -> Line {
    match text[start..].find('\n') {
        Some(rel) => {
            let newline = start + rel;
            let carriage = newline > start && text.as_bytes()[newline - 1] == b'\r';
            Line {
                start,
                content_end: if carriage { newline - 1 } else { newline },
                end: newline + 1,
            }
        }
        None => Line {
            start,
            content_end: text.len(),
            end: text.len(),
        },
    }
}

// ── Fences ──────────────────────────────────────────────────────────────────────────────────────

pub(crate) fn fence_open(line: &str) -> Option<(char, usize)> {
    if indent(line) >= 4 {
        return None;
    }
    let rest = line.trim_start_matches(BLANKS);
    let ch = rest.chars().next().filter(|c| matches!(c, '`' | '~'))?;
    let count = rest.chars().take_while(|c| *c == ch).count();
    let info = &rest[count..];
    (count >= 3 && !(ch == '`' && info.contains('`'))).then_some((ch, count))
}

/// Whether a line closes the fence that `fence_open` read.
pub(crate) fn fence_closes(row: &str, (ch, count): (char, usize)) -> bool {
    let rest = row.trim_start_matches(BLANKS);
    indent(row) < 4
        && rest.chars().take_while(|c| *c == ch).count() >= count
        && rest.trim_end_matches([ch, ' ', '\t']).is_empty()
}

/// Reads the rows of a text one after another and tells the code apart from the rest: a fence ends only at
/// one of its own sign and at least its length. Code that is never closed runs to the end.
#[derive(Debug, Clone, Copy, Default)]
pub struct Fences(Option<(char, usize)>);

impl Fences {
    /// Whether `row`, the next one without its line ending, is a fence or the code inside one.
    pub fn code(&mut self, row: &str) -> bool {
        match self.0 {
            Some(fence) => {
                if fence_closes(row, fence) {
                    self.0 = None;
                }
                true
            }
            None => {
                self.0 = fence_open(row);
                self.0.is_some()
            }
        }
    }
}

/// The line that would close the code `block` leaves open.
pub(crate) fn unclosed(block: &str) -> Option<String> {
    let mut rows = block.lines();
    let fence = fence_open(rows.next()?)?;
    let closed = rows.any(|row| fence_closes(row, fence));
    (!closed).then(|| std::iter::repeat_n(fence.0, fence.1).collect())
}

// ── Lines that start something other than a paragraph ──────────────────────────────────────────

pub(crate) fn indent(line: &str) -> usize {
    line.chars()
        .take_while(|c| matches!(c, ' ' | '\t'))
        .map(|c| if c == '\t' { 4 } else { 1 })
        .sum()
}

/// Whether a line would start a block that is not a paragraph. The first line of a block that is
/// indented four columns is code; later lines of a paragraph may be indented freely.
pub(crate) fn starts_block(line: &str, first: bool) -> bool {
    if first && indent(line) >= 4 {
        return true;
    }
    let rest = line.trim_start_matches(BLANKS);
    is_heading(rest)
        || is_thematic(rest)
        || rest.starts_with('>')
        || is_bullet(rest)
        || is_ordered(rest)
        || fence_open(line).is_some()
        || is_html(rest)
        || is_definition(rest)
}

pub(crate) fn is_heading(rest: &str) -> bool {
    let hashes = rest.chars().take_while(|c| *c == '#').count();
    (1..=6).contains(&hashes)
        && rest[hashes..]
            .chars()
            .next()
            .is_none_or(|c| matches!(c, ' ' | '\t'))
}

/// Whether a line is a thematic break (`* * *`, `---`, `___`).
pub(crate) fn is_thematic_row(row: &str) -> bool {
    indent(row) < 4 && is_thematic(row.trim_start_matches(BLANKS))
}

pub(crate) fn is_thematic(rest: &str) -> bool {
    let marks: Vec<char> = rest.chars().filter(|c| !matches!(c, ' ' | '\t')).collect();
    marks.len() >= 3 && matches!(marks[0], '*' | '-' | '_') && marks.iter().all(|c| *c == marks[0])
}

pub(crate) fn is_bullet(rest: &str) -> bool {
    let mut chars = rest.chars();
    matches!(chars.next(), Some('-' | '+' | '*'))
        && chars.next().is_none_or(|c| matches!(c, ' ' | '\t'))
}

pub(crate) fn is_ordered(rest: &str) -> bool {
    let digits = rest.chars().take_while(char::is_ascii_digit).count();
    if !(1..=9).contains(&digits) {
        return false;
    }
    let mut after = rest[digits..].chars();
    matches!(after.next(), Some('.' | ')')) && after.next().is_none_or(|c| matches!(c, ' ' | '\t'))
}

pub(crate) fn is_html(rest: &str) -> bool {
    let mut chars = rest.chars();
    chars.next() == Some('<')
        && chars
            .next()
            .is_some_and(|c| c.is_ascii_alphabetic() || matches!(c, '/' | '!' | '?'))
}

pub(crate) fn is_definition(rest: &str) -> bool {
    rest.strip_prefix('[')
        .and_then(|inner| inner.find("]:").map(|at| &inner[..at]))
        .is_some_and(|label| !label.contains(']'))
}

pub(crate) fn is_setext(row: &str) -> bool {
    let rest = row.trim_matches(BLANKS);
    !rest.is_empty() && (rest.chars().all(|c| c == '=') || rest.chars().all(|c| c == '-'))
}

pub(crate) fn is_table_row(row: &str) -> bool {
    let rest = row.trim_matches(BLANKS);
    rest.contains('|')
        && rest.contains('-')
        && rest
            .chars()
            .all(|c| matches!(c, '|' | '-' | ':' | ' ' | '\t'))
}

pub(crate) fn hard_break_inside(rows: &[&str]) -> bool {
    let inner = rows.len().saturating_sub(1);
    rows.iter().take(inner).any(|row| {
        row.ends_with("  ") || row.chars().rev().take_while(|c| *c == '\\').count() % 2 == 1
    })
}

/// The level of a heading written at the margin with a space after its marks, and what it says: the
/// headings a file's sections are cut by.
pub(crate) fn heading(line: &str) -> Option<(usize, &str)> {
    let level = line.len() - line.trim_start_matches('#').len();
    ((1..=6).contains(&level) && line[level..].starts_with(' '))
        .then(|| (level, line[level..].trim()))
}

/// The cells of a table row: where each one's text lies, and whether the row has outer pipes.
pub(crate) struct Cells {
    pub(crate) ranges: Vec<Range<usize>>,
    pub(crate) lead: bool,
    pub(crate) trail: bool,
}

/// The byte positions of the pipes that separate cells, those escaped left out.
pub(crate) fn pipes_of(row: &str) -> Vec<usize> {
    let bytes = row.as_bytes();
    let mut pipes = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'\\' {
            i += 1;
        } else if bytes[i] == b'|' {
            pipes.push(i);
        }
        i += 1;
    }
    pipes
}

/// Where each cell of a table's row stands, without the blanks around it. A pipe written `\\|` is a word of
/// its cell.
pub(crate) fn split_cells(row: &str) -> Cells {
    let pipes = pipes_of(row);
    let start = row.len() - row.trim_start_matches(BLANKS).len();
    let end = row.trim_end_matches(BLANKS).len();
    let lead = pipes.first() == Some(&start);
    let trail = pipes.last().is_some_and(|&p| p + 1 == end) && (pipes.len() > 1 || !lead);
    let mut edges = vec![if lead { start + 1 } else { start }];
    for &pipe in &pipes {
        if !(lead && pipe == start) && !(trail && pipe + 1 == end) {
            edges.extend([pipe, pipe + 1]);
        }
    }
    edges.push(if trail { end - 1 } else { end });
    Cells {
        ranges: edges
            .chunks(2)
            .map(|pair| trimmed(row, pair[0], pair[1]))
            .collect(),
        lead,
        trail,
    }
}

fn trimmed(row: &str, from: usize, to: usize) -> Range<usize> {
    let cell = &row[from..to.max(from)];
    let start = from + (cell.len() - cell.trim_start_matches(BLANKS).len());
    start..(from + cell.trim_end_matches(BLANKS).len()).max(start)
}

/// What each cell of a table's row says, as the editor shows its words.
#[must_use]
pub fn cells(row: &str) -> Vec<String> {
    let row = row.trim();
    split_cells(row)
        .ranges
        .into_iter()
        .map(|cell| row[cell].trim().replace("\\|", "|"))
        .collect()
}

/// One range of the text: where it starts and where it ends, in bytes.
pub type Span = (usize, usize);

/// A section of a file: a heading and what follows it up to the next heading as high or higher.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Section {
    /// The heading's text.
    pub title: String,
    /// How many `#` the heading has.
    pub depth: usize,
    /// The heading line.
    pub heading: Span,
    /// What follows the heading line, to the end of the section.
    pub body: Span,
}
