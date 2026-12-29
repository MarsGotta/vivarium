//! The Markdown blocks the editor models beyond a paragraph: ATX headings, bullet, ordered and task
//! lists (nested), quotes, GFM tables and fenced code.
//!
//! A block is read into a [`Node`] that holds only what the author sees and edits, plus, in fields
//! that never take part in comparisons, the style the file wrote it in (the marker of a list, the
//! alignment row of a table, the bytes of every item and cell). A block the author did not change
//! reads back equal to the one the editor sends, and then its bytes are kept. A block they did change
//! is written again in the style it had, with the text of each unchanged paragraph, cell and heading
//! spliced as little as the paragraph rules do. See `rich_write` for the writing.
//!
//! Two blocks more are read from what other tools write in Markdown: a quote whose first line is
//! `[!NOTE]`, as GitHub writes a notice, and a `<details>` with its `<summary>`, whose inside is Markdown.
//!
//! What cannot be modelled (any other HTML, definitions, setext headings, a table with ragged rows, a list that
//! mixes kinds, anything with a tab for indentation) is not read here, and stays a fixed block.

use std::ops::Range;

use crate::blocks::{
    fence_open, hard_break_inside, indent, is_bullet, is_definition, is_heading, is_html,
    is_ordered, is_setext, is_table_row, is_thematic, starts_block,
};
use crate::inline::{Run, normalize, parse_runs, parse_runs_in};

/// A value that takes no part in comparing two blocks: the style a block was written in.
#[derive(Debug, Clone, Default)]
pub struct Quiet<T>(pub(crate) T);

impl<T> PartialEq for Quiet<T> {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

impl<T> Eq for Quiet<T> {}

/// The text of a heading, a paragraph of a list item or a cell: runs of marked text. Two texts are
/// equal when they show the same.
#[derive(Debug, Clone, Default)]
pub struct Text {
    /// The text with its marks.
    pub runs: Vec<Run>,
    pub(crate) src: Option<String>,
}

impl PartialEq for Text {
    fn eq(&self, other: &Self) -> bool {
        normalize(&self.runs) == normalize(&other.runs)
    }
}

impl Eq for Text {}

impl Text {
    /// A text the editor holds, with no source behind it yet.
    #[must_use]
    pub fn new(runs: Vec<Run>) -> Self {
        Self { runs, src: None }
    }

    pub(crate) fn from_src(src: String) -> Self {
        Self {
            runs: parse_runs(&src),
            src: Some(src),
        }
    }
}

/// What a list holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ListKind {
    /// Items marked `-`, `*` or `+`.
    Bullet,
    /// Items numbered `1.` or `1)`.
    Ordered,
    /// Items marked `- [ ]` or `- [x]`.
    Task,
}

/// How a table column is aligned.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Align {
    /// Not aligned: `---`.
    None,
    /// `:---`.
    Left,
    /// `:---:`.
    Center,
    /// `---:`.
    Right,
}

/// One item of a list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Item {
    /// Whether the item is done, for a task list.
    pub checked: Option<bool>,
    /// What the item holds: a paragraph first, then anything that nests under it.
    pub content: Vec<Node>,
    /// How the file wrote the item.
    pub style: Quiet<ItemStyle>,
}

/// How the file wrote an item: its bytes, what stood before its text and its task box.
#[derive(Debug, Clone, Default)]
pub struct ItemStyle {
    pub(crate) raw: String,
    pub(crate) prefix: String,
    pub(crate) task: String,
}

/// How the file wrote a list.
#[derive(Debug, Clone, Default)]
pub struct ListStyle {
    pub(crate) indent: usize,
    pub(crate) marker: char,
    pub(crate) gap: usize,
    pub(crate) same_number: bool,
    pub(crate) loose: bool,
}

/// How the file wrote a heading.
#[derive(Debug, Clone, Default)]
pub struct HeadStyle {
    pub(crate) indent: String,
    pub(crate) gap: String,
    pub(crate) trail: String,
}

/// How the file wrote a quote.
#[derive(Debug, Clone, Default)]
pub struct QuoteStyle {
    pub(crate) indent: usize,
    pub(crate) space: bool,
    pub(crate) spaced: bool,
}

