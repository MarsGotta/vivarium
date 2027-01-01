//! Writing a [`Node`] the author changed back as Markdown, in the style the file had it in.
//!
//! The writer is given the node the editor holds and the node that was read from the file (when the
//! block is not new). Whatever is the same keeps its bytes: an item that did not change is copied
//! with its own lines, a table row that did not change is copied, a cell, a heading or a paragraph
//! that changed is spliced by the paragraph rules, and the markers, indentation, alignment row and
//! fences are the ones the file used. What has no counterpart is written in the canonical form: `- `
//! for bullets, `1. ` for ordered lists, `| a | b |` and `| --- | --- |` for tables, ATX headings.
//!
//! Whatever is returned has been read back: it reads as the node the editor holds or as the nearest one a file can hold.

use std::mem::discriminant;

use crate::base::diff::changes;
use crate::base::lines::{BLANKS, indent, is_thematic, pipes_of};
use crate::text::blocks::{Kind, fixed_is_prose, split_blocks_in};
use crate::text::inline::{Place, Run, is_silent};
use crate::text::inline_write::{apply_in, given_back, write_new_in};
use crate::text::rich::{
    Align, CodeStyle, DetailsStyle, Item, List, ListKind, ListStyle, Node, QuoteStyle, Table, Text,
    closes_heading, may_interrupt, notice_of, opens_task, parse, summary_source,
};
use crate::text::rich_text;

/// The most items or rows told apart one by one before a block counts as rewritten.
const MAX_DIFFERENCES: usize = 600;

/// The block as source, with `eol` between its lines: as the editor holds it or, when no file can hold that, in the
/// nearest way one can, with every word of it. When the style the file had does not suit what the block says now, it
/// is written in the usual one. `verse` says how the file is read.
pub(crate) fn write(node: &Node, old: Option<&Node>, eol: &str, verse: bool) -> String {
    let exactly = |node: &Node, old| exactly(node, old, eol, verse);
    exactly(node, old).unwrap_or_else(|| {
        let ways = holdable(node);
        let any = |old| ways.iter().find_map(|way| exactly(way, old));
        any(old)
            .or_else(|| exactly(node, None))
            .or_else(|| any(None))
            .unwrap_or_else(|| apart(&ways[1], eol, verse))
    })
}

/// The block as source, when the file reads it back as `node`. A line alone with a hyphen is read as
/// dialogue, so a list of one item may open with an asterisk.
fn exactly(node: &Node, old: Option<&Node>, eol: &str, verse: bool) -> Option<String> {
    let text = lines_of(node, old).join(eol);
    let alone = matches!(node, Node::List(list) if list.items.len() == 1);
    let starred = alone.then(|| text.replacen('-', "*", 1));
    let reads_back = |text: &String| {
        matches!(&split_blocks_in(text, verse)[..], [block] if block.kind == Kind::Rich)
            && parse(text).as_ref() == Some(node)
    };
    [Some(text), starred].into_iter().flatten().find(reads_back)
}

/// What a file can hold of a block: each of its texts as it is given back, and the same without the lines that say
/// nothing. Markdown has no way to write some of the empty lines the editor holds while the author is writing (the one
/// Enter opens inside a quote, an item with nothing in it under another): those are left out until they say
/// something, as an empty paragraph is.
pub(crate) fn holdable(node: &Node) -> [Node; 2] {
    let mut node = node.clone();
    settle(&mut node);
    let said = with_words(&node);
    [node, said]
}

fn settle(node: &mut Node) {
    match node {
        Node::Paragraph(text) => give_back(text, Place::Paragraph),
        Node::Heading { text, .. } => give_back(text, Place::Line),
        Node::Verse(text) => {
            give_back(text, Place::Verse("\n"));
            // Four spaces before its first line would make code of it.
            indent_below(text, 4);
        }
        Node::Table(Table { header, rows, .. }) => {
            let cells = header.iter_mut().chain(rows.iter_mut().flatten());
            cells.for_each(give_back_cell);
        }
        Node::List(list) => {
            let items = list.items.iter_mut();
            items.for_each(|item| settle_inside(&mut item.content));
        }
        Node::Quote { content, .. } => settle_inside(content),
        Node::Details {
            summary, content, ..
        } => {
            give_back(summary, Place::Line);
            settle_inside(content);
        }
        // What follows the fence is one line, and a tick in it would make a paragraph of that line.
        Node::Code { info, .. } => {
            let words: Vec<&str> = info.split_whitespace().collect();
            *info = words.join(" ").replace('`', "");
        }
    }
}

