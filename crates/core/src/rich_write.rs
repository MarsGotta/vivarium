//! Writing a [`Node`] the author changed back as Markdown, in the style the file had it in.
//!
//! The writer is given the node the editor holds and the node that was read from the file (when the
//! block is not new). Whatever is the same keeps its bytes: an item that did not change is copied
//! with its own lines, a table row that did not change is copied, a cell, a heading or a paragraph
//! that changed is spliced by the paragraph rules, and the markers, indentation, alignment row and
//! fences are the ones the file used. What has no counterpart is written in the canonical form: `- `
//! for bullets, `1. ` for ordered lists, `| a | b |` and `| --- | --- |` for tables, ATX headings.
//!
//! Whatever is returned has been read back: it reads as the node the editor holds.

use std::mem::discriminant;

use crate::diff::changes;
use crate::error::EditError;
use crate::inline::{Place, apply_in, write_new_in};
use crate::rich::{
    Align, CodeStyle, Item, List, ListKind, ListStyle, MAX_DEPTH, Node, QuoteStyle, Table, Text,
    parse,
};

/// The most items or rows told apart one by one before a block counts as rewritten.
const MAX_DIFFERENCES: usize = 600;

/// The block as source, with `eol` between its lines.
///
/// # Errors
/// When the block cannot be written so that it reads back as the editor holds it.
pub(crate) fn write(node: &Node, old: Option<&Node>, eol: &str) -> Result<String, EditError> {
    let text = lines_of(node, old, 0)?.join(eol);
    match parse(&text) {
        Some(read) if read == *node => Ok(text),
        _ => Err(EditError::NotRepresentable),
    }
}

fn lines_of(node: &Node, old: Option<&Node>, depth: usize) -> Result<Vec<String>, EditError> {
    if depth > MAX_DEPTH {
        return Err(EditError::NotRepresentable);
    }
    match node {
        Node::Paragraph(text) => {
            let old_text = match old {
                Some(Node::Paragraph(text)) => Some(text),
                _ => None,
            };
            Ok(leaf(text, old_text, Place::Paragraph)?
                .split('\n')
                .map(str::to_owned)
                .collect())
        }
        Node::Heading { level, text, .. } => heading_lines(*level, text, old),
        Node::List(list) => list_lines(list, old, depth),
        Node::Quote { content, .. } => quote_lines(content, old, depth),
        Node::Table(table) => table_lines(table, old),
        Node::Code { info, text, .. } => Ok(code_lines(info, text, old)),
    }
}

/// The source of a text: the old source when the text did not change, the old source spliced when it
/// did, and the text written afresh when there is no old one.
fn leaf(text: &Text, old: Option<&Text>, place: Place) -> Result<String, EditError> {
    if text.runs.iter().all(|run| run.text.is_empty()) {
        return Ok(String::new());
    }
    match old.and_then(|o| o.src.as_deref().map(|src| (o, src))) {
        Some((o, src)) if o == text => Ok(src.to_owned()),
        Some((_, src)) => apply_in(src, &text.runs, place),
        None => write_new_in(&text.runs, place),
    }
}

fn single_line(text: &str) -> String {
    text.replace(['\n', '\r'], " ")
}

// ── Headings ────────────────────────────────────────────────────────────────────────────────────

fn heading_lines(level: u8, text: &Text, old: Option<&Node>) -> Result<Vec<String>, EditError> {
    let (style, old_text) = match old {
        Some(Node::Heading { style, text, .. }) => (style.0.clone(), Some(text)),
        _ => (crate::rich::HeadStyle::default(), None),
    };
    let content = single_line(&leaf(text, old_text, Place::Line)?);
    let hashes = "#".repeat(usize::from(level));
    if content.is_empty() {
        return Ok(vec![format!("{}{hashes}", style.indent)]);
    }
    let gap = if style.gap.is_empty() {
        " "
    } else {
        &style.gap
    };
    Ok(vec![format!(
        "{}{hashes}{gap}{content}{}",
        style.indent, style.trail
    )])
}

