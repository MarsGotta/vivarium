//! What of a body is not for who reads: every HTML comment, however many blocks it runs across and
//! to the end of the text when it is never closed, and, after an «only me» mark, the whole block that
//! follows it and every line under the mark up to a blank one. A `<!--` written as code is text.

use std::ops::Range;

use crate::base::lines::{
    BLANKS, fence_closes, fence_open, indent, is_blank, is_table_row, is_thematic, starts_block,
};
use crate::text::block_mark::BlockMark;
use crate::text::rich::{CLOSES_DETAILS, heads_table, lazy, opens_details, rows_taken};

const OPEN: &str = "<!--";
const CLOSE: &str = "-->";

/// What a line stands in.
enum Holder {
    Quote,
    /// An item of a list, whose words start at this column.
    Item(usize),
}

/// One line as what it stands in leaves it.
struct Row<'a> {
    /// What it stands in, from the outside in.
    holders: Vec<Holder>,
    /// Its words.
    content: &'a str,
}

impl<'a> Row<'a> {
    fn read(line: &'a str) -> Self {
        let mut rest = without_ending(line);
        let mut holders = Vec::new();
        loop {
            let words = rest.trim_start_matches(BLANKS);
            if let Some(quoted) = unquoted(words) {
                holders.push(Holder::Quote);
                rest = quoted;
                continue;
            }
            let content = after_list_marker(words);
            holders.push(Holder::Item(rest.len() - content.len()));
            if content.len() == words.len() {
                return Self { holders, content };
            }
            rest = content;
        }
    }

    /// `line` without what this one stands in, or nothing when it stands outside.
    fn holds<'b>(&self, line: &'b str) -> Option<&'b str> {
        let line = without_ending(line);
        self.holders.iter().try_fold(line, |rest, holder| {
            let words = rest.trim_start_matches(BLANKS);
            match holder {
                Holder::Quote => unquoted(words),
                Holder::Item(column) => {
                    (words.is_empty() || indent(rest) >= *column).then(|| {
                        // A tab reaches the column on its own.
                        let past = (rest.len() - words.len()).min(*column);
                        if rest[..past].contains('\t') {
                            words
                        } else {
                            &rest[past..]
                        }
                    })
                }
            }
        })
    }
}

fn without_ending(line: &str) -> &str {
    line.trim_end_matches(['\r', '\n'])
}

/// What follows the `>` a line opens with, and the one space after it.
fn unquoted(words: &str) -> Option<&str> {
    let quoted = words.strip_prefix('>')?;
    Some(quoted.strip_prefix(' ').unwrap_or(quoted))
}

fn after_list_marker(text: &str) -> &str {
    if is_thematic(text) {
        return text;
    }
    marked_item(text).map_or(text, |rest| rest.trim_start_matches(BLANKS))
}

/// What follows the list marker and the space a line opens with.
fn marked_item(text: &str) -> Option<&str> {
    let digits = text.len() - text.trim_start_matches(|c: char| c.is_ascii_digit()).len();
    let marker = if digits > 0 {
        text[digits..].strip_prefix(['.', ')'])
    } else {
        text.strip_prefix(['-', '*', '+'])
    };
    marker.and_then(|rest| rest.strip_prefix(' '))
}

/// The parts of `body` that never go out, in the order they start; two of them may overlap.
pub(crate) fn hidden(body: &str) -> Vec<Range<usize>> {
    let mut ranges = read(body, private_end);
    // What 0.4.0 kept back stays back, whatever it stood in. It stopped at the first blank line, so it saw
    // the comments that open between there and the end of a longer block.
    ranges.extend(read(body, |body, mark, _| published_end(body, mark)));
    spare_closing_tags(body, ranges)
}

/// Whether the lines a mark keeps back run over the byte `at` of `body`, a comment's own bytes apart.
pub(crate) fn under_mark(body: &str, at: usize) -> bool {
    hidden(body)
        .iter()
        .any(|range| range.contains(&at) && !body[range.start..].starts_with(OPEN))
}