/// How the file wrote a block that folds: its lines before and after what it holds.
#[derive(Debug, Clone, Default)]
pub struct DetailsStyle {
    pub(crate) opening: Vec<String>,
    pub(crate) closing: String,
    /// Whether a blank line stands after the summary, and before `</details>`.
    pub(crate) gaps: (bool, bool),
}

/// How the file wrote a code block.
#[derive(Debug, Clone, Default)]
pub struct CodeStyle {
    pub(crate) fence: String,
    pub(crate) indent: usize,
    pub(crate) opening: String,
    pub(crate) closing: Option<String>,
}

/// One row of a table as the file wrote it, and where each cell's text lies in it.
#[derive(Debug, Clone, Default)]
pub struct RowSource {
    pub(crate) raw: String,
    pub(crate) cells: Vec<Range<usize>>,
}

/// How the file wrote a table.
#[derive(Debug, Clone, Default)]
pub struct TableStyle {
    pub(crate) lead: bool,
    pub(crate) trail: bool,
    pub(crate) delimiter: String,
    pub(crate) rows: Vec<RowSource>,
}

/// A GFM table: a header row and body rows of the same width.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Table {
    /// The alignment of each column.
    pub align: Vec<Align>,
    /// The header cells.
    pub header: Vec<Text>,
    /// The body rows.
    pub rows: Vec<Vec<Text>>,
    /// How the file wrote the table.
    pub style: Quiet<TableStyle>,
}

/// A list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct List {
    /// Bullet, ordered or task.
    pub kind: ListKind,
    /// The number the first item of an ordered list carries.
    pub start: u32,
    /// The items.
    pub items: Vec<Item>,
    /// How the file wrote the list.
    pub style: Quiet<ListStyle>,
}

/// A block of the editor beyond plain prose.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Node {
    /// A paragraph inside a list item or a quote.
    Paragraph(Text),
    /// An ATX heading, level 1 to 6.
    Heading {
        /// The level.
        level: u8,
        /// The heading's text.
        text: Text,
        /// How the file wrote it.
        style: Quiet<HeadStyle>,
    },
    /// A list.
    List(List),
    /// A quote, or a notice: a quote whose first line names its kind, `[!NOTE]`.
    Quote {
        /// The kind the first line names, as the file wrote it, when it is a notice.
        notice: Option<String>,
        /// What it quotes.
        content: Vec<Node>,
        /// How the file wrote it.
        style: Quiet<QuoteStyle>,
    },
    /// A block that folds: `<details>` with its `<summary>`.
    Details {
        /// The line that stays in sight: plain words, with no marks.
        summary: Text,
        /// What it folds away.
        content: Vec<Node>,
        /// How the file wrote it.
        style: Quiet<DetailsStyle>,
    },
    /// A table.
    Table(Table),
    /// A stanza of verse: a paragraph whose lines end in a hard break (`\`). Its text holds a
    /// newline between one line and the next.
    Verse(Text),
    /// A fenced code block.
    Code {
        /// The language, or whatever follows the fence.
        info: String,
        /// The code.
        text: String,
        /// How the file wrote it.
        style: Quiet<CodeStyle>,
    },
}

/// How many blocks may nest in one another; a deeper block stays fixed.
pub(crate) const MAX_DEPTH: usize = 32;

/// Reads a block the editor models beyond a paragraph, or nothing when the source is a paragraph or
/// anything the editor cannot model.
pub(crate) fn parse(source: &str) -> Option<Node> {
    let rows: Vec<&str> = source
        .split('\n')
        .map(|row| row.strip_suffix('\r').unwrap_or(row))
        .collect();
    if rows.iter().any(|row| has_tab_indent(row)) {
        return None;
    }
    let mut nodes = parse_blocks(&rows, 0)?;
    let node = nodes.pop().filter(|_| nodes.is_empty())?;
    (!matches!(node, Node::Paragraph(_))).then_some(node)
}

/// How many rows each block of `source` takes, when `source` holds several blocks that no blank line
/// separates: a paragraph straight above a list, a heading straight above its text, an HTML comment
/// straight under a heading. Each block is a block of its own, kept as the file wrote it. Nothing when
/// the rows are one block, or when any of them is read as no block at all.
pub(crate) fn pieces(source: &str) -> Option<Vec<usize>> {
    let rows: Vec<&str> = source
        .split('\n')
        .map(|row| row.strip_suffix('\r').unwrap_or(row))
        .collect();
    if rows.iter().any(|row| has_tab_indent(row) || blank(row)) {
        return None;
    }
    let mut counts = Vec::new();
    let mut at = 0;
    while at < rows.len() {
        let folded = details(&rows, at, 0).map(|(_, used)| used);
        let used = match folded {
            Some(used) => used,
            None if unmodelled(rows[at]) => unmodelled_rows(&rows, at),
            None => block_at(&rows, at, 0)?.1,
        };
        counts.push(used);
        at += used;
    }
    (counts.len() > 1).then_some(counts)
}

