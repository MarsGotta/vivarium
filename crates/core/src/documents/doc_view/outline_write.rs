//! The changes the Escaleta's views make to the outline's text (P19, DocEscaleta): a line's sentence and who tells it,
//! a paragraph added, moved or taken away, the numbers of the references after the work's tree changed, a station's
//! day and the threads the author places. Every change rewrites only the paragraph it is about.

use std::collections::BTreeMap;

use super::edits::paragraph;
use super::outline::thread_heading;
use super::{Day, ViewBlock, ViewWords, lead_narrator};
use crate::base::lines::{BLANKS, indent, is_heading};
use crate::base::offsets::TextOffsets;
use crate::documents::outline::{OutlineNode, outline_links};
use crate::text::document::{BlockKind, Document, Edit, RichReplacement, closing_of};
use crate::text::inline::{Run, parse_runs_in};
use crate::text::inline_write::apply_in;
use crate::text::rich::Node;

/// A day said in the work's words: «11 de octubre de 1986».
#[must_use]
pub fn day_words(words: &ViewWords, day: Day) -> String {
    let month = words
        .months
        .get(usize::from(day.month.saturating_sub(1)))
        .cloned()
        .unwrap_or_default();
    let of = &words.of;
    let year = day
        .year
        .map(|year| format!(" {of} {year}"))
        .unwrap_or_default();
    format!("{} {of} {month}{year}", day.day)
}

/// The document's text with block `index` replaced by `text`; every other byte stays.
fn set_paragraph(source: &str, index: usize, text: &str) -> Option<String> {
    let document = Document::parse(source.to_owned());
    let span = document.blocks().get(index)?.span.clone();
    Some(format!(
        "{}{text}{}",
        &source[..span.start],
        &source[span.end..]
    ))
}

/// The text with `text` as a new block right after block `after`, or at the end. It never comes between a mark and
/// the block that mark speaks of: there it goes above the mark. What a mark ran on to past `text` stays back.
#[must_use]
pub fn insert_block(source: &str, after: Option<usize>, text: &str) -> String {
    let document = Document::parse(source.to_owned());
    let count = document.blocks().len();
    let next = document.marks_from(after.map_or(count, |index| count.min(index + 1)));
    let mut written = with_block_at(&document, next, text);
    if let Some(below) = document.words_from(next)
        && let Some(reach) = document.mark_reach(below)
    {
        // What stood under the new block ends the file as it did.
        let at = written.len() - (source.len() - document.blocks()[below].span.start);
        document.keep_back(&mut written, at, reach);
    }
    written
}

/// The text with `text` as a new block above the block at `next`, or at the end.
fn with_block_at(document: &Document, next: usize, text: &str) -> String {
    let source = document.source();
    let blocks = document.blocks();
    let eol = document.eol();
    let blank = document.blank_line();
    // What follows is set apart from `text` by the blank line that was there, or by a new one: written right under
    // it, the copy that goes out would read the two as one.
    let under = |from: usize| match blocks.get(next) {
        Some(below) => {
            let gap = &source[from..below.span.start];
            let gap = if gap.matches('\n').count() > 1 {
                gap
            } else {
                &blank
            };
            let gap = document.parting(text, gap, document.text_of(below));
            format!("{gap}{}", &source[below.span.start..])
        }
        None => source[from..].to_owned(),
    };
    if let Some(above) = next.checked_sub(1).map(|at| &blocks[at]) {
        let head = &source[..above.span.end];
        let closing = closing_of(head);
        format!("{head}{closing}{blank}{text}{}", under(above.span.end))
    } else if let Some(first) = blocks.first() {
        let head = &source[..first.span.start];
        let gap = document.parting(text, &blank, document.text_of(first));
        format!("{head}{text}{gap}{}", &source[first.span.start..])
    } else {
        let gap = if source.is_empty() || source.ends_with(eol) {
            ""
        } else {
            eol
        };
        format!("{source}{gap}{eol}{text}{eol}")
    }
}

/// The text without block `index` and the blank line that set it apart.
#[must_use]
pub fn remove_block(source: &str, index: usize) -> Option<String> {
    let document = Document::parse(source.to_owned());
    let block = document.blocks().get(index)?;
    let gone = std::slice::from_ref(&block.id);
    document.without_blocks(gone).ok().map(|(left, _)| left)
}