/// [`settle`] for the blocks another one holds, where one line alone is no verse and the spaces before a verse that
/// follows a list would put it in the list.
fn settle_inside(content: &mut [Node]) {
    let mut below_list = false;
    for node in content {
        settle(node);
        if let Node::Verse(text) = node {
            if below_list {
                indent_below(text, 1);
            }
            if !rich_text::shown(text).contains('\n') {
                *node = Node::Paragraph(Text::new(given_back(&text.runs, Place::Paragraph)));
            }
        }
        below_list = matches!(node, Node::List(_)) || below_list && says_nothing(node);
    }
}

fn indent_below(text: &mut Text, columns: usize) {
    let too_far = |run: &&mut Run| indent(&run.text) >= columns;
    while let Some(run) = text.runs.first_mut().filter(too_far) {
        run.text.remove(0);
    }
}

fn give_back(text: &mut Text, place: Place) {
    *text = Text::new(given_back(&text.runs, place));
}

/// A bar with a backslash before it ends the cell when they are code or part of a link: there they are only words.
fn give_back_cell(cell: &mut Text) {
    give_back(cell, Place::Line);
    if !pipes_of(&cell_source(cell, None)).is_empty() {
        *cell = Text::new(vec![Run::plain(&rich_text::shown(cell))]);
    }
}

/// A block no file can hold as one, such as one nested too deep, as the blocks it holds.
fn apart(node: &Node, eol: &str, verse: bool) -> String {
    let texts = |texts: Vec<&Text>| texts.into_iter().cloned().map(Node::Paragraph).collect();
    let held: Vec<Node> = match node {
        Node::Paragraph(text) => return write_new_in(&text.runs, Place::Paragraph),
        Node::List(list) => {
            let inside = list.items.iter().flat_map(|item| &item.content);
            inside.cloned().collect()
        }
        Node::Quote { content, .. } => content.clone(),
        Node::Details {
            summary, content, ..
        } => {
            let summary = std::iter::once(Node::Paragraph(summary.clone()));
            summary.chain(content.iter().cloned()).collect()
        }
        Node::Code { text, .. } => vec![Node::Paragraph(Text::new(vec![Run::plain(text)]))],
        Node::Heading { .. } | Node::Verse(_) | Node::Table(_) => texts(rich_text::texts(node)),
    };
    let said = held.iter().filter(|node| !says_nothing(node));
    let written: Vec<String> = said.map(|node| write(node, None, eol, verse)).collect();
    written.join(&eol.repeat(2))
}

/// Whether a block says nothing: no words, no code, no box of a task.
pub(crate) fn says_nothing(node: &Node) -> bool {
    match node {
        Node::Paragraph(text) => is_silent(&text.runs),
        Node::List(list) => list.items.iter().all(is_hollow),
        Node::Quote {
            notice, content, ..
        } => notice.is_none() && content.iter().all(says_nothing),
        _ => false,
    }
}

fn is_hollow(item: &Item) -> bool {
    item.checked.is_none() && item.content.iter().all(says_nothing)
}

/// The block without the lines inside it that say nothing.
fn with_words(node: &Node) -> Node {
    let mut node = node.clone();
    match &mut node {
        Node::List(list) => {
            list.items.retain(|item| !is_hollow(item));
            for item in &mut list.items {
                item.content = item_with_words(&item.content);
            }
        }
        Node::Quote { content, .. } => {
            *content = all_with_words(content);
            // A quote with nothing in it is its mark alone, which reads as one empty line.
            if content.is_empty() {
                content.push(empty_line());
            }
        }
        Node::Details { content, .. } => *content = all_with_words(content),
        _ => {}
    }
    node
}

fn all_with_words(nodes: &[Node]) -> Vec<Node> {
    nodes
        .iter()
        .filter(|node| !says_nothing(node))
        .map(with_words)
        .collect()
}

/// What an item holds, which always opens with a paragraph, said or not.
fn item_with_words(content: &[Node]) -> Vec<Node> {
    let mut kept = all_with_words(content);
    if !matches!(kept.first(), Some(Node::Paragraph(_))) {
        kept.insert(0, empty_line());
    }
    kept
}