/// How many rows the block that starts at `rows[at]` takes when the editor cannot model it: a scene
/// break with its marker, a thematic break, a comment up to its end, a definition, or code by indentation.
fn unmodelled_rows(rows: &[&str], at: usize) -> usize {
    let row = rows[at];
    let rest = row.trim_start_matches([' ', '\t']);
    if indent(row) >= 4 {
        return rows[at..]
            .iter()
            .take_while(|next| indent(next) >= 4)
            .count();
    }
    if is_thematic(rest) {
        let longest = (2..=rows.len() - at).rev();
        return longest
            .into_iter()
            .find(|used| crate::scenes::is_break_with_marker(&rows[at..at + used]))
            .unwrap_or(1);
    }
    if rest.starts_with("<!--") {
        return rows[at..]
            .iter()
            .position(|next| next.contains("-->"))
            .map_or(rows.len() - at, |end| end + 1);
    }
    if is_html(rest) {
        return rows.len() - at;
    }
    1
}

fn has_tab_indent(row: &str) -> bool {
    row.chars()
        .take_while(|c| matches!(c, ' ' | '\t'))
        .any(|c| c == '\t')
}

fn blank(row: &str) -> bool {
    row.trim_matches([' ', '\t']).is_empty()
}

fn parse_blocks(rows: &[&str], depth: usize) -> Option<Vec<Node>> {
    if depth > MAX_DEPTH {
        return None;
    }
    let mut nodes = Vec::new();
    let mut at = 0;
    while at < rows.len() {
        if blank(rows[at]) {
            at += 1;
            continue;
        }
        let (node, used) = block_at(rows, at, depth)?;
        nodes.push(node);
        at += used;
    }
    Some(nodes)
}

/// Whether a line starts something the editor cannot model: code by indentation, a thematic break,
/// HTML or a definition.
fn unmodelled(row: &str) -> bool {
    let rest = row.trim_start_matches([' ', '\t']);
    indent(row) >= 4 || is_thematic(rest) || is_html(rest) || is_definition(rest)
}

fn block_at(rows: &[&str], at: usize, depth: usize) -> Option<(Node, usize)> {
    let row = rows[at];
    if opens_details(row) {
        return details(rows, at, depth);
    }
    if unmodelled(row) {
        return None;
    }
    if let Some(fence) = fence_open(row) {
        return Some(code(rows, at, fence));
    }
    if is_heading(row.trim_start_matches([' ', '\t'])) {
        return heading(row).map(|node| (node, 1));
    }
    if row.trim_start_matches([' ', '\t']).starts_with('>') {
        return quote(rows, at, depth);
    }
    if marker_of(row).is_some() {
        return list(rows, at, depth);
    }
    if table_starts(rows, at) {
        return table(rows, at);
    }
    paragraph(rows, at, depth == 0)
}

// ── Paragraphs ──────────────────────────────────────────────────────────────────────────────────

/// Whether a line starts a list that may interrupt a paragraph: a bullet or `1.` with text after it.
fn interrupts_with_list(row: &str) -> bool {
    marker_of(row).is_some_and(|m| m.filled && m.number.is_none_or(|n| n == 1))
}

/// Whether a line ends the paragraph above it at the top of a document: a heading, a quote, a comment
/// or a thematic break that is not the underline of a setext heading.
fn interrupts_at_top(row: &str) -> bool {
    let rest = row.trim_start_matches([' ', '\t']);
    indent(row) < 4
        && (is_heading(rest)
            || rest.starts_with('>')
            || rest.starts_with("<!--")
            || (is_thematic(rest) && !is_setext(row)))
}

/// Where the paragraph that starts at `at` ends, or nothing when a block is stuck to it.
fn paragraph_end(rows: &[&str], at: usize, top: bool) -> Option<usize> {
    let mut end = at + 1;
    while end < rows.len()
        && !blank(rows[end])
        && !interrupts_with_list(rows[end])
        && !(top && interrupts_at_top(rows[end]))
    {
        let row = rows[end];
        if starts_block(row, false) || is_setext(row) || is_table_row(row) {
            return None;
        }
        end += 1;
    }
    Some(end)
}