// ── Lists ───────────────────────────────────────────────────────────────────────────────────────

/// For each item of `new`, the item of `old` it stands for: those that did not change, and those that
/// changed in place.
fn align<T: PartialEq>(old: &[T], new: &[T]) -> Vec<Option<usize>> {
    let mut map = align_in_order(old, new);
    // An item or row the author moved is a deletion and an insertion to a diff, but it is the same item: it
    // stands for the identical one that was left unmatched, so its bytes are kept.
    let mut taken: Vec<bool> = vec![false; old.len()];
    for k in map.iter().flatten() {
        taken[*k] = true;
    }
    for (at, slot) in map.iter_mut().enumerate() {
        if slot.is_some() {
            continue;
        }
        if let Some(k) = (0..old.len()).find(|&k| !taken[k] && old[k] == new[at]) {
            taken[k] = true;
            *slot = Some(k);
        }
    }
    map
}

fn align_in_order<T: PartialEq>(old: &[T], new: &[T]) -> Vec<Option<usize>> {
    let mut map = vec![None; new.len()];
    let Some(found) = changes(old, new, MAX_DIFFERENCES) else {
        return map;
    };
    let (mut at_old, mut at_new) = (0, 0);
    for change in &found {
        while at_new < change.new.start {
            map[at_new] = Some(at_old);
            (at_new, at_old) = (at_new + 1, at_old + 1);
        }
        if change.old.len() == change.new.len() {
            for k in 0..change.new.len() {
                map[change.new.start + k] = Some(change.old.start + k);
            }
        }
        (at_new, at_old) = (change.new.end, change.old.end);
    }
    while at_new < new.len() {
        map[at_new] = Some(at_old);
        (at_new, at_old) = (at_new + 1, at_old + 1);
    }
    map
}

fn old_list(old: Option<&Node>) -> Option<&List> {
    match old {
        Some(Node::List(list)) => Some(list),
        _ => None,
    }
}

fn list_style(list: &List, old: Option<&List>) -> ListStyle {
    let canonical = ListStyle {
        indent: 0,
        marker: if list.kind == ListKind::Ordered {
            '.'
        } else {
            '-'
        },
        gap: 1,
        same_number: false,
        loose: false,
    };
    match old {
        Some(o) if (o.kind == ListKind::Ordered) == (list.kind == ListKind::Ordered) => {
            o.style.0.clone()
        }
        Some(o) => ListStyle {
            indent: o.style.0.indent,
            loose: o.style.0.loose,
            ..canonical
        },
        None => canonical,
    }
}

fn item_prefix(list: &List, style: &ListStyle, index: usize) -> String {
    let lead = " ".repeat(style.indent);
    let gap = " ".repeat(style.gap.max(1));
    if list.kind == ListKind::Ordered {
        let step = if style.same_number { 0 } else { index };
        let number = usize::try_from(list.start).unwrap_or_default() + step;
        return format!("{lead}{number}{}{gap}", style.marker);
    }
    format!("{lead}{}{gap}", style.marker)
}

fn list_lines(list: &List, old: Option<&Node>, depth: usize) -> Result<Vec<String>, EditError> {
    let old = old_list(old);
    let style = list_style(list, old);
    let before: &[Item] = old.map_or(&[], |o| &o.items);
    let pairs = align(before, &list.items);
    let mut out = Vec::new();
    for (index, item) in list.items.iter().enumerate() {
        if index > 0 && style.loose {
            out.push(String::new());
        }
        let prefix = item_prefix(list, &style, index);
        let counterpart = pairs[index].map(|k| &before[k]);
        out.extend(item_lines(
            item,
            counterpart,
            &prefix,
            (style.loose, depth),
        )?);
    }
    Ok(out)
}

fn task_box(item: &Item, old: Option<&Item>) -> Option<String> {
    let checked = item.checked?;
    let kept = old
        .filter(|o| o.checked == Some(checked))
        .map(|o| o.style.0.task.clone())
        .filter(|task| !task.is_empty());
    Some(kept.unwrap_or_else(|| if checked { "[x] " } else { "[ ] " }.to_owned()))
}

