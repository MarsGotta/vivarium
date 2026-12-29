//! What of a body is not for who reads: every HTML comment, however many blocks it runs across and
//! to the end of the text when it is never closed, and what follows an «only me» mark written
//! inside a list, a quote or a block that folds. A `<!--` written as code is text.

use std::ops::Range;

use crate::blocks::{fence_closes, fence_open};
use crate::release::BlockMark;

const OPEN: &str = "<!--";
const CLOSE: &str = "-->";

/// One line as the containers around it leave it.
struct Row<'a> {
    /// How many quotes it is in.
    quotes: usize,
    /// The column its words start at, after quote and list markers.
    column: usize,
    /// Its words.
    content: &'a str,
}

impl<'a> Row<'a> {
    fn read(line: &'a str) -> Self {
        let mut rest = line.trim_end_matches(['\r', '\n']);
        let full = rest.len();
        let mut quotes = 0;
        while let Some(quoted) = rest.trim_start().strip_prefix('>') {
            quotes += 1;
            rest = quoted.strip_prefix(' ').unwrap_or(quoted);
        }
        let inside = rest.len();
        let content = after_list_marker(rest.trim_start());
        Self {
            quotes,
            column: if quotes == 0 { full } else { inside } - content.len(),
            content,
        }
    }

    /// Whether this line is still inside what began on `first`.
    fn inside(&self, first: &Row<'_>) -> bool {
        self.quotes >= first.quotes && self.column >= first.column
    }
}

fn after_list_marker(text: &str) -> &str {
    let digits = text.len() - text.trim_start_matches(|c: char| c.is_ascii_digit()).len();
    let marker = if digits > 0 {
        text[digits..].strip_prefix(['.', ')'])
    } else {
        text.strip_prefix(['-', '*', '+'])
    };
    marker
        .and_then(|rest| rest.strip_prefix(' '))
        .map_or(text, str::trim_start)
}

/// The parts of `body` that never go out, in order.
pub(crate) fn hidden(body: &str) -> Vec<Range<usize>> {
    let mut ranges = Vec::new();
    let mut at = 0;
    while at < body.len() {
        let starts_line = at == 0 || body.as_bytes()[at - 1] == b'\n';
        if let Some(end) = starts_line.then(|| fenced_end(body, at)).flatten() {
            at = end;
        } else if body[at..].starts_with(OPEN) {
            let end = comment_end(body, at);
            let kept_to = private_end(body, at..end).unwrap_or(end);
            ranges.push(at..kept_to);
            at = kept_to;
        } else {
            at += step(&body[at..]);
        }
    }
    ranges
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
        let row = Row::read(line);
        let left = row.quotes < first.quotes || (!row.content.is_empty() && !row.inside(&first));
        if left {
            return Some(end);
        }
        end += line.len();
        if fence_closes(row.content, fence) {
            break;
        }
    }
    Some(end)
}

/// When the comment is an «only me» mark on a line of its own, where the lines it speaks of end:
/// those that follow it in the same container, up to a blank one.
fn private_end(body: &str, comment: Range<usize>) -> Option<usize> {
    if BlockMark::read(&body[comment.clone()]) != Some(BlockMark::OnlyMe) {
        return None;
    }
    let line = body[..comment.start]
        .rfind('\n')
        .map_or(0, |found| found + 1);
    let first = Row::read(&body[line..]);
    let mut lines = body[comment.end..].split_inclusive('\n');
    let tail = lines.next()?;
    if !first.content.starts_with(OPEN) || !tail.trim().is_empty() {
        return None;
    }
    let mut end = comment.end + tail.len();
    for next in lines {
        let row = Row::read(next);
        if row.content.is_empty() || !row.inside(&first) {
            break;
        }
        end += next.len();
    }
    Some(end)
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