fn empty_line() -> Node {
    Node::Paragraph(Text::new(Vec::new()))
}

fn lines_of(node: &Node, old: Option<&Node>) -> Vec<String> {
    match node {
        Node::Paragraph(text) => paragraph_lines(text, old),
        Node::Heading { level, text, .. } => heading_lines(*level, text, old),
        Node::List(list) => list_lines(list, &list_style(list, old_list(old), None), old),
        Node::Quote {
            notice, content, ..
        } => quote_lines((notice.as_deref(), content), old),
        Node::Details {
            summary, content, ..
        } => details_lines((summary, content), old),
        Node::Table(table) => table_lines(table, old),
        Node::Verse(text) => verse_lines(text, old),
        Node::Code { info, text, .. } => code_lines(info, text, old),
    }
}

fn paragraph_lines(text: &Text, old: Option<&Node>) -> Vec<String> {
    let old_text = match old {
        Some(Node::Paragraph(text)) => Some(text),
        _ => None,
    };
    let written = leaf(text, old_text, Place::Paragraph);
    written.split('\n').map(str::to_owned).collect()
}

/// The source of a text: the old source when the text did not change, the old source spliced when it
/// did, and the text written afresh when there is no old one.
fn leaf(text: &Text, old: Option<&Text>, place: Place) -> String {
    match old.and_then(|o| o.src.as_deref().map(|src| (o, src))) {
        Some((o, src)) if o == text => src.to_owned(),
        Some((_, src)) => apply_in(src, &text.runs, place),
        None => write_new_in(&text.runs, place),
    }
}

/// The lines of a stanza, each but the last ended with the hard break that makes it a verse.
fn verse_lines(text: &Text, old: Option<&Node>) -> Vec<String> {
    let old_text = match old {
        Some(Node::Verse(text)) => Some(text),
        _ => None,
    };
    let written = leaf(text, old_text, Place::Verse("\n"));
    let mut lines: Vec<String> = written.split('\n').map(str::to_owned).collect();
    // One line alone is closed by its own `\`: without it the file would hold a paragraph.
    let inner = lines
        .len()
        .saturating_sub(1)
        .max(usize::from(lines.len() == 1));
    for line in lines.iter_mut().take(inner) {
        line.push('\\');
    }
    lines
}

fn single_line(text: &str) -> String {
    text.replace(['\n', '\r'], " ")
}

// ── Headings ────────────────────────────────────────────────────────────────────────────────────