fn item_lines(
    item: &Item,
    old: Option<&Item>,
    prefix: &str,
    (loose, depth): (bool, usize),
) -> Result<Vec<String>, EditError> {
    if let Some(o) = old.filter(|o| *o == item && o.style.0.prefix == prefix) {
        return Ok(o.style.0.raw.split('\n').map(str::to_owned).collect());
    }
    let mut body = blocks_lines(
        &item.content,
        old.map(|o| o.content.as_slice()),
        (loose, depth + 1),
    )?;
    if body.is_empty() {
        body.push(String::new());
    }
    if let Some(task) = task_box(item, old) {
        body[0] = format!("{task}{}", body[0]);
    }
    let pad = " ".repeat(prefix.len());
    let mut lines = vec![format!("{prefix}{}", body[0]).trim_end().to_owned()];
    lines.extend(body[1..].iter().map(|line| {
        if line.is_empty() {
            String::new()
        } else {
            format!("{pad}{line}")
        }
    }));
    Ok(lines)
}

/// The lines of blocks that follow one another inside an item or a quote: a blank line between two,
/// except before a list nested in a tight item.
fn blocks_lines(
    nodes: &[Node],
    old: Option<&[Node]>,
    (loose, depth): (bool, usize),
) -> Result<Vec<String>, EditError> {
    let mut out = Vec::new();
    for (index, node) in nodes.iter().enumerate() {
        let counterpart = old
            .and_then(|nodes| nodes.get(index))
            .filter(|o| discriminant(*o) == discriminant(node));
        if index > 0 && (loose || !matches!(node, Node::List(_))) {
            out.push(String::new());
        }
        out.extend(lines_of(node, counterpart, depth)?);
    }
    Ok(out)
}

// ── Quotes ──────────────────────────────────────────────────────────────────────────────────────

fn quote_lines(
    content: &[Node],
    old: Option<&Node>,
    depth: usize,
) -> Result<Vec<String>, EditError> {
    let (style, before) = match old {
        Some(Node::Quote { content, style }) => (style.0.clone(), Some(content.as_slice())),
        _ => (
            QuoteStyle {
                indent: 0,
                space: true,
                spaced: false,
            },
            None,
        ),
    };
    let mut inner = blocks_lines(content, before, (style.spaced, depth + 1))?;
    if inner.is_empty() {
        inner.push(String::new());
    }
    let lead = " ".repeat(style.indent);
    let space = if style.space { " " } else { "" };
    Ok(inner
        .into_iter()
        .map(|line| {
            if line.is_empty() {
                format!("{lead}>")
            } else {
                format!("{lead}>{space}{line}")
            }
        })
        .collect())
}

// ── Tables ──────────────────────────────────────────────────────────────────────────────────────

/// A cell's source: one line, with every pipe escaped.
fn cell_source(text: &Text, old: Option<&Text>) -> Result<String, EditError> {
    let source = single_line(&leaf(text, old, Place::Line)?);
    let mut out = String::new();
    let mut escaped = false;
    for ch in source.chars() {
        if ch == '|' && !escaped {
            out.push('\\');
        }
        escaped = ch == '\\' && !escaped;
        out.push(ch);
    }
    Ok(out)
}

fn old_table(old: Option<&Node>) -> Option<&Table> {
    match old {
        Some(Node::Table(table)) => Some(table),
        _ => None,
    }
}