fn paragraph(rows: &[&str], at: usize, top: bool) -> Option<(Node, usize)> {
    let end = paragraph_end(rows, at, top)?;
    let lines = &rows[at..end];
    if hard_break_inside(lines) || (top && is_lone_verse(lines)) {
        return verse(lines).map(|node| (node, end - at));
    }
    let mut text: Vec<&str> = lines.to_vec();
    text[0] = text[0].trim_start_matches([' ', '\t']);
    let last = text.len() - 1;
    text[last] = text[last].trim_end_matches([' ', '\t']);
    Some((Node::Paragraph(Text::from_src(text.join("\n"))), end - at))
}

/// A stanza of one line: the line itself ends in `\`, which is how it is told from a paragraph.
pub(crate) fn is_lone_verse(lines: &[&str]) -> bool {
    let [line] = lines else {
        return false;
    };
    let line = line.trim_end_matches([' ', '\t']);
    ends_broken(line) && !line[..line.len() - 1].trim().is_empty()
}

/// The stanza that `lines` are, when each but the last ends in a hard break written as `\`. A
/// paragraph broken with two spaces stays as the file wrote it.
fn verse(lines: &[&str]) -> Option<Node> {
    let (last, inner) = lines.split_last()?;
    let mut text = Vec::with_capacity(lines.len());
    for row in inner {
        text.push(ends_broken(row).then(|| &row[..row.len() - 1])?);
    }
    let last = last.trim_end_matches([' ', '\t']);
    // Alone, the line's own `\` says it is verse and is none of its words.
    text.push(if is_lone_verse(lines) {
        &last[..last.len() - 1]
    } else {
        last
    });
    let src = text.join("\n");
    Some(Node::Verse(Text {
        runs: parse_runs_in(&src, true),
        src: Some(src),
    }))
}

/// Whether a line ends in a backslash that is not itself escaped.
pub(crate) fn ends_broken(row: &str) -> bool {
    row.chars().rev().take_while(|c| *c == '\\').count() % 2 == 1
}

// ── Headings ────────────────────────────────────────────────────────────────────────────────────

fn heading(row: &str) -> Option<Node> {
    let rest = row.trim_start_matches([' ', '\t']);
    let level = rest.chars().take_while(|c| *c == '#').count();
    let after = &rest[level..];
    let body = after.trim_start_matches([' ', '\t']);
    let content = body.trim_end_matches([' ', '\t']);
    let closing = content.trim_end_matches('#');
    if content.ends_with('#') && (closing.is_empty() || closing.ends_with(' ')) {
        return None;
    }
    Some(Node::Heading {
        level: u8::try_from(level).ok()?,
        text: Text::from_src(content.to_owned()),
        style: Quiet(HeadStyle {
            indent: row[..row.len() - rest.len()].to_owned(),
            gap: after[..after.len() - body.len()].to_owned(),
            trail: body[content.len()..].to_owned(),
        }),
    })
}

// ── Code ────────────────────────────────────────────────────────────────────────────────────────

fn closes(row: &str, (ch, count): (char, usize)) -> bool {
    let rest = row.trim_start_matches([' ', '\t']);
    indent(row) < 4
        && rest.chars().take_while(|c| *c == ch).count() >= count
        && rest.trim_end_matches([ch, ' ', '\t']).is_empty()
}

fn code(rows: &[&str], at: usize, fence: (char, usize)) -> (Node, usize) {
    let opening = rows[at];
    let pad = indent(opening);
    let info = opening.trim_start_matches([' ', '\t'])[fence.1..].trim();
    let close = (at + 1..rows.len()).find(|&k| closes(rows[k], fence));
    let body: Vec<&str> = rows[at + 1..close.unwrap_or(rows.len())]
        .iter()
        .map(|row| unindent(row, pad))
        .collect();
    let node = Node::Code {
        info: info.to_owned(),
        text: body.join("\n"),
        style: Quiet(CodeStyle {
            fence: std::iter::repeat_n(fence.0, fence.1).collect(),
            indent: pad,
            opening: opening.to_owned(),
            closing: close.map(|k| rows[k].to_owned()),
        }),
    };
    (node, close.map_or(rows.len() - at, |k| k + 1 - at))
}