fn heading_lines(level: u8, text: &Text, old: Option<&Node>) -> Vec<String> {
    let (style, old_text) = match old {
        Some(Node::Heading { style, text, .. }) => (style.0.clone(), Some(text)),
        _ => (crate::text::rich::HeadStyle::default(), None),
    };
    let mut content = single_line(&leaf(text, old_text, Place::Line));
    if closes_heading(&content) {
        content.insert(content.len() - 1, '\\');
    }
    let hashes = "#".repeat(usize::from(level));
    if content.is_empty() {
        return vec![format!("{}{hashes}", style.indent)];
    }
    let gap = if style.gap.is_empty() {
        " "
    } else {
        &style.gap
    };
    vec![format!(
        "{}{hashes}{gap}{content}{}",
        style.indent, style.trail
    )]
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

/// How a list is written: as the file had it, with another marker when it is the one of the list
/// straight `above` it, which would take its items for its own.
fn list_style(list: &List, old: Option<&List>, above: Option<char>) -> ListStyle {
    let mut style = own_style(list, old);
    if above == Some(style.marker) {
        style.marker = match style.marker {
            '-' => '*',
            '.' => ')',
            ')' => '.',
            _ => '-',
        };
    }
    style
}

fn own_style(list: &List, old: Option<&List>) -> ListStyle {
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
        under: false,
    };
    match old {
        // The asterisk a line took for being alone is not the one of a longer list.
        Some(o) if stood_alone(o) && list.items.len() > 1 => canonical,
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

/// Whether the list is one line that a hyphen would make dialogue, with the asterisk [`exactly`] gives it.
fn stood_alone(list: &List) -> bool {
    let [item] = &list.items[..] else {
        return false;
    };
    let rest = item.style.0.raw.strip_prefix('*');
    rest.is_some_and(|rest| fixed_is_prose(&format!("-{rest}")))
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

fn list_lines(list: &List, style: &ListStyle, old: Option<&Node>) -> Vec<String> {
    let before: &[Item] = old_list(old).map_or(&[], |o| &o.items);
    let pairs = align(before, &list.items);
    let mut out = Vec::new();
    for (index, item) in list.items.iter().enumerate() {
        if index > 0 && style.loose {
            out.push(String::new());
        }
        let prefix = item_prefix(list, style, index);
        let counterpart = pairs[index].map(|k| &before[k]);
        out.extend(item_lines(item, counterpart, &prefix));
    }
    out
}

fn task_box(item: &Item, old: Option<&Item>) -> Option<String> {
    let checked = item.checked?;
    let kept = old
        .filter(|o| o.checked == Some(checked))
        .map(|o| o.style.0.task.clone())
        .filter(|task| !task.is_empty());
    Some(kept.unwrap_or_else(|| if checked { "[x] " } else { "[ ] " }.to_owned()))
}

fn item_lines(item: &Item, old: Option<&Item>, prefix: &str) -> Vec<String> {
    if let Some(o) = old.filter(|o| *o == item && o.style.0.prefix == prefix) {
        return o.style.0.raw.split('\n').map(str::to_owned).collect();
    }
    let mut body = blocks_lines(
        &item.content,
        old.map(|o| o.content.as_slice()),
        old.is_some_and(|o| o.style.0.spread),
    );
    if body.is_empty() {
        body.push(String::new());
    }
    open_item(&mut body, task_box(item, old));
    let pad = " ".repeat(prefix.len());
    let mut lines = vec![
        format!("{prefix}{}", body[0])
            .trim_end_matches(BLANKS)
            .to_owned(),
    ];
    lines.extend(body[1..].iter().map(|line| {
        if line.is_empty() {
            String::new()
        } else {
            format!("{pad}{line}")
        }
    }));
    lines
}

/// Makes the first line of an item read as what it is, with its box or without one.
fn open_item(body: &mut Vec<String>, task: Option<String>) {
    match task {
        Some(task) => body[0] = format!("{task}{}", body[0]),
        // Words that look like the box of a task, or like a line across the page with the hyphen before them, are words.
        None if opens_task(&body[0]) || is_thematic(&format!("-{}", body[0])) => {
            body[0].insert(0, '\\');
        }
        // What follows an empty first line goes straight under the marker: past a blank line it is outside the item.
        None if body.len() > 1 && body[0].is_empty() && body[1].is_empty() => {
            body.remove(1);
        }
        None => {}
    }
}

/// Whether a block written as `lines` may stand right under what is `above` it in its item: a list that is not read
/// as more of it, or whose first item is still to say something.
fn goes_straight_under(node: &Node, above: &[String], lines: &[String]) -> bool {
    let Node::List(list) = node else {
        return false;
    };
    let interrupts = |(above, row): (&String, &String)| may_interrupt(above, row);
    list.items.first().is_none_or(is_hollow)
        || above.last().zip(lines.first()).is_some_and(interrupts)
}

/// The lines of blocks that follow one another inside an item or a quote: a blank line between two,
/// except before a list that may stand right under what is above it, in an item that holds no blank line or where
/// the file had it so.
fn blocks_lines(nodes: &[Node], old: Option<&[Node]>, spread: bool) -> Vec<String> {
    let mut out = Vec::new();
    let mut above = None;
    for (index, node) in nodes.iter().enumerate() {
        let counterpart = old
            .and_then(|nodes| nodes.get(index))
            .filter(|o| discriminant(*o) == discriminant(node));
        let lines = if let Node::List(list) = node {
            let style = list_style(list, old_list(counterpart), above);
            above = Some(style.marker);
            list_lines(list, &style, counterpart)
        } else {
            above = None;
            lines_of(node, counterpart)
        };
        // A list that stood under the line above it stays there, whatever blank lines the rest of the item holds.
        let close = !spread || old_list(counterpart).is_some_and(|list| list.style.0.under);
        if index > 0 && !(close && goes_straight_under(node, &out, &lines)) {
            out.push(String::new());
        }
        out.extend(lines);
    }
    out
}

// ── Quotes ──────────────────────────────────────────────────────────────────────────────────────

fn quote_lines((notice, content): (Option<&str>, &[Node]), old: Option<&Node>) -> Vec<String> {
    let (style, before) = match old {
        Some(Node::Quote { content, style, .. }) => (style.0.clone(), Some(content.as_slice())),
        _ => (
            QuoteStyle {
                indent: 0,
                space: true,
                spaced: false,
            },
            None,
        ),
    };
    let mut inner = blocks_lines(content, before, style.spaced);
    if inner.is_empty() {
        inner.push(String::new());
    }
    match notice {
        Some(kind) => inner.insert(0, format!("[!{kind}]")),
        // Words that look like the line of a notice are words here.
        None if notice_of(&inner[0]).is_some() => inner[0].insert(0, '\\'),
        None => {}
    }
    let lead = " ".repeat(style.indent);
    let space = if style.space { " " } else { "" };
    inner
        .into_iter()
        .map(|line| {
            if line.is_empty() {
                format!("{lead}>")
            } else {
                format!("{lead}>{space}{line}")
            }
        })
        .collect()
}

// ── Blocks that fold ────────────────────────────────────────────────────────────────────────────

fn details_lines((summary, content): (&Text, &[Node]), old: Option<&Node>) -> Vec<String> {
    let words = |text: &Text| -> String { text.runs.iter().map(|run| run.text.as_str()).collect() };
    let title = single_line(&words(summary));
    let (style, before) = match old {
        Some(Node::Details {
            summary: was,
            content,
            style,
        }) => (
            with_summary(&style.0, &title, words(was) == title),
            Some(content.as_slice()),
        ),
        _ => (
            DetailsStyle {
                opening: vec!["<details>".to_owned(), summary_line(&title)],
                closing: "</details>".to_owned(),
                gaps: (true, true),
            },
            None,
        ),
    };
    let inner = blocks_lines(content, before, true);
    let mut out = style.opening;
    if style.gaps.0 || inner.is_empty() {
        out.push(String::new());
    }
    let some = !inner.is_empty();
    out.extend(inner);
    if style.gaps.1 && some {
        out.push(String::new());
    }
    out.push(style.closing);
    out
}

fn summary_line(title: &str) -> String {
    format!("<summary>{}</summary>", summary_source(title))
}

/// The lines the file opened the block with, with the new summary in the place of the old one.
fn with_summary(style: &DetailsStyle, title: &str, same: bool) -> DetailsStyle {
    let mut style = style.clone();
    if !same && let Some(last) = style.opening.last_mut() {
        let head = last.find("<summary>").map_or("", |at| &last[..at]);
        *last = format!("{head}{}", summary_line(title));
    }
    style
}

// ── Tables ──────────────────────────────────────────────────────────────────────────────────────

/// A cell's source: one line, with every bar escaped.
fn cell_source(text: &Text, old: Option<&Text>) -> String {
    single_line(&leaf(text, old, Place::Line)).replace('|', "\\|")
}

fn old_table(old: Option<&Node>) -> Option<&Table> {
    match old {
        Some(Node::Table(table)) => Some(table),
        _ => None,
    }
}

fn table_lines(table: &Table, old: Option<&Node>) -> Vec<String> {
    let old = old_table(old);
    let (lead, trail) = old.map_or((true, true), |o| (o.style.0.lead, o.style.0.trail));
    let mut out = vec![row_line(
        &table.header,
        old.map(|o| (o.header.as_slice(), 0, o)),
        (lead, trail),
    )];
    out.push(delimiter_line(table, old, (lead, trail)));
    let before: &[Vec<Text>] = old.map_or(&[], |o| &o.rows);
    let pairs = align(before, &table.rows);
    for (index, row) in table.rows.iter().enumerate() {
        let counterpart = match (old, pairs[index]) {
            (Some(o), Some(k)) => Some((o.rows[k].as_slice(), k + 1, o)),
            _ => None,
        };
        out.push(row_line(row, counterpart, (lead, trail)));
    }
    out
}

/// One row: the file's own line with only the changed cells spliced when the row has a counterpart of
/// the same width, and the canonical `| a | b |` otherwise.
fn row_line(
    cells: &[Text],
    old: Option<(&[Text], usize, &Table)>,
    (lead, trail): (bool, bool),
) -> String {
    if let Some((before, at, table)) = old
        && before.len() == cells.len()
        && let Some(source) = table.style.0.rows.get(at)
    {
        let mut line = source.raw.clone();
        for k in (0..cells.len()).rev().filter(|&k| cells[k] != before[k]) {
            line.replace_range(
                source.cells[k].clone(),
                &cell_source(&cells[k], Some(&before[k])),
            );
        }
        return line;
    }
    let texts: Vec<String> = cells.iter().map(|cell| cell_source(cell, None)).collect();
    framed(&texts.join(" | "), (lead, trail))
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
        .map(|line| {
            line.trim_start_matches(BLANKS)
                .chars()
                .take_while(|c| *c == ch)
                .count()
        })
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
    use crate::text::inline::Run;
    use crate::text::rich::{Node, parse};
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
    fn a_bar_in_a_cell_is_a_bar_in_code_and_in_a_link_too() -> Result<(), String> {
        let source = "| `a\\|b` | [c\\|d](https://faro.test/\\|) |\n| --- | --- |\n| e | f |\n";
        let code = |text: &str| Run {
            code: true,
            ..Run::plain(text)
        };
        let doc = Document::parse(source.to_owned());
        let Some(RichNode::Table(table)) = doc.rich_of(&doc.blocks()[0]) else {
            return Err("no table".to_owned());
        };
        assert_eq!(table.header[0].runs, [code("a|b")]);
        assert_eq!(table.header[1].runs[0].text, "c|d");
        assert_eq!(
            table.header[1].runs[0].link.as_deref(),
            Some("https://faro.test/|")
        );
        let wrote = compose_with(source, |node| {
            if let RichNode::Table(table) = node {
                table.header[0].runs = vec![code("a|b|c")];
                table.rows[0][1].runs = vec![Run::plain("g | "), code("|"), Run::plain(" \\|")];
            }
        })?;
        assert_eq!(
            wrote,
            source
                .replace("a\\|b", "a\\|b\\|c")
                .replace("| f |", "| g \\| `\\|` \\\\\\| |")
        );
        Ok(())
    }

    #[test]
    fn code_a_cell_cannot_hold_keeps_its_words_and_the_table() -> Result<(), String> {
        let wrote = compose_with("| a | b |\n| --- | --- |\n", |node| {
            if let RichNode::Table(table) = node {
                table.header[1].runs = vec![Run {
                    code: true,
                    ..Run::plain("c\\|d")
                }];
            }
        })?;
        assert_eq!(wrote, "| a | c\\\\\\|d |\n| --- | --- |\n");
        Ok(())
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

    /// The blank line that parts the paragraph after a nested list says nothing about the line above the list.
    #[test]
    fn a_nested_list_stays_right_under_its_item_when_a_word_of_it_changes() {
        for source in [
            "- uno\n  - dos\n\n  tres\n",
            "- uno\n\n  tres\n  - dos\n",
            "> uno\n> - dos\n>\n> tres\n",
        ] {
            for word in ["uno", "dos", "tres"] {
                let changed = compose_with(source, |node| change_word(node, word));
                let expected = source.replace(word, &format!("{word}x"));
                assert_eq!(changed, Ok(expected), "{source:?} {word}");
            }
        }
    }

    /// Adds a letter to the paragraph that says `word`, however deep.
    fn change_word(node: &mut RichNode, word: &str) {
        match node {
            RichNode::Paragraph(text) if text.runs[0].text == word => text.runs[0].text.push('x'),
            RichNode::Quote { content, .. } => {
                content.iter_mut().for_each(|node| change_word(node, word));
            }
            RichNode::List(list) => {
                let inside = list.items.iter_mut().flat_map(|item| &mut item.content);
                inside.for_each(|node| change_word(node, word));
            }
            _ => {}
        }
    }

    #[test]
    fn code_with_tabs_is_edited_as_any_other_wherever_it_stands() {
        for source in [
            "```\n\tuno\n\n\t\tdos\n```\n",
            "- uno\n\n  ```\n  \tuno\n\n  \t\tdos\n  ```\n- dos\n",
            "<details>\n<summary>Más</summary>\n\n```\n\tuno\n\n\t\tdos\n```\n\n</details>\n",
        ] {
            assert_eq!(kinds(source), [BlockKind::Rich], "{source:?}");
            assert_eq!(compose_with(source, |_| {}), Ok(source.to_owned()));
            let wrote = compose_with(source, |node| code_of(node).push_str("\n\ttres"));
            let more = source.replace("dos\n  ```", "dos\n  \ttres\n  ```");
            let more = more.replace("dos\n```", "dos\n\ttres\n```");
            assert_eq!(wrote, Ok(more), "{source:?}");
        }
    }

    /// The code of a block, however deep.
    fn code_of(node: &mut RichNode) -> &mut String {
        match node {
            RichNode::Code { text, .. } => text,
            RichNode::Details { content, .. } => code_of(&mut content[0]),
            RichNode::List(list) => code_of(&mut list.items[0].content[1]),
            _ => unreachable!("a block with code"),
        }
    }

    /// A tab where the item's own indentation is stands for more columns than it can give up.
    #[test]
    fn a_tab_in_the_indentation_of_an_item_stays_as_the_file_wrote_it() {
        for source in [
            "- uno\n\tdos\n",
            "- uno\n\n \tdos\n",
            "- uno\n\n\t```\n\tdos\n\t```\n",
        ] {
            assert!(!kinds(source).contains(&BlockKind::Rich), "{source:?}");
            assert_eq!(compose_with(source, |_| {}), Ok(source.to_owned()));
        }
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
            let bare = crate::text::rich::without_source(&node);
            let written = super::write(&bare, None, "\n", false);
            assert_eq!(parse(&written), Some(node));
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
            "\u{a0}\u{a0}~~~",
            "\u{2003}~~~\nuno\n~~~",
            "> \u{a0}\u{a0}~~~\n> uno",
            "~~~\nuno\n\u{a0}~~~\ndos\n~~~",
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

    /// Only a space or a tab is blank before a mark of Markdown: after any other space the mark is one of the words.
    #[test]
    fn a_mark_after_a_space_that_is_not_a_blank_is_text() {
        let doc = Document::parse("Antes.\n".to_owned());
        for space in ["\u{a0}", "\u{a0}\u{a0}", "\u{2003}"] {
            for mark in [
                "~~~",
                "- uno",
                "# uno",
                "> uno",
                "1. uno",
                "* * *",
                "<br>",
                "[^1]: uno",
            ] {
                let words = format!("{space}{mark}");
                assert_eq!(kinds(&words), [BlockKind::Paragraph], "{words:?}");
                let edit = Edit::Paragraph {
                    id: "new".to_owned(),
                    runs: typed(&words),
                };
                let saved = doc.compose(&[edit]).map(|next| {
                    let read = Document::parse(next.source().to_owned());
                    read.runs_of(&read.blocks()[0])
                });
                assert_eq!(saved, Ok(typed(&words)));
            }
        }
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

    const NOTICE: &str =
        "Antes.\n\n> [!WARNING]\n> La lonja *cierra*.\n>\n> Los lunes.\n\nDespués.\n";
    const DETAILS: &str = "Antes.\n\n<details open>\n<summary>La regata &amp; el faro</summary>\n\nSe corre el martes.\n\n* uno\n* dos\n\n</details>\n\nDespués.\n";

    #[test]
    fn a_notice_and_a_folding_block_are_modelled_and_keep_every_byte() {
        for source in [NOTICE, DETAILS] {
            assert_eq!(
                kinds(source),
                [BlockKind::Paragraph, BlockKind::Rich, BlockKind::Paragraph]
            );
            assert_eq!(compose_with(source, |_| {}), Ok(source.to_owned()));
        }
        let tight = "<details><summary>Uno</summary>\nDentro.\n</details>\n";
        assert_eq!(kinds(tight), [BlockKind::Rich]);
        assert_eq!(compose_with(tight, |_| {}), Ok(tight.to_owned()));
    }

    #[test]
    fn editing_inside_them_changes_only_what_was_edited() {
        let noted = compose_with(NOTICE, |node| {
            if let RichNode::Quote { content, .. } = node
                && let Some(Node::Paragraph(text)) = content.last_mut()
            {
                text.runs = typed("Los martes.");
            }
        });
        assert_eq!(noted, Ok(NOTICE.replace("Los lunes.", "Los martes.")));
        let renamed = compose_with(DETAILS, |node| {
            if let RichNode::Details { summary, .. } = node {
                summary.runs = typed("Regata <mayor>");
            }
        });
        assert_eq!(
            renamed,
            Ok(DETAILS.replace("La regata &amp; el faro", "Regata &lt;mayor&gt;"))
        );
        let inside = compose_with(DETAILS, |node| {
            if let RichNode::Details { content, .. } = node
                && let Some(Node::Paragraph(text)) = content.first_mut()
            {
                text.runs = typed("Se corre el jueves.");
            }
        });
        assert_eq!(inside, Ok(DETAILS.replace("el martes", "el jueves")));
    }

    #[test]
    fn a_quote_becomes_a_notice_and_back_and_words_never_do() {
        let source = "> La lonja.\n";
        let marked = compose_with(source, |node| {
            if let RichNode::Quote { notice, .. } = node {
                *notice = Some("NOTE".to_owned());
            }
        });
        assert_eq!(marked, Ok("> [!NOTE]\n> La lonja.\n".to_owned()));
        let plain = compose_with("> [!NOTE]\n> La lonja.\n", |node| {
            if let RichNode::Quote { notice, .. } = node {
                *notice = None;
            }
        });
        assert_eq!(plain, Ok(source.to_owned()));
        let words = compose_with(source, |node| {
            if let RichNode::Quote { content, .. } = node
                && let Some(Node::Paragraph(text)) = content.first_mut()
            {
                text.runs = typed("[!NOTE]");
            }
        });
        let read = Document::parse(words.unwrap_or_default());
        assert!(matches!(
            read.rich_of(&read.blocks()[0]),
            Some(RichNode::Quote { notice: None, .. })
        ));
    }

    #[test]
    fn new_ones_are_written_as_other_tools_read_them() {
        let doc = Document::parse("Antes.\n".to_owned());
        let first = doc.unchanged_edit(&doc.blocks()[0]);
        let paragraph = |words: &str| Node::Paragraph(crate::RichText::new(typed(words)));
        let new = |node| Edit::Rich {
            id: "new-1".to_owned(),
            node,
        };
        let details = new(RichNode::Details {
            summary: crate::RichText::new(typed("Título del desplegable")),
            content: vec![paragraph("Lo que se oculta.")],
            style: Default::default(),
        });
        let write = |block: Edit| {
            doc.compose(&[first.clone(), block])
                .map(|wrote| wrote.source().to_owned())
                .unwrap_or_default()
        };
        assert_eq!(
            write(details),
            "Antes.\n\n<details>\n<summary>Título del desplegable</summary>\n\nLo que se oculta.\n\n</details>\n"
        );
        let empty = new(RichNode::Details {
            summary: crate::RichText::new(Vec::new()),
            content: Vec::new(),
            style: Default::default(),
        });
        assert_eq!(
            kinds(&write(empty)),
            [BlockKind::Paragraph, BlockKind::Rich]
        );
        let notice = new(RichNode::Quote {
            notice: Some("NOTE".to_owned()),
            content: vec![paragraph("La lonja.")],
            style: Default::default(),
        });
        assert_eq!(write(notice), "Antes.\n\n> [!NOTE]\n> La lonja.\n");
    }

    #[test]
    fn a_folding_block_deep_in_the_lists_of_another_is_its_own() {
        let source = "<details>\n<summary>Uno</summary>\n\n- a\n  - b\n\n    <details>\n    <summary>Dos</summary>\n\n    ```\n    </details>\n    ```\n\n    </details>\n\n</details>\n";
        assert_eq!(kinds(source), [BlockKind::Rich]);
        assert_eq!(compose_with(source, |_| {}), Ok(source.to_owned()));
        let renamed = compose_with(source, |node| {
            if let RichNode::Details { summary, .. } = node {
                summary.runs = typed("Tres");
            }
        });
        assert_eq!(renamed, Ok(source.replace("Uno", "Tres")));
    }

    #[test]
    fn a_folding_block_of_another_shape_stays_as_the_file_wrote_it() {
        let fixed = BlockKind::Fixed { rule: false };
        for source in [
            "<details>\nSin resumen.\n</details>\n",
            "<details>\n<summary>Con <b>marcas</b></summary>\n</details>\n",
            "<details class=\"a\">\n<summary>Uno</summary>\n</details>\n",
        ] {
            assert!(kinds(source).contains(&fixed), "{source}");
            assert_eq!(compose_with(source, |_| {}), Ok(source.to_owned()));
        }
        let unclosed = "<details>\n<summary>Uno</summary>\n\nTexto suelto.\n";
        assert_eq!(kinds(unclosed), [fixed, BlockKind::Paragraph]);
    }
}