/// Whether something written at a byte of `body` would stand inside a comment, whose end it could then be. A
/// comment never closed runs on past the last byte. Only comments count here, not what a mark keeps back.
pub(crate) fn inside_comments(body: &str) -> impl Fn(usize) -> bool + '_ {
    let comments = read(body, |_, _, _| None);
    move |at| {
        let before = comments.partition_point(|comment| comment.start < at);
        comments[..before].last().is_some_and(|comment| {
            at < comment.end || !body[comment.start + OPEN.len()..comment.end].ends_with(CLOSE)
        })
    }
}

/// `ranges` in order, without the closing line of a fold whose opening goes out: a tag is no words of
/// the author's, and without it the copy keeps a fold that nothing closes.
fn spare_closing_tags(body: &str, mut ranges: Vec<Range<usize>>) -> Vec<Range<usize>> {
    let mut shown = Vec::new();
    let mut at = 0;
    for line in body.split_inclusive('\n') {
        let span = at..at + line.len();
        at = span.end;
        let words = Row::read(line).content;
        if opens_details(words) {
            shown.push(!ranges.iter().any(|range| range.contains(&span.start)));
        } else if words.trim_end_matches(BLANKS) == CLOSES_DETAILS && shown.pop() == Some(true) {
            ranges = without(body, ranges, &span);
        }
    }
    ranges.sort_by_key(|range| range.start);
    ranges
}

/// `ranges` with `line` cut out of those a mark adds; a comment keeps all of its own.
fn without(body: &str, ranges: Vec<Range<usize>>, line: &Range<usize>) -> Vec<Range<usize>> {
    ranges
        .into_iter()
        .flat_map(|range| {
            let cut = !body[range.start..].starts_with(OPEN);
            let above = range.start..range.end.min(if cut { line.start } else { range.end });
            let below = range.start.max(line.end)..if cut { range.end } else { range.start };
            [above, below]
        })
        .filter(|range| !range.is_empty())
        .collect()
}

/// Each comment of `body`, with what `kept` adds to the one that is a mark.
fn read(body: &str, kept: fn(&str, Range<usize>, bool) -> Option<usize>) -> Vec<Range<usize>> {
    let mut ranges = Vec::new();
    let mut folds = 0_usize;
    let mut at = 0;
    while at < body.len() {
        let starts_line = at == 0 || body.as_bytes()[at - 1] == b'\n';
        if starts_line {
            folds = folds_after(folds, &body[at..]);
        }
        if let Some(end) = starts_line.then(|| fenced_end(body, at)).flatten() {
            at = end;
        } else if body[at..].starts_with(OPEN) {
            let end = comment_end(body, at);
            let kept_to = kept(body, at..end, folds > 0).unwrap_or(end);
            ranges.extend(marked(at..end, kept_to));
            ranges.extend(run_over(body, at..end, folds > 0, kept));
            at = kept_to;
        } else {
            let end = at + step(&body[at..]);
            ranges.extend(run_over(body, at..end, folds > 0, kept));
            at = end;
        }
    }
    ranges
}

/// What the marks on a line of their own keep back though `stretch`, a comment or a code span left open
/// above them, runs over their lines. The reading goes on as it would without them.
fn run_over(
    body: &str,
    stretch: Range<usize>,
    folded: bool,
    kept: fn(&str, Range<usize>, bool) -> Option<usize>,
) -> impl Iterator<Item = Range<usize>> {
    let lines = body[stretch.clone()].match_indices('\n');
    let marks = lines.filter_map(move |(found, _)| {
        let line = stretch.start + found + 1;
        let start = line + body[line..].split('\n').next()?.find(OPEN)?;
        let mark = start..comment_end(body, start);
        kept(body, mark.clone(), folded).map(|kept_to| marked(mark, kept_to))
    });
    marks.flatten()
}

