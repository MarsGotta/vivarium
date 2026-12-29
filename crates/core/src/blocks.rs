//! Cutting a Markdown body into blocks without changing a byte, and telling which blocks the editor
//! can model. A block it cannot model travels as a fixed block that keeps its original bytes.

use std::ops::Range;

use crate::lines::{Line, lines};

/// What the editor can do with a block.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Kind {
    /// A paragraph of plain prose with its marks.
    Paragraph,
    /// A heading, list, quote, table or fenced code block the editor shows formatted and edits.
    Rich,
    /// Anything else: shown read-only and kept exactly as it was. `rule` marks a thematic break.
    Fixed { rule: bool },
}

/// A block's place in the body: its bytes without the line ending that follows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Span {
    pub(crate) range: Range<usize>,
    pub(crate) kind: Kind,
}

/// Cuts `body` into blocks. Blank lines separate blocks, except inside a fenced code block. When the
/// body is `verse`, its paragraphs keep the line breaks and the indentation the author wrote.
pub(crate) fn split_blocks_in(body: &str, verse: bool) -> Vec<Span> {
    let all = lines(body);
    let mut spans = Vec::new();
    let mut i = 0;
    while i < all.len() {
        if is_blank(body, &all[i]) {
            i += 1;
            continue;
        }
        let (last, kind) = block_at(body, &all, i, verse);
        let whole = all[i].start..all[last].content_end;
        match kind {
            Kind::Fixed { rule: false } => spans.extend(separate(body, &all[i..=last], verse)),
            _ => spans.push(Span { range: whole, kind }),
        }
        i = last + 1;
    }
    spans
}

/// The blocks that rows with no blank line between them hold. A paragraph straight above a list, a
/// heading straight above its text or a comment straight under a heading are blocks of their own; the
/// rows that are one block stay one block, and a block the editor cannot model is kept whole.
fn separate(body: &str, rows: &[Line], verse: bool) -> Vec<Span> {
    let range = rows[0].start..rows[rows.len() - 1].content_end;
    let whole = || {
        vec![Span {
            range: range.clone(),
            kind: classify_in(&body[range.clone()], verse),
        }]
    };
    let Some(counts) = crate::rich::pieces(&body[range.clone()]) else {
        return whole();
    };
    let mut first = 0;
    counts
        .into_iter()
        .map(|used| {
            let piece = rows[first].start..rows[first + used - 1].content_end;
            first += used;
            Span {
                kind: classify_in(&body[piece.clone()], verse),
                range: piece,
            }
        })
        .collect()
}

fn text<'a>(body: &'a str, line: &Line) -> &'a str {
    &body[line.start..line.content_end]
}

fn is_blank(body: &str, line: &Line) -> bool {
    text(body, line).chars().all(|c| matches!(c, ' ' | '\t'))
}

fn block_at(body: &str, all: &[Line], first: usize, verse: bool) -> (usize, Kind) {
    if let Some(fence) = fence_open(text(body, &all[first])) {
        let last = fence_close(body, all, first, fence);
        return (
            last,
            classify_in(&body[all[first].start..all[last].content_end], verse),
        );
    }
    if let Some(last) = details_last(body, all, first) {
        return (last, Kind::Rich);
    }
    // A block mark is a line of its own, whatever follows it.
    let marked = |at: usize| crate::BlockMark::read(text(body, &all[at])).is_some();
    if marked(first) {
        return (first, Kind::Fixed { rule: false });
    }
    let mut last = first;
    while last + 1 < all.len()
        && !marked(last + 1)
        && !is_blank(body, &all[last + 1])
        && fence_open(text(body, &all[last + 1])).is_none()
    {
        last += 1;
    }
    (
        last,
        classify_in(&body[all[first].start..all[last].content_end], verse),
    )
}

/// The last line of the block that folds from line `first`, blank lines and all, when the editor models it.
fn details_last(body: &str, all: &[Line], first: usize) -> Option<usize> {
    if !crate::rich::opens_details(text(body, &all[first])) {
        return None;
    }
    let rows: Vec<&str> = all[first..].iter().map(|line| text(body, line)).collect();
    let used = crate::rich::details_rows(&rows)?;
    let last = first + used - 1;
    crate::rich::parse(&body[all[first].start..all[last].content_end]).map(|_| last)
}

/// Whether a block the editor cannot model still holds prose the norm check reads. A hard-wrapped
/// paragraph is prose, and so is a lone `-` list line that reads as dialogue. Code, headings,
/// quotes, tables, HTML, definitions, thematic breaks and runs of list items are Markdown
/// structure, not prose, and the norm leaves every byte of them alone.
pub(crate) fn fixed_is_prose(source: &str) -> bool {
    let rows: Vec<&str> = source.lines().collect();
    let Some(first) = rows.first() else {
        return false;
    };
    if non_prose_start(first) || rows.iter().any(|row| is_table_row(row)) {
        return false;
    }
    list_or_paragraph(&rows, first.trim_start())
}