/// The text without the heading `index` and its mark, when nothing is left under it: what is, keeps the heading it
/// was written under.
#[must_use]
pub fn remove_bare_heading(source: &str, index: usize) -> Option<String> {
    let document = Document::parse(source.to_owned());
    let end = section(&document, index)?.end;
    let bare = end == document.blocks().get(index)?.span.end;
    bare.then(|| remove_block(source, index))?
}

/// The text with paragraph `index` taken to right after the block that is `after` now (both counted before the
/// move). Its mark goes with it, so what was kept back stays so.
#[must_use]
pub fn move_block(source: &str, index: usize, after: usize) -> Option<String> {
    let document = Document::parse(source.to_owned());
    let block = paragraph(&document, index).ok()?;
    // After its own mark, or right before it, is where it stands already.
    let stands = document.marks_from(index).saturating_sub(1)..=index;
    if stands.contains(&after) {
        return Some(source.to_owned());
    }
    let (without, moved) = document
        .without_blocks(std::slice::from_ref(&block.id))
        .ok()?;
    let gone = document.blocks().len() - Document::parse(without.clone()).blocks().len();
    let place = if after > index { after - gone } else { after };
    Some(insert_block(&without, Some(place), moved.first()?))
}

/// The text with the two sections that open at the headings `first` and `second` in each other's place: a section runs
/// to the next heading of its level or above. The blank lines between them stay where they are.
#[must_use]
pub fn swap_sections(source: &str, first: usize, second: usize) -> Option<String> {
    let document = Document::parse(source.to_owned());
    let (a, b) = (
        section(&document, first.min(second))?,
        section(&document, first.max(second))?,
    );
    if a.end > b.start {
        return None;
    }
    Some(format!(
        "{}{}{}{}{}",
        &source[..a.start],
        &source[b.clone()],
        &source[a.end..b.start],
        &source[a.clone()],
        &source[b.end..]
    ))
}

/// The bytes of the section whose heading is block `index`, from the marks over it to the end of its last block.
/// Marks waiting at its end are not of it: they speak of what comes next.
fn section(document: &Document, index: usize) -> Option<std::ops::Range<usize>> {
    let level = |at: usize| {
        let block = document.blocks().get(at)?;
        match document.rich_of(block) {
            Some(Node::Heading { level, .. }) => Some(usize::from(level)),
            _ => kept_heading_level(document.text_of(block)),
        }
    };
    let own = level(index)?;
    let next = (index + 1..document.blocks().len())
        .find(|&at| level(at).is_some_and(|next| next <= own))
        .unwrap_or(document.blocks().len());
    let first = document.blocks().get(document.marks_from(index))?;
    let last = document.blocks().get(document.marks_from(next) - 1)?;
    Some(first.span.start..last.span.end)
}

/// The level of a heading the editor keeps as it is, such as `## Ideas ##`: it ends the section above it too.
fn kept_heading_level(block: &str) -> Option<usize> {
    let row = block.trim_start_matches(BLANKS).lines().next()?;
    (indent(block) < 4 && is_heading(row)).then(|| row.len() - row.trim_start_matches('#').len())
}

/// The paragraph or list item of `index` whose bold lead is `lead`, as its runs: a paragraph's source rewritten so
/// that it shows `wanted`.
fn with_runs(
    document: &Document,
    index: usize,
    change: impl Fn(&[Run]) -> Option<Vec<Run>>,
) -> Option<String> {
    let block = document.blocks().get(index)?;
    let text = document.text_of(block);
    let wanted = change(&parse_runs_in(text, document.place()))?;
    let written = apply_in(text, &wanted, document.place());
    set_paragraph(document.source(), index, &written)
}

fn plain(runs: &[Run]) -> String {
    runs.iter().map(|run| run.text.as_str()).collect()
}

/// How many bytes of the shown text the runs' bold lead takes, with the space after it.
fn lead_end(runs: &[Run]) -> usize {
    let bold: usize = runs
        .iter()
        .take_while(|run| run.bold)
        .map(|run| run.text.len())
        .sum();
    let text = plain(runs);
    let rest = &text[bold..];
    bold + rest.len() - rest.trim_start_matches(['.', ':', ' ']).len()
}

/// How many bytes `old` and `new` have in common at their start and, past that, at their end.
fn shared_ends(old: &str, new: &str) -> (usize, usize) {
    let head: usize = old
        .chars()
        .zip(new.chars())
        .take_while(|(a, b)| a == b)
        .map(|(a, _)| a.len_utf8())
        .sum();
    let tail: usize = old[head..]
        .chars()
        .rev()
        .zip(new[head..].chars().rev())
        .take_while(|(a, b)| a == b)
        .map(|(a, _)| a.len_utf8())
        .sum();
    (head, tail)
}