/// A comment, and apart from it what it keeps back when it is a mark.
fn marked(comment: Range<usize>, kept_to: usize) -> impl Iterator<Item = Range<usize>> {
    let kept = comment.end..kept_to;
    [comment, kept]
        .into_iter()
        .filter(|range| !range.is_empty())
}

/// How many blocks that fold are open once the first line of `rest` is read, with `open` above it.
fn folds_after(open: usize, rest: &str) -> usize {
    let words = Row::read(rest.split('\n').next().unwrap_or_default()).content;
    if opens_details(words) {
        open + 1
    } else if words.trim_end_matches(BLANKS) == CLOSES_DETAILS {
        open.saturating_sub(1)
    } else {
        open
    }
}

fn comment_end(body: &str, at: usize) -> usize {
    body[at + OPEN.len()..]
        .find(CLOSE)
        .map_or(body.len(), |found| at + OPEN.len() + found + CLOSE.len())
}

/// How far to go over what opens no comment: a whole code span, an escaped tick or one character.
fn step(rest: &str) -> usize {
    if rest.starts_with("\\`") {
        return 2;
    }
    let ticks = rest.len() - rest.trim_start_matches('`').len();
    if ticks == 0 {
        return rest.chars().next().map_or(1, char::len_utf8);
    }
    code_span_end(rest, ticks).unwrap_or(ticks)
}

/// Where the code span that opens with `ticks` ticks ends, when it closes in the same paragraph.
fn code_span_end(rest: &str, ticks: usize) -> Option<usize> {
    let mut at = ticks;
    let mut blank = false;
    while at < rest.len() {
        let tail = &rest[at..];
        let run = tail.len() - tail.trim_start_matches('`').len();
        if run == ticks {
            return Some(at + run);
        }
        if let Some(after) = tail.strip_prefix('\n') {
            let next = after.split('\n').next().unwrap_or_default();
            blank = Row::read(next).content.is_empty();
        }
        if blank {
            return None;
        }
        at += run.max(tail.chars().next().map_or(1, char::len_utf8));
    }
    None
}

/// Where the fenced code that opens on the line at `at` ends, when one does: at its closing fence,
/// or where the list or quote it is in ends.
fn fenced_end(body: &str, at: usize) -> Option<usize> {
    let mut lines = body[at..].split_inclusive('\n');
    let opening = lines.next()?;
    let first = Row::read(opening);
    let fence = fence_open(first.content)?;
    let mut end = at + opening.len();
    for line in lines {
        let Some(row) = first.holds(line) else {
            break;
        };
        end += line.len();
        if fence_closes(row, fence) {
            break;
        }
    }
    Some(end)
}

/// When the comment is an «only me» mark on a line of its own, where what it speaks of ends: the next
/// block in the same container, and at least every line under the mark up to a blank one. `folded` says
/// whether that is inside a block that folds.
fn private_end(body: &str, comment: Range<usize>, folded: bool) -> Option<usize> {
    if BlockMark::read(&body[comment.clone()]) != Some(BlockMark::OnlyMe) {
        return None;
    }
    let line = body[..comment.start]
        .rfind('\n')
        .map_or(0, |found| found + 1);
    let mark = Row::read(&body[line..comment.end]);
    let after = &body[comment.end..];
    let mut lines = after.split_inclusive('\n');
    if !mark.content.trim_start().starts_with(OPEN) || !lines.next()?.trim().is_empty() {
        return None;
    }
    let mut rows = vec![mark.content];
    let mut lines = lines.peekable();
    while let Some(line) = lines.next() {
        let held = mark.holds(line);
        rows.push(held.unwrap_or_else(|| without_ending(line)));
        let below = lines.peek().map_or("", |under| without_ending(under));
        if held.is_none() && !goes_on(&rows, below) {
            rows.pop();
            break;
        }
    }
    let gap = rows[1..].iter().take_while(|row| is_blank(row)).count();
    let inside = folded || !matches!(mark.holders[..], [Holder::Item(0)]);
    // A line glued under the block reads as one of its own, and is no less under the mark.
    let unbroken = rows[1..].iter().take_while(|row| !is_blank(row)).count();
    let taken = (gap + rows_taken(&rows[1 + gap..], usize::from(inside))).max(unbroken);
    let hidden: usize = after
        .split_inclusive('\n')
        .take(1 + taken)
        .map(str::len)
        .sum();
    Some(comment.end + hidden)
}