fn table_lines(table: &Table, old: Option<&Node>) -> Result<Vec<String>, EditError> {
    let width = table.align.len();
    if table.header.len() != width || table.rows.iter().any(|row| row.len() != width) {
        return Err(EditError::NotRepresentable);
    }
    let old = old_table(old);
    let (lead, trail) = old.map_or((true, true), |o| (o.style.0.lead, o.style.0.trail));
    let mut out = vec![row_line(
        &table.header,
        old.map(|o| (o.header.as_slice(), 0, o)),
        (lead, trail),
    )?];
    out.push(delimiter_line(table, old, (lead, trail)));
    let before: &[Vec<Text>] = old.map_or(&[], |o| &o.rows);
    let pairs = align(before, &table.rows);
    for (index, row) in table.rows.iter().enumerate() {
        let counterpart = match (old, pairs[index]) {
            (Some(o), Some(k)) => Some((o.rows[k].as_slice(), k + 1, o)),
            _ => None,
        };
        out.push(row_line(row, counterpart, (lead, trail))?);
    }
    Ok(out)
}

/// One row: the file's own line with only the changed cells spliced when the row has a counterpart of
/// the same width, and the canonical `| a | b |` otherwise.
fn row_line(
    cells: &[Text],
    old: Option<(&[Text], usize, &Table)>,
    (lead, trail): (bool, bool),
) -> Result<String, EditError> {
    if let Some((before, at, table)) = old
        && before.len() == cells.len()
        && let Some(source) = table.style.0.rows.get(at)
    {
        let mut line = source.raw.clone();
        for k in (0..cells.len()).rev().filter(|&k| cells[k] != before[k]) {
            line.replace_range(
                source.cells[k].clone(),
                &cell_source(&cells[k], Some(&before[k]))?,
            );
        }
        return Ok(line);
    }
    let texts: Vec<String> = cells
        .iter()
        .map(|cell| cell_source(cell, None))
        .collect::<Result<_, _>>()?;
    Ok(framed(&texts.join(" | "), (lead, trail)))
}

fn framed(inner: &str, (lead, trail): (bool, bool)) -> String {
    format!(
        "{}{inner}{}",
        if lead { "| " } else { "" },
        if trail { " |" } else { "" }
    )
}

fn delimiter_line(table: &Table, old: Option<&Table>, edges: (bool, bool)) -> String {
    if let Some(o) = old.filter(|o| o.align == table.align) {
        return o.style.0.delimiter.clone();
    }
    let cells: Vec<&str> = table
        .align
        .iter()
        .map(|align| match align {
            Align::None => "---",
            Align::Left => ":---",
            Align::Center => ":---:",
            Align::Right => "---:",
        })
        .collect();
    framed(&cells.join(" | "), edges)
}

// ── Code ────────────────────────────────────────────────────────────────────────────────────────

/// The longest run of `ch` that starts a line of `text`: a fence at least one longer cannot be closed
/// by the code inside.
fn longest_fence_in(text: &str, ch: char) -> usize {
    text.split('\n')
        .map(|line| line.trim_start().chars().take_while(|c| *c == ch).count())
        .max()
        .unwrap_or_default()
}

fn code_lines(info: &str, text: &str, old: Option<&Node>) -> Vec<String> {
    let (style, old_info) = match old {
        Some(Node::Code { style, info, .. }) => (style.0.clone(), Some(info.as_str())),
        _ => (
            CodeStyle {
                fence: "```".to_owned(),
                indent: 0,
                opening: String::new(),
                closing: Some(String::new()),
            },
            None,
        ),
    };
    let ch = style.fence.chars().next().unwrap_or('`');
    let length = style.fence.len().max(longest_fence_in(text, ch) + 1);
    let fence: String = std::iter::repeat_n(ch, length).collect();
    let lead = " ".repeat(style.indent);
    let same_fence = fence == style.fence;
    let opening = if same_fence && old_info == Some(info) && !style.opening.is_empty() {
        style.opening.clone()
    } else {
        format!("{lead}{fence}{info}")
    };
    let mut out = vec![opening];
    if !text.is_empty() {
        out.extend(text.split('\n').map(|line| {
            if line.is_empty() {
                String::new()
            } else {
                format!("{lead}{line}")
            }
        }));
    }
    if let Some(closing) = &style.closing {
        let kept = same_fence && !closing.is_empty();
        out.push(if kept {
            closing.clone()
        } else {
            format!("{lead}{fence}")
        });
    }
    out
}