/// For each run, whether it is in a link that loses a letter of `start..end`. A link goes on over the runs that differ
/// only in their styles.
fn broken_links(runs: &[Run], start: usize, end: usize) -> Vec<bool> {
    let mut at = 0;
    runs.chunk_by(|a, b| a.link == b.link)
        .flat_map(|link| {
            let from = at;
            at += link.iter().map(|run| run.text.len()).sum::<usize>();
            let broken = start < end && start < at && from < end;
            std::iter::repeat_n(broken, link.len())
        })
        .collect()
}

/// The runs with the bytes `from..to` of their shown text replaced by `with`: what the two have in common at either
/// end keeps its marks, and what is new takes the marks of the character before it. A link that loses any letter is
/// dropped: a field does not show it, and it would name the root of the old words.
fn splice(runs: &[Run], from: usize, to: usize, with: &str) -> Vec<Run> {
    let text = plain(runs);
    let (head, tail) = shared_ends(&text[from..to], with);
    let (start, end) = (from + head, to - tail);
    let fresh = &with[head..with.len() - tail];
    let mut out = Vec::new();
    let mut at = 0;
    let mut placed = false;
    for (run, broken) in runs.iter().zip(broken_links(runs, start, end)) {
        let span = at..at + run.text.len();
        at = span.end;
        let before = start.clamp(span.start, span.end) - span.start;
        let after = end.clamp(span.start, span.end) - span.start;
        let link = run.link.clone().filter(|_| !broken);
        let mut piece = run.text[..before].to_owned();
        if !placed && start <= span.end && (start > span.start || span.start == 0) {
            // Before a link that opens the paragraph, the new words are not part of it.
            if link.is_some() && start == span.start {
                out.push(Run::plain(fresh));
            } else {
                piece.push_str(fresh);
            }
            placed = true;
        }
        piece.push_str(&run.text[after..]);
        out.push(Run {
            text: piece,
            link,
            ..run.clone()
        });
    }
    if !placed {
        out.push(Run::plain(fresh));
    }
    out
}

/// The text with the paragraph or heading `index` saying `words`, which a field gave without marks: what the two have
/// in common at either end keeps its marks, and what is new is text, never a mark of its own.
#[must_use]
pub fn reword_block(source: &str, index: usize, words: &str) -> Option<String> {
    let document = Document::parse(source.to_owned());
    let said = |runs: &[Run]| splice(runs, 0, plain(runs).len(), words);
    if document.blocks().get(index)?.kind != BlockKind::Rich {
        return with_runs(&document, index, |runs| Some(said(runs)));
    }
    let mut edits: Vec<Edit> = document
        .blocks()
        .iter()
        .map(|block| document.unchanged_edit(block))
        .collect();
    let Some(Edit::Rich {
        node: Node::Heading { text, .. },
        ..
    }) = edits.get_mut(index)
    else {
        return None;
    };
    text.runs = said(&text.runs);
    Some(document.compose(&edits).ok()?.source().to_owned())
}

/// What a line says after its lead replaced by `sentence`; the lead stays.
/// The line is the paragraph `index`, or the item of that list whose lead is `lead`.
#[must_use]
pub fn set_line_body(source: &str, index: usize, lead: &str, sentence: &str) -> Option<String> {
    let document = Document::parse(source.to_owned());
    let block = document.blocks().get(index)?;
    if block.kind == BlockKind::Rich {
        return item_body(&document, index, lead, sentence);
    }
    with_runs(&document, index, |runs| {
        let start = lead_end(runs);
        let text = plain(runs);
        let end = text.len();
        let mut wanted = splice(runs, start, end, sentence);
        if start == text.len() && !sentence.is_empty() && !text.ends_with(' ') {
            wanted = splice(&wanted, start, start, " ");
        }
        Some(wanted)
    })
}

fn item_body(document: &Document, index: usize, lead: &str, sentence: &str) -> Option<String> {
    let block = document.blocks().get(index)?;
    let lines = document.rich_lines_of(block)?;
    let (line, text) = lines
        .iter()
        .enumerate()
        .find(|(_, text)| text.starts_with(lead.trim_end_matches('.')))?;
    let after = text[lead.trim_end_matches('.').len()..].len()
        - text[lead.trim_end_matches('.').len()..]
            .trim_start_matches(['.', ':', ' '])
            .len();
    let start = lead.trim_end_matches('.').len() + after;
    let end = text.len();
    let units = TextOffsets::new(text);
    let replacement = RichReplacement {
        block_id: block.id.clone(),
        line,
        start: units.units_at(start),
        end: units.units_at(end),
        with: sentence.to_owned(),
    };
    let next = document.replace_in_rich(&[replacement]).ok()?;
    Some(next.source().to_owned())
}