/// Whether the last of `rows`, which nothing holds, is one more line of the paragraph above it. The head of
/// a table is not: cut from it, its rows would go out as words. A row that only looks like the one under
/// a head is, since no head above it is held by the same container.
fn goes_on(rows: &[&str], below: &str) -> bool {
    let [.., above, row] = rows else {
        return false;
    };
    !heads_table(row, below)
        && (lazy(rows, rows.len() - 1)
            || (is_table_row(row) && !is_blank(above) && !starts_block(row, false)))
}

/// Where the lines that 0.4.0 kept under an «only me» mark end: those that follow it with no blank line,
/// inside its quotes and not left of its words.
fn published_end(body: &str, comment: Range<usize>) -> Option<usize> {
    if BlockMark::read(&body[comment.clone()]) != Some(BlockMark::OnlyMe) {
        return None;
    }
    let line = body[..comment.start]
        .rfind('\n')
        .map_or(0, |found| found + 1);
    let (quotes, column, mark) = published_row(&body[line..comment.end]);
    let mut lines = body[comment.end..].split_inclusive('\n');
    let tail = lines.next()?;
    if !mark.starts_with(OPEN) || !tail.trim().is_empty() {
        return None;
    }
    let under = lines.take_while(|next| {
        let (within, at, words) = published_row(next);
        !words.is_empty() && within >= quotes && at >= column
    });
    Some(comment.end + tail.len() + under.map(str::len).sum::<usize>())
}

/// A line as 0.4.0 read it: how many quotes it opens with, the column of its words past them and past one
/// list marker, and the words. Any space was blank to it, a hard one included.
fn published_row(line: &str) -> (usize, usize, &str) {
    let mut rest = without_ending(line);
    let full = rest.len();
    let mut quotes = 0;
    while let Some(quoted) = unquoted(rest.trim_start()) {
        quotes += 1;
        rest = quoted;
    }
    let words = rest.trim_start();
    let words = marked_item(words).map_or(words, str::trim_start);
    let width = if quotes == 0 { full } else { rest.len() };
    (quotes, width - words.len(), words)
}

/// The lines of `span` without what is hidden, or nothing when none of it touches them. A line left
/// with no words of its own goes with its ending.
pub(crate) fn trimmed(body: &str, span: Range<usize>, hidden: &[Range<usize>]) -> Option<String> {
    let touches = |range: &Range<usize>| range.start < span.end && range.end > span.start;
    if !hidden.iter().any(touches) {
        return None;
    }
    let mut out = String::new();
    let mut start = span.start;
    for line in body[span.clone()].split_inclusive('\n') {
        let whole = start..start + line.len();
        start = whole.end;
        let mut kept = String::new();
        let mut at = whole.start;
        for range in hidden.iter().filter(|range| touches(range)) {
            if range.end <= at || range.start >= whole.end {
                continue;
            }
            kept.push_str(&body[at..range.start.max(at)]);
            at = range.end.min(whole.end);
        }
        let cut = kept.len() + (whole.end - at) < line.len();
        kept.push_str(&body[at..whole.end]);
        if !cut || !matches!(Row::read(&kept).content.trim(), "" | "\\" | "-" | "*") {
            out.push_str(&kept);
        }
    }
    let words = out.trim_end();
    Some(words.strip_suffix('\\').unwrap_or(words).to_owned())
}