/// A line without up to `width` leading spaces.
fn unindent(row: &str, width: usize) -> &str {
    let spaces = row.chars().take_while(|c| *c == ' ').count().min(width);
    &row[spaces..]
}

// ── Quotes ──────────────────────────────────────────────────────────────────────────────────────

fn quote(rows: &[&str], at: usize, depth: usize) -> Option<(Node, usize)> {
    let end = (at..rows.len())
        .find(|&k| !rows[k].trim_start_matches([' ', '\t']).starts_with('>'))
        .unwrap_or(rows.len());
    let first = rows[at];
    let rest = first.trim_start_matches([' ', '\t']);
    let inner: Vec<&str> = rows[at..end].iter().map(|row| unquote(row)).collect();
    let notice = notice_of(inner[0]);
    let quoted = &inner[usize::from(notice.is_some())..];
    let mut content = parse_blocks(quoted, depth + 1)?;
    if content.is_empty() {
        content.push(Node::Paragraph(Text::from_src(String::new())));
    }
    Some((
        Node::Quote {
            notice: notice.map(str::to_owned),
            content,
            style: Quiet(QuoteStyle {
                indent: indent(first),
                space: rest.len() == 1 || rest[1..].starts_with(' '),
                spaced: quoted.iter().any(|row| blank(row)),
            }),
        },
        end - at,
    ))
}

/// The kind a notice's first line names: `[!NOTE]` and nothing else on the line.
pub(crate) fn notice_of(row: &str) -> Option<&str> {
    let kind = row.trim().strip_prefix("[!")?.strip_suffix(']')?;
    (!kind.is_empty() && kind.chars().all(|c| c.is_ascii_alphabetic())).then_some(kind)
}

/// A quoted line without its `>` and the one space that may follow it.
fn unquote(row: &str) -> &str {
    let rest = &row.trim_start_matches([' ', '\t'])[1..];
    rest.strip_prefix(' ').unwrap_or(rest)
}

// ── Blocks that fold ────────────────────────────────────────────────────────────────────────────

const DETAILS: [&str; 2] = ["<details>", "<details open>"];

/// Whether a line starts a block that folds, with its summary on the same line or on the next.
pub(crate) fn opens_details(row: &str) -> bool {
    let rest = row.trim();
    indent(row) < 4
        && DETAILS.iter().any(|open| {
            rest.strip_prefix(open)
                .is_some_and(|after| after.is_empty() || after.starts_with("<summary>"))
        })
}

/// Where the block that folds from `rows[at]` ends: the line of its own `</details>`, those of the
/// blocks inside it and what a fence holds left out.
fn details_end(rows: &[&str], at: usize) -> Option<usize> {
    let (mut open, mut k) = (0_usize, at);
    while k < rows.len() {
        if let Some(fence) = fence_open(rows[k]) {
            k = (k + 1..rows.len()).find(|&end| closes(rows[end], fence))? + 1;
            continue;
        }
        if opens_details(rows[k]) {
            open += 1;
        } else if rows[k].trim() == "</details>" {
            open -= 1;
            if open == 0 {
                return Some(k);
            }
        }
        k += 1;
    }
    None
}

/// The words between `<summary>` and `</summary>` on one line, when they are only words.
fn summary_of(row: &str) -> Option<String> {
    let words = row
        .trim()
        .strip_prefix("<summary>")?
        .strip_suffix("</summary>")?;
    (!words.contains(['<', '>'])).then(|| {
        words
            .replace("&lt;", "<")
            .replace("&gt;", ">")
            .replace("&amp;", "&")
    })
}