/// The lead of the paragraph `index` saying who tells it: «**8 (I) (Nora).**». The name it had is replaced.
#[must_use]
pub fn set_line_narrator(source: &str, index: usize, name: &str) -> Option<String> {
    let document = Document::parse(source.to_owned());
    with_runs(&document, index, |runs| {
        let text = plain(runs);
        let bold: usize = runs
            .iter()
            .take_while(|run| run.bold)
            .map(|run| run.text.len())
            .sum();
        let lead = text[..bold].trim_end_matches(['.', ':', ' ']);
        if lead.is_empty() {
            return None;
        }
        Some(match lead_narrator(lead) {
            Some(known) => {
                let from = lead.len() - known.len() - 1;
                splice(runs, from, lead.len() - 1, name)
            }
            None => splice(runs, lead.len(), lead.len(), &format!(" ({name})")),
        })
    })
}

/// The «Cuándo.» paragraph of block `index` saying `day`: the first day written in words is replaced, with the day of
/// the week said before it, and the rest stays. In a range («del 6 al 8 de octubre») only its first day changes, and
/// only to a day of the same month that does not come after its last. None when the day cannot be said that way.
#[must_use]
pub fn replace_when(source: &str, index: usize, words: &ViewWords, day: Day) -> Option<String> {
    let document = Document::parse(source.to_owned());
    let block = document.blocks().get(index)?;
    let text = document.text_of(block);
    let found = day_range(text, words)?;
    let (range, said) = match range_start(&text[..found.range.start]) {
        Some(first) => {
            let number = text[first.clone()].parse::<u8>().ok()?;
            let kept = found.month == day.month
                && found.year == day.year
                && number <= found.day
                && day.day <= found.day;
            (kept.then_some(first)?, day.day.to_string())
        }
        None => (found.range, day_words(words, day)),
    };
    let written = format!("{}{said}{}", &text[..range.start], &text[range.end..]);
    let written = with_weekday(&written, range.start, words, day);
    set_paragraph(source, index, &written)
}

/// The number that opens a range ended by the day after `before`: the «6» of «del lunes 6 al miércoles ».
fn range_start(before: &str) -> Option<std::ops::Range<usize>> {
    let at = before.to_lowercase().rfind(" al ")?;
    let opening = before.get(..at)?;
    let digits = opening.len() - opening.trim_end_matches(|c: char| c.is_ascii_digit()).len();
    let tail = before.get(at + 4..)?;
    (digits > 0 && tail.split_whitespace().count() <= 1).then(|| at - digits..at)
}

/// The text with the day of the week written just before byte `at` saying that of `day`, when one is written there.
fn with_weekday(text: &str, at: usize, words: &ViewWords, day: Day) -> String {
    let before = text[..at].trim_end();
    let start = before
        .rfind(|c: char| !c.is_alphabetic())
        .map_or(0, |found| {
            found + before[found..].chars().next().map_or(1, char::len_utf8)
        });
    let said = &before[start..];
    let names = &words.outline.weekdays;
    let known = names
        .iter()
        .any(|name| name.to_lowercase() == said.to_lowercase());
    let now = day.year.and_then(|year| {
        let date =
            crate::base::calendar::Day::from_civil(year.into(), day.month.into(), day.day.into())?;
        names.get(usize::from(date.weekday()))
    });
    let Some(now) = now.filter(|_| known) else {
        return text.to_owned();
    };
    let now = if said.starts_with(char::is_uppercase) {
        super::forms::capitalized(now)
    } else {
        now.clone()
    };
    format!("{}{now}{}", &text[..start], &text[before.len()..])
}

/// The first «11 de octubre de 1986» of a text: where it is and what it says.
struct Found {
    range: std::ops::Range<usize>,
    day: u8,
    month: u8,
    year: Option<u16>,
}

fn day_range(text: &str, words: &ViewWords) -> Option<Found> {
    let lower = text.to_lowercase();
    if lower.len() != text.len() {
        return None;
    }
    words
        .months
        .iter()
        .zip(1..)
        .filter_map(|(month, number)| found_in(&lower, &words.of, &month.to_lowercase(), number))
        .min_by_key(|found| found.range.start)
}

