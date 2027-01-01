//! Cutting a Markdown body into blocks without changing a byte, and telling which blocks the editor
//! can model. A block it cannot model travels as a fixed block that keeps its original bytes.

use std::ops::Range;

use crate::base::lines::{
    BLANKS, Line, fence_closes, fence_open, hard_break_inside, indent, is_blank, is_bullet,
    is_definition, is_heading, is_html, is_ordered, is_setext, is_table_row, is_thematic_row,
    lines, starts_block,
};
use crate::text::rich::Node;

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

/// The line that parts a list from an indented block that is not its own: it says nothing, and Markdown has no
/// other way to part them.
pub(crate) const APART: &str = "<!-- -->";

/// Cuts `body` into blocks. Blank lines separate blocks, except inside a fenced code block, a block that
/// folds and an item of a list. When the body is `verse`, its paragraphs keep the line breaks and the
/// indentation the author wrote.
pub(crate) fn split_blocks_in(body: &str, verse: bool) -> Vec<Span> {
    let all = lines(body);
    let mut spans = Vec::new();
    let mut i = 0;
    while i < all.len() {
        let line = all[i].text(body);
        if is_blank(line) || line == APART {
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
        if let Some(open) = spans.last_mut()
            && let Some(end) = list_last(body, &all, open.range.start, last)
        {
            *open = Span {
                range: open.range.start..all[end].content_end,
                kind: Kind::Rich,
            };
            i = end + 1;
        }
    }
    spans
}

/// Whether `above` and `next` are read as they are alone when one follows the other with `gap` between them.
pub(crate) fn stand_apart(above: &str, gap: &str, next: &str, verse: bool) -> bool {
    let start = above.len() + gap.len();
    let mut alone = split_blocks_in(above, verse);
    alone.extend(split_blocks_in(next, verse).into_iter().map(|span| Span {
        range: start + span.range.start..start + span.range.end,
        kind: span.kind,
    }));
    split_blocks_in(&format!("{above}{gap}{next}"), verse) == alone
}

/// The last line of the list that opens at byte `start`, when it goes on after line `last` and the editor
/// models it: what stands indented under an item is the item's, whatever blank lines there are above it.
fn list_last(body: &str, all: &[Line], start: usize, last: usize) -> Option<usize> {
    let first = (0..=last).rev().find(|&at| all[at].start == start)?;
    let opening = all[first].text(body).trim_start_matches(BLANKS);
    if !(is_bullet(opening) || is_ordered(opening)) {
        return None;
    }
    let end = indented_last(body, all, last);
    if end == last {
        return None;
    }
    let rows: Vec<&str> = all[first..=end]
        .iter()
        .map(|line| line.text(body))
        .collect();
    let end = first + crate::text::rich::list_rows(&rows)? - 1;
    let list = crate::text::rich::parse(&body[start..all[end].content_end])?;
    let spoken = fixed_is_prose(&body[start..all[last].content_end]) && is_one_text(&list);
    (end > last && !spoken).then_some(end)
}

/// The last line an item that reaches line `last` may hold: after a blank line, none that starts at the margin.
fn indented_last(body: &str, all: &[Line], last: usize) -> usize {
    let row = |at: usize| all[at].text(body);
    let mut end = last;
    while let Some(next) = (end + 1..all.len()).find(|&at| !is_blank(row(at)))
        && !(is_blank(row(end + 1)) && indent(row(next)) < 2)
    {
        end = next;
    }
    end
}

/// Whether a list is one item with nothing but text: after a lone `-` line, which is dialogue, that is a
/// paragraph with its indentation.
fn is_one_text(list: &Node) -> bool {
    let is_text = |node: &Node| matches!(node, Node::Paragraph(_) | Node::Verse(_));
    matches!(list, Node::List(list) if list.items.len() == 1 && list.items[0].content.iter().all(is_text))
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
    let Some(counts) = crate::text::rich::pieces(&body[range.clone()]) else {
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

fn block_at(body: &str, all: &[Line], first: usize, verse: bool) -> (usize, Kind) {
    if let Some(fence) = fence_open(all[first].text(body)) {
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
    let marked = |at: usize| crate::text::block_mark::BlockMark::read(all[at].text(body)).is_some();
    if marked(first) {
        return (first, Kind::Fixed { rule: false });
    }
    let mut last = first;
    while last + 1 < all.len()
        && !marked(last + 1)
        && !is_blank(all[last + 1].text(body))
        && fence_open(all[last + 1].text(body)).is_none()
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
    if !crate::text::rich::opens_details(all[first].text(body)) {
        return None;
    }
    let rows: Vec<&str> = all[first..].iter().map(|line| line.text(body)).collect();
    let used = crate::text::rich::details_rows(&rows)?;
    let last = first + used - 1;
    crate::text::rich::parse(&body[all[first].start..all[last].content_end]).map(|_| last)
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
    list_or_paragraph(&rows, first.trim_start_matches(BLANKS))
}

/// A first line that opens Markdown structure rather than prose: code, a heading, a quote, HTML or a
/// footnote definition.
fn non_prose_start(first: &str) -> bool {
    if fence_open(first).is_some() || indent(first) >= 4 {
        return true;
    }
    let rest = first.trim_start_matches(BLANKS);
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
    crate::text::rich::is_lone_verse(rows)
        || (rows.len() > 1
            && rows[..rows.len() - 1]
                .iter()
                .all(|row| crate::text::rich::ends_broken(row)))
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
    // A mark speaks of the block under it, whatever space the line opens with.
    if rows.len() == 1 && crate::text::block_mark::BlockMark::read(rows[0]).is_some() {
        return Kind::Fixed { rule: false };
    }
    // A scene break with its scene marker on the next line is one block, and still a break.
    if crate::text::scene_marker::is_break_with_marker(&rows) {
        return Kind::Fixed { rule: true };
    }
    if is_rich(block, verse) {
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
                row.trim_start_matches(BLANKS)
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

fn fence_close(body: &str, all: &[Line], first: usize, fence: (char, usize)) -> usize {
    (first + 1..all.len())
        .find(|&k| fence_closes(all[k].text(body), fence))
        .unwrap_or(all.len() - 1)
}

/// Whether the editor models the block. A lone `-` line is dialogue the norm check reads as prose, not
/// a list: it stays as it was. In a poem every paragraph is verse already, and a `\` at the end of a line
/// changes nothing.
fn is_rich(block: &str, verse: bool) -> bool {
    match crate::text::rich::parse(block) {
        Some(Node::List(_)) => !fixed_is_prose(block),
        Some(Node::Verse(_)) => !verse,
        read => read.is_some(),
    }
}