/// A summary's words as HTML holds them.
pub(crate) fn summary_source(words: &str) -> String {
    words
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

/// The block that folds from `rows[at]`, or nothing when it has another shape: then it stays as the file
/// wrote it, in fixed blocks.
fn details(rows: &[&str], at: usize, depth: usize) -> Option<(Node, usize)> {
    if !opens_details(rows[at]) || depth >= MAX_DEPTH {
        return None;
    }
    let end = details_end(rows, at)?;
    let on_first = rows[at].find("<summary>");
    let (head, first) = match on_first {
        Some(from) => (&rows[at][from..], at + 1),
        None => (*rows.get(at + 1)?, at + 2),
    };
    let summary = summary_of(head)?;
    let inside = rows.get(first..end)?;
    let content = parse_blocks(inside, depth + 1)?;
    let node = Node::Details {
        summary: Text::new(vec![Run::plain(&summary)]),
        content,
        style: Quiet(DetailsStyle {
            opening: rows[at..first]
                .iter()
                .map(|row| (*row).to_owned())
                .collect(),
            closing: rows[end].to_owned(),
            gaps: (
                inside.first().is_none_or(|row| blank(row)),
                inside.last().is_none_or(|row| blank(row)),
            ),
        }),
    };
    Some((node, end + 1 - at))
}

/// How many rows the block that folds from the first of them takes, when the editor models it.
pub(crate) fn details_rows(rows: &[&str]) -> Option<usize> {
    details(rows, 0, 0).map(|(_, used)| used)
}

// ── Lists ───────────────────────────────────────────────────────────────────────────────────────

/// The marker that starts a list item.
#[derive(Debug, Clone, Copy)]
struct Marker {
    indent: usize,
    /// `-`, `+`, `*`, `.` or `)`.
    mark: char,
    number: Option<u32>,
    /// The column where the item's content starts.
    column: usize,
    gap: usize,
    /// Whether text follows the marker on its line.
    filled: bool,
}

fn marker_of(row: &str) -> Option<Marker> {
    let pad = indent(row);
    let rest = row.trim_start_matches([' ', '\t']);
    if pad >= 4 {
        return None;
    }
    let (mark, number, width) = if is_bullet(rest) {
        (rest.chars().next()?, None, 1)
    } else if is_ordered(rest) {
        let digits = rest.chars().take_while(char::is_ascii_digit).count();
        (
            rest[digits..].chars().next()?,
            rest[..digits].parse().ok(),
            digits + 1,
        )
    } else {
        return None;
    };
    let body = rest[width..].trim_start_matches([' ', '\t']);
    let gap = rest.len() - width - body.len();
    (gap <= 4 || body.is_empty()).then_some(Marker {
        indent: pad,
        mark,
        number,
        column: pad + width + gap.clamp(1, 4),
        gap: gap.clamp(1, 4),
        filled: !body.is_empty(),
    })
}

fn same_list(first: &Marker, next: &Marker) -> bool {
    first.mark == next.mark && first.number.is_some() == next.number.is_some()
}

/// One item as the list read it: the lines from its marker to its last line.
struct Taken<'a> {
    marker: Marker,
    first: usize,
    end: usize,
    rows: &'a [&'a str],
    depth: usize,
}

fn skip_blank(rows: &[&str], from: usize) -> usize {
    (from..rows.len())
        .find(|&k| !blank(rows[k]))
        .unwrap_or(rows.len())
}

fn list(rows: &[&str], at: usize, depth: usize) -> Option<(Node, usize)> {
    let first = marker_of(rows[at])?;
    let mut items = Vec::new();
    let mut loose = false;
    let mut end = at;
    while end < rows.len() {
        let probe = skip_blank(rows, end);
        let Some(marker) = rows
            .get(probe)
            .and_then(|row| marker_of(row))
            .filter(|m| same_list(&first, m))
        else {
            break;
        };
        let (next, spread) = item_end(rows, probe, &marker);
        loose = loose || spread || probe > end;
        let taken = Taken {
            marker,
            first: probe,
            end: next,
            rows,
            depth,
        };
        items.push((marker, parse_item(&taken)?));
        end = next;
    }
    Some((
        build_list(&first, items, loose)?,
        trim_blank(rows, at, end) - at,
    ))
}

/// Where the item that starts at `rows[at]` ends, and whether a blank line stands inside it.
fn item_end(rows: &[&str], at: usize, marker: &Marker) -> (usize, bool) {
    let mut end = at + 1;
    let mut spread = false;
    while end < rows.len() {
        if blank(rows[end]) {
            let next = skip_blank(rows, end);
            if next < rows.len() && indent(rows[next]) >= marker.column {
                spread = true;
                end = next;
                continue;
            }
            break;
        }
        if indent(rows[end]) < marker.column && !lazy(rows, end) {
            break;
        }
        end += 1;
    }
    (end, spread)
}