fn found_in(lower: &str, of: &str, month: &str, number: u8) -> Option<Found> {
    let of = format!(" {of} ");
    let at = lower.find(&format!("{of}{month}"))?;
    let head = &lower[..at];
    let start = head.trim_end_matches(|c: char| c.is_ascii_digit()).len();
    let day = head[start..].parse().ok()?;
    let mut end = at + of.len() + month.len();
    let mut year = None;
    if let Some(rest) = lower[end..].strip_prefix(&of) {
        let digits = rest.len() - rest.trim_start_matches(|c: char| c.is_ascii_digit()).len();
        year = rest[..digits].parse().ok();
        if digits > 0 {
            end += of.len() + digits;
        }
    }
    Some(Found {
        range: start..end,
        day,
        month: number,
        year,
    })
}

/// Writes the new name of each branch over the references of the leads, headings and threads that named it: `names`
/// says, for a branch by its place in `nodes`, what it is called now. Prose is left as the author wrote it.
#[must_use]
pub fn renumber_references(
    source: &str,
    blocks: &[usize],
    nodes: &[OutlineNode],
    names: &BTreeMap<usize, String>,
) -> String {
    let document = Document::parse(source.to_owned());
    let mut out = source.to_owned();
    for &index in blocks.iter().rev() {
        let Some(block) = document.blocks().get(index) else {
            continue;
        };
        let text = document.text_of(block);
        let written = renamed(text, nodes, names);
        if written != text {
            out.replace_range(block.span.clone(), &written);
        }
    }
    out
}

/// A block's source with each reference that opens a line, or a thread's station, said by its new name.
fn renamed(text: &str, nodes: &[OutlineNode], names: &BTreeMap<usize, String>) -> String {
    let offsets = TextOffsets::new(text);
    let mut out = text.to_owned();
    for link in outline_links(text, nodes).iter().rev() {
        let (Some(start), Some(end)) = (offsets.byte_at(link.start), offsets.byte_at(link.end))
        else {
            continue;
        };
        let before = &text[..start];
        let line = before.rsplit('\n').next().unwrap_or(before);
        let opens =
            line.chars().all(|c| "#*-+ \t>_".contains(c)) || before.trim_end().ends_with('·');
        let listed = text[end..].trim_start().starts_with(':')
            && before.trim_end().ends_with(['.', '·', '*']);
        // «Episodio 3 · La fiesta»: only the number is said again; the name stays as written. A reference made by a name
        // alone holds no number to change.
        let code = text[start..end].split(" · ").next().unwrap_or_default();
        let numbered = code.contains(|c: char| c.is_ascii_digit());
        if let Some(name) = names
            .get(&link.target)
            .filter(|_| numbered && (opens || listed))
        {
            out.replace_range(start..start + code.len(), name);
        }
    }
    out
}

/// The text with the thread `name` listed under the threads' heading (made at the end when there is none).
#[must_use]
pub fn write_thread(
    source: &str,
    blocks: &[ViewBlock],
    words: &ViewWords,
    name: &str,
    marks: &[(String, u8)],
) -> Option<String> {
    let said: Vec<String> = marks
        .iter()
        .filter_map(|(place, strength)| {
            let word = words
                .outline
                .marks
                .get(usize::from(strength.checked_sub(1)?))?;
            Some(format!("{place}: {word}"))
        })
        .collect();
    let item = format!("- **{name}.** {}.", said.join(" · "));
    let Some((heading, level)) = thread_heading(blocks, words) else {
        let title = super::forms::capitalized(words.outline.threads.first()?);
        let added = insert_block(source, None, &format!("## {title}"));
        return Some(insert_block(&added, None, &item));
    };
    let document = Document::parse(source.to_owned());
    let next = blocks[heading + 1..]
        .iter()
        .find(|block| matches!(block.shape, super::Shape::Heading(next) if next <= level))
        .map_or(blocks.len(), |block| block.index);
    // The marks that wait at the section's end are of what comes next, not of its list.
    let last = document.marks_from(next) - 1;
    let listed = document
        .blocks()
        .get(last)
        .map(|block| document.text_of(block));
    match listed.filter(|text| text.starts_with("- ")) {
        Some(text) => {
            let text = format!("{text}{}{item}", document.eol());
            set_paragraph(source, last, &text)
        }
        None => Some(insert_block(source, Some(last), &item)),
    }
}

#[cfg(test)]
mod tests;