#[cfg(test)]
mod tests {
    use crate::inline::Run;
    use crate::rich::{Node, parse};
    use crate::{BlockKind, Document, Edit, RichNode};

    const ALL: &str = "---\ntype: Branch\n---\n\n# Título uno\n\nUn párrafo con **negrita**, *cursiva*, ~~tachado~~, `código` y [enlace](https://example.com).\n\n* uno **fuerte**\n* dos\n    * anidado a\n    * anidado b\n* tres\n\n3. tercero\n4. cuarto\n\n- [ ] pendiente\n- [x] hecho\n\n> Una cita\n> con dos líneas\n\n| Nombre | Edad |\n| :----- | ---: |\n| Iris   | 30   |\n| Theo   | 41   |\n\n~~~rust\nfn main() {}\n~~~\n\n* * *\n\n<div>html</div>\n\n[^1]: nota\n\nSetext\n======\n";

    fn kinds(source: &str) -> Vec<BlockKind> {
        Document::parse(source.to_owned())
            .blocks()
            .iter()
            .map(|b| b.kind)
            .collect()
    }

    fn compose_with(source: &str, change: impl Fn(&mut RichNode)) -> Result<String, String> {
        let doc = Document::parse(source.to_owned());
        let edits: Vec<Edit> = doc
            .blocks()
            .iter()
            .map(|block| match doc.unchanged_edit(block) {
                Edit::Rich { id, mut node } => {
                    change(&mut node);
                    Edit::Rich { id, node }
                }
                other => other,
            })
            .collect();
        doc.compose(&edits)
            .map(|d| d.source().to_owned())
            .map_err(|e| e.to_string())
    }

    fn typed(text: &str) -> Vec<Run> {
        vec![Run::plain(text)]
    }

    #[test]
    fn every_kind_is_told_apart_and_the_rest_stays_fixed() {
        let rich = BlockKind::Rich;
        let fixed = BlockKind::Fixed { rule: false };
        assert_eq!(
            kinds(ALL),
            vec![
                rich,
                BlockKind::Paragraph,
                rich,
                rich,
                rich,
                rich,
                rich,
                rich,
                BlockKind::Fixed { rule: true },
                fixed,
                fixed,
                fixed
            ]
        );
    }

    #[test]
    fn opening_and_saving_with_no_edit_keeps_every_byte() {
        assert_eq!(compose_with(ALL, |_| {}), Ok(ALL.to_owned()));
    }

    #[test]
    fn editing_one_list_item_changes_only_its_bytes() {
        let wrote = compose_with(ALL, |node| {
            if let RichNode::List(list) = node
                && list.kind == crate::ListKind::Bullet
                && let Some(Node::Paragraph(text)) = list.items[1].content.first_mut()
            {
                text.runs = typed("dos y medio");
            }
        });
        assert_eq!(wrote, Ok(ALL.replace("* dos\n", "* dos y medio\n")));
    }

    #[test]
    fn a_new_item_takes_the_marker_and_indent_of_its_list() {
        let wrote = compose_with(ALL, |node| {
            if let RichNode::List(list) = node
                && let Some(Node::Paragraph(text)) = list.items[0].content.first_mut()
                && text.runs.len() == 2
            {
                let mut item = list.items[2].clone();
                item.content = vec![Node::Paragraph(crate::RichText::new(typed("nuevo")))];
                list.items.insert(1, item);
            }
        });
        assert_eq!(
            wrote,
            Ok(ALL.replace("* uno **fuerte**\n", "* uno **fuerte**\n* nuevo\n"))
        );
    }

    #[test]
    fn a_table_cell_keeps_the_padding_and_the_alignment_row() {
        let wrote = compose_with(ALL, |node| {
            if let RichNode::Table(table) = node {
                table.rows[1][0].runs = typed("Theodoro");
            }
        });
        assert_eq!(wrote, Ok(ALL.replace("| Theo   |", "| Theodoro   |")));
    }