/// A first line that opens Markdown structure rather than prose: code, a heading, a quote, HTML or a
/// footnote definition.
fn non_prose_start(first: &str) -> bool {
    if fence_open(first).is_some() || indent(first) >= 4 {
        return true;
    }
    let rest = first.trim_start();
    is_heading(rest) || rest.starts_with('>') || is_html(rest) || is_definition(rest)
}

/// A list reads as prose only as a lone `-` item that may be dialogue; anything else that is left is a
/// paragraph the editor cannot model only for its hard line break.
fn list_or_paragraph(rows: &[&str], rest: &str) -> bool {
    if is_bullet(rest) {
        return rows.len() == 1 && rest.starts_with('-') && may_be_speech(rest);
    }
    if is_ordered(rest) {
        return false;
    }
    !(is_stanza(rows)
        || rows
            .iter()
            .any(|row| is_setext(row) || starts_block(row, false)))
}

/// Whether every line but the last ends in `\`: a stanza of verse, which the editor models.
fn is_stanza(rows: &[&str]) -> bool {
    crate::rich::is_lone_verse(rows)
        || (rows.len() > 1
            && rows[..rows.len() - 1]
                .iter()
                .all(|row| crate::rich::ends_broken(row)))
}

/// Whether the text after a lone `-` can be a spoken line. A link, a checkbox, a bold label or a
/// date at the start, or a link anywhere, make it an item of a list the author keeps, not dialogue.
fn may_be_speech(item: &str) -> bool {
    let text = item.trim_start_matches('-').trim_start();
    !(text.starts_with(['[', '`'])
        || text.starts_with("**")
        || text.starts_with(|c: char| c.is_ascii_digit())
        || text.contains("]("))
}

/// Tells what one block (consecutive non-blank lines) is. In a body that is `verse` a line break
/// inside a paragraph is a line of the poem, whatever way the file wrote it (two spaces, a bare
/// newline), and a line may be indented as far as the author likes without turning the paragraph into code.
pub(crate) fn classify_in(block: &str, verse: bool) -> Kind {
    let rows: Vec<&str> = block.lines().collect();
    if rows.len() == 1 && is_thematic_row(rows[0]) {
        return Kind::Fixed { rule: true };
    }
    // A scene break with its scene marker on the next line is one block, and still a break.
    if crate::scenes::is_break_with_marker(&rows) {
        return Kind::Fixed { rule: true };
    }
    // In a poem every paragraph is verse already, and a `\` at the end of a line changes nothing.
    if is_rich(block) && !(verse && is_stanza(&rows)) {
        return Kind::Rich;
    }
    if is_prose_paragraph(&rows, verse) {
        Kind::Paragraph
    } else {
        Kind::Fixed { rule: false }
    }
}

/// Whether rows that are none of the blocks the editor models read as one paragraph: no row opens
/// another block, and, unless it is verse, none ends in a hard break.
fn is_prose_paragraph(rows: &[&str], verse: bool) -> bool {
    let first = rows.first().is_some_and(|row| {
        // In verse the first line may be indented as far as the author likes.
        starts_block(
            if verse {
                row.trim_start_matches([' ', '\t'])
            } else {
                row
            },
            true,
        )
    });
    let rest = rows
        .iter()
        .skip(1)
        .any(|row| starts_block(row, false) || is_setext(row) || is_table_row(row));
    !(first || rest || (!verse && hard_break_inside(rows)))
}

// ── Fences ──────────────────────────────────────────────────────────────────────────────────────

pub(crate) fn fence_open(line: &str) -> Option<(char, usize)> {
    if indent(line) >= 4 {
        return None;
    }
    let rest = line.trim_start();
    let ch = rest.chars().next().filter(|c| matches!(c, '`' | '~'))?;
    let count = rest.chars().take_while(|c| *c == ch).count();
    let info = &rest[count..];
    (count >= 3 && !(ch == '`' && info.contains('`'))).then_some((ch, count))
}

/// Whether a line closes the fence that `fence_open` read.
pub(crate) fn fence_closes(row: &str, (ch, count): (char, usize)) -> bool {
    let rest = row.trim_start();
    indent(row) < 4
        && rest.chars().take_while(|c| *c == ch).count() >= count
        && rest.trim_end_matches([ch, ' ', '\t']).is_empty()
}

fn fence_close(body: &str, all: &[Line], first: usize, fence: (char, usize)) -> usize {
    (first + 1..all.len())
        .find(|&k| fence_closes(text(body, &all[k]), fence))
        .unwrap_or(all.len() - 1)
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
    let rest = line.trim_start();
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
    indent(row) < 4 && is_thematic(row.trim_start())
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
    let rest = row.trim();
    !rest.is_empty() && (rest.chars().all(|c| c == '=') || rest.chars().all(|c| c == '-'))
}

pub(crate) fn is_table_row(row: &str) -> bool {
    let rest = row.trim();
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

/// Whether the editor models the block. A lone `-` line is dialogue the norm check reads as prose, not
/// a list: it stays as it was.
fn is_rich(block: &str) -> bool {
    let dialogue = fixed_is_prose(block);
    crate::rich::parse(block).is_some_and(|node| !(dialogue && is_list(&node)))
}

fn is_list(node: &crate::rich::Node) -> bool {
    matches!(node, crate::rich::Node::List(_))
}