/// Whether the line at `end` continues the paragraph of the line before it, with no indentation.
fn lazy(rows: &[&str], end: usize) -> bool {
    let row = rows[end];
    !blank(rows[end - 1])
        && marker_of(row).is_none()
        && !starts_block(row, false)
        && !is_setext(row)
        && !is_table_row(row)
}

fn trim_blank(rows: &[&str], at: usize, mut end: usize) -> usize {
    while end > at + 1 && blank(rows[end - 1]) {
        end -= 1;
    }
    end
}

fn parse_item(taken: &Taken) -> Option<Item> {
    let (marker, rows) = (&taken.marker, taken.rows);
    let end = trim_blank(rows, taken.first, taken.end);
    let line = rows[taken.first];
    let head = line.trim_start_matches([' ', '\t']);
    let skip = (marker.column - marker.indent).min(head.len());
    let mut inner: Vec<&str> = vec![head.get(skip..)?];
    inner.extend(
        rows[taken.first + 1..end]
            .iter()
            .map(|row| unindent(row, marker.column)),
    );
    let mut content = parse_blocks(&inner, taken.depth + 1)?;
    // A marker alone on its line is an item with nothing written yet, whatever nests under it.
    if blank(inner[0]) && !matches!(content.first(), Some(Node::Paragraph(_))) {
        content.insert(0, Node::Paragraph(Text::from_src(String::new())));
    }
    let Some(Node::Paragraph(first)) = content.first_mut() else {
        return None;
    };
    let (checked, task) = take_task(first);
    Some(Item {
        checked,
        content,
        style: Quiet(ItemStyle {
            raw: rows[taken.first..end].join("\n"),
            prefix: line.get(..marker.column.min(line.len()))?.to_owned(),
            task,
        }),
    })
}

/// Whether a line opens with what [`take_task`] takes for the box of a task.
pub(crate) fn opens_task(line: &str) -> bool {
    take_task(&mut Text::from_src(line.to_owned())).0.is_some()
}

/// Takes `[ ] ` or `[x] ` off the front of an item's first paragraph.
fn take_task(text: &mut Text) -> (Option<bool>, String) {
    let Some(src) = text.src.as_deref() else {
        return (None, String::new());
    };
    let (mark, rest) = match src.get(..4) {
        Some(head @ ("[ ] " | "[x] " | "[X] ")) => (head, &src[4..]),
        _ if matches!(src, "[ ]" | "[x]" | "[X]") => (src, ""),
        _ => return (None, String::new()),
    };
    let checked = mark.as_bytes()[1] != b' ';
    let (mark, rest) = (mark.to_owned(), rest.to_owned());
    *text = Text::from_src(rest);
    (Some(checked), mark)
}

fn list_kind(first: &Marker, items: &[(Marker, Item)]) -> Option<ListKind> {
    let tasks = items
        .iter()
        .filter(|(_, item)| item.checked.is_some())
        .count();
    match (first.number.is_some(), tasks) {
        (true, 0) => Some(ListKind::Ordered),
        (false, 0) => Some(ListKind::Bullet),
        (false, n) if n == items.len() => Some(ListKind::Task),
        _ => None,
    }
}

fn build_list(first: &Marker, items: Vec<(Marker, Item)>, loose: bool) -> Option<Node> {
    let kind = list_kind(first, &items)?;
    let numbers: Vec<u32> = items.iter().filter_map(|(m, _)| m.number).collect();
    let start = numbers.first().copied().unwrap_or(1);
    let same_number = numbers.len() > 1 && numbers.iter().all(|n| *n == start);
    let counts_up = numbers.iter().zip(start..).all(|(n, want)| *n == want);
    if kind == ListKind::Ordered && !same_number && !counts_up {
        return None;
    }
    Some(Node::List(List {
        kind,
        start,
        items: items.into_iter().map(|(_, item)| item).collect(),
        style: Quiet(ListStyle {
            indent: first.indent,
            marker: first.mark,
            gap: first.gap,
            same_number,
            loose,
        }),
    }))
}

// ── Tables ──────────────────────────────────────────────────────────────────────────────────────

/// The cells of a table row: where each one's text lies, and whether the row has outer pipes.
struct Cells {
    ranges: Vec<Range<usize>>,
    lead: bool,
    trail: bool,
}