    #[test]
    fn a_new_table_row_is_written_in_the_canonical_form() {
        let wrote = compose_with(ALL, |node| {
            if let RichNode::Table(table) = node {
                let mut row = table.rows[0].clone();
                row[0].runs = typed("Nora");
                row[1].runs = typed("22");
                table.rows.push(row);
            }
        });
        assert_eq!(
            wrote,
            Ok(ALL.replace("| 41   |\n", "| 41   |\n| Nora | 22 |\n"))
        );
    }

    #[test]
    fn a_heading_edit_and_a_level_change_touch_only_the_heading() {
        let wrote = compose_with(ALL, |node| {
            if let RichNode::Heading { level, text, .. } = node {
                *level = 2;
                text.runs = typed("Título dos");
            }
        });
        assert_eq!(wrote, Ok(ALL.replace("# Título uno", "## Título dos")));
    }

    #[test]
    fn a_code_block_keeps_its_fence() {
        let wrote = compose_with(ALL, |node| {
            if let RichNode::Code { text, .. } = node {
                *text = "fn main() {\n    run();\n}".to_owned();
            }
        });
        assert_eq!(
            wrote,
            Ok(ALL.replace("fn main() {}", "fn main() {\n    run();\n}"))
        );
    }

    #[test]
    fn a_task_checked_in_the_editor_is_written_with_an_x() {
        let wrote = compose_with(ALL, |node| {
            if let RichNode::List(list) = node
                && list.kind == crate::ListKind::Task
            {
                list.items[0].checked = Some(true);
            }
        });
        assert_eq!(wrote, Ok(ALL.replace("- [ ] pendiente", "- [x] pendiente")));
    }

    /// Every block of `ALL`, written again from nothing but the model, reads back as itself.
    #[test]
    fn the_writer_alone_reproduces_what_it_read() {
        let doc = Document::parse(ALL.to_owned());
        for block in doc.blocks() {
            let Some(node) = doc.rich_of(block) else {
                continue;
            };
            let bare = crate::rich::without_source(&node);
            let written = super::write(&bare, None, "\n");
            assert_eq!(written.map(|text| parse(&text)), Ok(Some(node)));
        }
    }

    #[test]
    fn multibyte_spaces_and_letters_after_a_marker_never_panic() {
        for source in [
            "\u{a0}- uno",
            "-\u{a0}uno",
            "- \u{a0}uno",
            "-é uno",
            "1.\u{a0}\u{a0}\u{a0}x",
            "-\u{a0}\u{a0}\u{a0}x\n\u{a0}\u{a0}y",
            "- a\n\u{a0}\u{a0}- b",
        ] {
            let doc = Document::parse(source.to_owned());
            let edits: Vec<Edit> = doc.blocks().iter().map(|b| doc.unchanged_edit(b)).collect();
            assert_eq!(
                doc.compose(&edits).map(|d| d.source().to_owned()),
                Ok(source.to_owned())
            );
        }
        assert!(!matches!(kinds("-\u{a0}uno")[0], BlockKind::Rich));
        assert_eq!(kinds("-é uno"), vec![BlockKind::Paragraph]);
    }

    #[test]
    fn very_deep_nesting_stays_fixed_and_keeps_its_bytes() {
        let quotes = format!("{} x", ">".repeat(1000));
        let lists: String = (0..1000)
            .map(|n| format!("{}- x\n", "  ".repeat(n)))
            .collect();
        for source in [quotes, lists.trim_end().to_owned()] {
            let doc = Document::parse(source.clone());
            assert!(
                doc.blocks()
                    .iter()
                    .all(|b| !matches!(b.kind, BlockKind::Rich))
            );
            let edits: Vec<Edit> = doc.blocks().iter().map(|b| doc.unchanged_edit(b)).collect();
            assert_eq!(
                doc.compose(&edits).map(|d| d.source().to_owned()),
                Ok(source)
            );
        }
    }
}