/// The byte positions of the pipes that separate cells, those escaped left out.
fn pipes_of(row: &str) -> Vec<usize> {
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

fn split_cells(row: &str) -> Cells {
    let pipes = pipes_of(row);
    let start = row.len() - row.trim_start_matches([' ', '\t']).len();
    let end = row.trim_end_matches([' ', '\t']).len();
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
    let start = from + (cell.len() - cell.trim_start_matches([' ', '\t']).len());
    start..(from + cell.trim_end_matches([' ', '\t']).len()).max(start)
}

fn delimiter_aligns(row: &str) -> Option<Vec<Align>> {
    if !row.contains('|') {
        return None;
    }
    split_cells(row)
        .ranges
        .iter()
        .map(|range| align_of(&row[range.clone()]))
        .collect()
}

fn align_of(cell: &str) -> Option<Align> {
    let core = cell.trim_matches(':');
    let dashes = !core.is_empty() && core.chars().all(|c| c == '-');
    dashes.then_some(match (cell.starts_with(':'), cell.ends_with(':')) {
        (true, true) => Align::Center,
        (true, false) => Align::Left,
        (false, true) => Align::Right,
        (false, false) => Align::None,
    })
}

fn table_starts(rows: &[&str], at: usize) -> bool {
    rows.get(at + 1).is_some_and(|next| {
        rows[at].contains('|')
            && delimiter_aligns(next)
                .is_some_and(|aligns| aligns.len() == split_cells(rows[at]).ranges.len())
    })
}

fn table(rows: &[&str], at: usize) -> Option<(Node, usize)> {
    let align = delimiter_aligns(rows[at + 1])?;
    let mut end = at + 2;
    while end < rows.len() && !blank(rows[end]) && !starts_block(rows[end], false) {
        end += 1;
    }
    let mut sources = Vec::new();
    let mut texts = Vec::new();
    for row in std::iter::once(&rows[at]).chain(&rows[at + 2..end]) {
        let cells = split_cells(row);
        if cells.ranges.len() != align.len() {
            return None;
        }
        texts.push(
            cells
                .ranges
                .iter()
                .map(|range| Text::from_src(row[range.clone()].to_owned()))
                .collect::<Vec<_>>(),
        );
        sources.push(RowSource {
            raw: (*row).to_owned(),
            cells: cells.ranges,
        });
    }
    let head = split_cells(rows[at]);
    let header = texts.remove(0);
    let style = TableStyle {
        lead: head.lead,
        trail: head.trail,
        delimiter: rows[at + 1].to_owned(),
        rows: sources,
    };
    let table = Table {
        align,
        header,
        rows: texts,
        style: Quiet(style),
    };
    Some((Node::Table(table), end - at))
}

/// The node with every trace of the file's own style taken off: what the editor would hold for a
/// block it made itself.
#[cfg(test)]
pub(crate) fn without_source(node: &Node) -> Node {
    match node {
        Node::Paragraph(text) => Node::Paragraph(Text::new(text.runs.clone())),
        Node::Heading { level, text, .. } => Node::Heading {
            level: *level,
            text: Text::new(text.runs.clone()),
            style: Quiet::default(),
        },
        Node::List(list) => Node::List(List {
            kind: list.kind,
            start: list.start,
            items: list
                .items
                .iter()
                .map(|item| Item {
                    checked: item.checked,
                    content: item.content.iter().map(without_source).collect(),
                    style: Quiet::default(),
                })
                .collect(),
            style: Quiet::default(),
        }),
        Node::Quote {
            notice, content, ..
        } => Node::Quote {
            notice: notice.clone(),
            content: content.iter().map(without_source).collect(),
            style: Quiet::default(),
        },
        Node::Details {
            summary, content, ..
        } => Node::Details {
            summary: Text::new(summary.runs.clone()),
            content: content.iter().map(without_source).collect(),
            style: Quiet::default(),
        },
        Node::Table(table) => Node::Table(table_without_source(table)),
        Node::Verse(text) => Node::Verse(Text::new(text.runs.clone())),
        Node::Code { info, text, .. } => Node::Code {
            info: info.clone(),
            text: text.clone(),
            style: Quiet::default(),
        },
    }
}

#[cfg(test)]
fn table_without_source(table: &Table) -> Table {
    let cells = |row: &Vec<Text>| row.iter().map(|t| Text::new(t.runs.clone())).collect();
    Table {
        align: table.align.clone(),
        header: cells(&table.header),
        rows: table.rows.iter().map(cells).collect(),
        style: Quiet::default(),
    }
}
