//! The practice guide as its view draws it (DocGuia): what the author practises now, a reader's words, the list to look
//! at before publishing, and what is settled. Whatever is none of these is a note.
//!
//! Under the heading of now («Ahora»), each paragraph that opens with a name in bold is one thing practised: its name,
//! its sentence and the day it is practised from, written «(desde el 24 de noviembre)» or in a short paragraph of only
//! a day right after it. A paragraph led «Así no» or «Así sí» after it is its example. With no name in bold, the first
//! paragraph is the one thing practised, its first sentence its name.
//!
//! Under the heading of what is settled («Lo que ya tienes»), each paragraph that opens with a name in bold is settled,
//! with its days in a marker: «(asentado del 3 de agosto al 20 de septiembre)». «Dar por asentado» moves the paragraphs
//! of one thing practised there, with that marker, and changes no other byte.

use std::collections::BTreeSet;
use std::ops::Range;

use super::edits::{self, Piece, ViewEditError};
use super::forms::{capitalized, dates, fold, plain_of, same, sentence_end};
use super::tone::{list_items, name_end};
use super::{Day, GuideWords, Shape, ViewBlock, ViewWords};
use crate::base::lines::Fences;
use crate::text::document::Document;

/// One thing the author practises now.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GuideItem {
    /// Its paragraph.
    pub index: usize,
    /// Its paragraph and those that go with it (its examples, its day), in order.
    pub blocks: Vec<usize>,
    /// Its name.
    pub title: String,
    /// Its sentence.
    pub text: String,
    /// The day it is practised from.
    pub since: Option<Day>,
    /// How it is not done.
    pub not: Option<GuideExample>,
    /// How it is done.
    pub so: Option<GuideExample>,
}

/// One example of a thing practised, a paragraph of its own.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GuideExample {
    /// Its paragraph.
    pub index: usize,
    /// What it says after the words that lead it.
    pub text: String,
}

/// What a reader said, with who and when.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GuideQuote {
    /// Its paragraph.
    pub index: usize,
    /// The words quoted, with their quotes.
    pub quote: String,
    /// Who said it, and about what, as the text writes it.
    pub who: String,
    /// When.
    pub day: Option<Day>,
}

/// One thing to look at before publishing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToDo {
    /// What to look at: the item's first sentence.
    pub text: String,
    /// What the item says after it.
    pub note: Option<String>,
    /// Whether it is ticked, for a list of tasks.
    pub checked: Option<bool>,
}

/// The list to look at before publishing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GuideChecklist {
    /// The list.
    pub index: usize,
    /// Its items.
    pub items: Vec<ToDo>,
}

/// Something practised that stayed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SettledItem {
    /// Its paragraph.
    pub index: usize,
    /// Its name.
    pub title: String,
    /// What the text says of it.
    pub text: String,
    /// The first day it was practised.
    pub from: Option<Day>,
    /// The day it was settled.
    pub to: Option<Day>,
}

/// What the guide's view shows, read from its blocks.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GuideParts {
    /// What the author practises now: the first is the main one.
    pub now: Vec<GuideItem>,
    /// What a reader said: the last the text has.
    pub quote: Option<GuideQuote>,
    /// The list before publishing.
    pub checklist: Option<GuideChecklist>,
    /// What is settled, in the order of the text.
    pub settled: Vec<SettledItem>,
    /// The heading of now.
    pub now_heading: Option<usize>,
    /// The heading of what is settled.
    pub have_heading: Option<usize>,
    /// The blocks that are none of these, in order.
    pub notes: Vec<usize>,
}

/// Reads the guide's parts from its blocks.
#[must_use]
pub fn guide_parts(document: &Document, blocks: &[ViewBlock], words: &ViewWords) -> GuideParts {
    let guide = &words.guide;
    let mut used = BTreeSet::new();
    let now_heading = heading(blocks, &guide.now, false);
    let have_heading = heading(blocks, &guide.have, false);
    let now = now_heading.map_or_else(Vec::new, |at| items(blocks, at, words, &mut used));
    let settled = have_heading.map_or_else(Vec::new, |at| settled(blocks, at, words, &mut used));
    let checklist = checklist(document, blocks, &guide.before, &mut used);
    let quote = quote(blocks, words, &used);
    used.extend(quote.iter().map(|quote| quote.index));
    GuideParts {
        now,
        quote,
        checklist,
        settled,
        now_heading,
        have_heading,
        notes: super::notes_of(blocks, &used),
    }
}

/// The first heading whose words are one of `names`, or hold one when `within`.
fn heading(blocks: &[ViewBlock], names: &[String], within: bool) -> Option<usize> {
    blocks
        .iter()
        .find(|block| {
            matches!(block.shape, Shape::Heading(_)) && names_it(&block.text, names, within)
        })
        .map(|block| block.index)
}

fn names_it(text: &str, names: &[String], within: bool) -> bool {
    let text = text.trim().trim_end_matches(['.', ':']);
    let folded = fold(text);
    names.iter().any(|name| {
        let name = fold(name);
        !name.is_empty()
            && if within {
                folded.contains(&name)
            } else {
                folded == name
            }
    })
}

fn leads_with(block: &ViewBlock, names: &[String]) -> bool {
    block
        .lead
        .as_deref()
        .is_some_and(|lead| names.iter().any(|name| same(name, lead)))
}

/// The paragraphs of the section under `heading`, in order.
fn section(blocks: &[ViewBlock], heading: usize) -> impl Iterator<Item = &ViewBlock> {
    blocks
        .iter()
        .filter(move |block| block.section == Some(heading) && block.shape == Shape::Paragraph)
}

fn items(
    blocks: &[ViewBlock],
    heading: usize,
    words: &ViewWords,
    used: &mut BTreeSet<usize>,
) -> Vec<GuideItem> {
    let mut found: Vec<GuideItem> = Vec::new();
    for block in section(blocks, heading) {
        let attached = found
            .last_mut()
            .is_some_and(|item| attach(item, block, words));
        if attached {
            used.insert(block.index);
        } else if let Some(item) = item_of(block, words, found.is_empty()) {
            used.insert(block.index);
            found.push(item);
        }
    }
    found.retain(|item| !item.title.is_empty() || !item.text.is_empty());
    found
}

/// Gives the item before a paragraph that goes with it: its example, or its day.
fn attach(item: &mut GuideItem, block: &ViewBlock, words: &ViewWords) -> bool {
    let guide = &words.guide;
    let example = || GuideExample {
        index: block.index,
        text: plain_of(&block.body).trim().to_owned(),
    };
    if leads_with(block, &guide.not) && item.not.is_none() {
        item.not = Some(example());
    } else if leads_with(block, &guide.so) && item.so.is_none() {
        item.so = Some(example());
    } else if item.since.is_none() && block.lead.is_none() && only_a_day(&block.text, words) {
        item.since = dates(&block.text, words).first().copied();
    } else {
        return false;
    }
    item.blocks.push(block.index);
    true
}

/// A short paragraph that only says a day: «_Anotado el 11 de diciembre_».
fn only_a_day(text: &str, words: &ViewWords) -> bool {
    !dates(text, words).is_empty() && text.split_whitespace().count() <= 6
}

/// A paragraph that is one thing practised: one with a name in bold, or the first of the section.
fn item_of(block: &ViewBlock, words: &ViewWords, first: bool) -> Option<GuideItem> {
    let guide = &words.guide;
    let (title, text) = match block.lead.as_deref() {
        Some(lead) if !leads_with(block, &guide.not) && !leads_with(block, &guide.so) => {
            (lead.to_owned(), plain_of(&block.body).trim().to_owned())
        }
        // A reader's words are never the thing practised, even first under the heading.
        None if first && !block.text.trim_start().starts_with(['«', '“']) => {
            let text = block.text.trim();
            let end = sentence_end(text, 0);
            (text[..end].trim().to_owned(), text[end..].trim().to_owned())
        }
        _ => return None,
    };
    let since = marked(&title, &guide.since)
        .or_else(|| marked(&text, &guide.since))
        .and_then(|(_, inner)| dates(&inner, words).first().copied());
    Some(GuideItem {
        index: block.index,
        blocks: vec![block.index],
        title: without(&title, &guide.since)
            .trim_end_matches('.')
            .to_owned(),
        text: without(&text, &guide.since),
        since,
        not: None,
        so: None,
    })
}

/// The first marker in brackets whose words open with one of `names`: its bytes and its words.
fn marked(text: &str, names: &[String]) -> Option<(Range<usize>, String)> {
    let mut from = 0;
    while let Some(open) = text[from..].find('(').map(|at| at + from) {
        let close = text[open..].find(')').map(|at| at + open)?;
        let inner = text[open + 1..close].trim();
        let first = inner.split_whitespace().next().unwrap_or_default();
        if names.iter().any(|name| same(name, first)) {
            return Some((open..close + 1, inner.to_owned()));
        }
        from = close + 1;
    }
    None
}

/// The text without the marker `names` opens, and the space before it.
fn without(text: &str, names: &[String]) -> String {
    match marked(text, names) {
        Some((range, _)) => {
            let start = if text[..range.start].ends_with(' ') {
                range.start - 1
            } else {
                range.start
            };
            format!("{}{}", &text[..start], &text[range.end..])
                .trim()
                .to_owned()
        }
        None => text.trim().to_owned(),
    }
}

fn settled(
    blocks: &[ViewBlock],
    heading: usize,
    words: &ViewWords,
    used: &mut BTreeSet<usize>,
) -> Vec<SettledItem> {
    let guide = &words.guide;
    let mut found: Vec<SettledItem> = Vec::new();
    let mut last: Option<GuideItem> = None;
    for block in section(blocks, heading) {
        if let Some(item) = last.as_mut()
            && attach(item, block, words)
        {
            used.insert(block.index);
            continue;
        }
        let Some(lead) = block.lead.as_deref() else {
            last = None;
            continue;
        };
        let body = plain_of(&block.body).trim().to_owned();
        let marker = marked(lead, &guide.settled).or_else(|| marked(&body, &guide.settled));
        let days = marker
            .map(|(_, inner)| dates(&inner, words))
            .unwrap_or_default();
        let (from, to) = match days.as_slice() {
            [] => (None, None),
            [one] => (None, Some(*one)),
            [first, .., last] => (Some(*first), Some(*last)),
        };
        used.insert(block.index);
        found.push(SettledItem {
            index: block.index,
            title: without(lead, &guide.settled)
                .trim_end_matches('.')
                .to_owned(),
            text: without(&body, &guide.settled),
            from,
            to,
        });
        last = item_of(block, words, false);
    }
    found
}

/// The list before publishing: the first list under a heading, or right after a paragraph in bold, that names it.
fn checklist(
    document: &Document,
    blocks: &[ViewBlock],
    names: &[String],
    used: &mut BTreeSet<usize>,
) -> Option<GuideChecklist> {
    let by_heading = heading(blocks, names, true).and_then(|at| {
        blocks
            .iter()
            .filter(|block| block.section == Some(at))
            .find_map(|block| todo_list(document, block.index))
    });
    let by_lead = || {
        blocks.iter().find_map(|block| {
            let named = block.shape == Shape::Paragraph
                && plain_of(&block.body).trim().is_empty()
                && block
                    .lead
                    .as_deref()
                    .is_some_and(|lead| names_it(lead, names, true));
            if !named {
                return None;
            }
            let list = todo_list(document, block.index + 1)?;
            used.insert(block.index);
            Some(list)
        })
    };
    let list = by_heading.or_else(by_lead)?;
    used.insert(list.index);
    Some(list)
}

fn todo_list(document: &Document, index: usize) -> Option<GuideChecklist> {
    let items = list_items(document, index)?
        .into_iter()
        .map(|(text, checked)| {
            let end = sentence_end(&text, 0);
            let first = text[..end].trim();
            let note = text[end..].trim();
            ToDo {
                text: first.strip_suffix('.').unwrap_or(first).to_owned(),
                note: (!note.is_empty()).then(|| note.to_owned()),
                checked,
            }
        })
        .collect();
    Some(GuideChecklist { index, items })
}

/// The last paragraph that opens with a quote: «…» and then who said it and when.
fn quote(blocks: &[ViewBlock], words: &ViewWords, used: &BTreeSet<usize>) -> Option<GuideQuote> {
    blocks
        .iter()
        .rev()
        .filter(|block| block.shape == Shape::Paragraph && !used.contains(&block.index))
        .find_map(|block| {
            let text = block.text.trim();
            let (open, close) = [('«', '»'), ('“', '”')]
                .into_iter()
                .find(|(open, _)| text.starts_with(*open))?;
            let end = quote_end(text, open, close)?;
            let said = text[end..].trim_start_matches([' ', '—', '–', '-', ',', ':', '.']);
            let (who, day) = who_and_when(said, words);
            Some(GuideQuote {
                index: block.index,
                quote: text[..end].to_owned(),
                who,
                day,
            })
        })
}

/// Where the quote a text opens with ends, after the mark that closes it: a quote inside it closes first.
fn quote_end(text: &str, open: char, close: char) -> Option<usize> {
    let mut depth = 0_usize;
    for (at, ch) in text.char_indices() {
        if ch == open {
            depth += 1;
        } else if ch == close {
            depth = depth.saturating_sub(1);
            if depth == 0 {
                return Some(at + ch.len_utf8());
            }
        }
    }
    None
}

/// Who said it, without the day when the last part of the line is the day.
fn who_and_when(said: &str, words: &ViewWords) -> (String, Option<Day>) {
    let said = said.trim().trim_end_matches('.');
    let day = dates(said, words).last().copied();
    let cut = said.rfind([',', '·']);
    let who = match cut {
        Some(at) if day.is_some() && !dates(&said[at..], words).is_empty() => said[..at].trim(),
        _ => said,
    };
    (who.to_owned(), day)
}

/// One of the author's last parts, as the practice log notes it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PracticeMark {
    /// What heads its entry: its day in the log, or the first cell of its row in the guide's own table.
    pub title: String,
    /// What the entry says, on one line.
    pub note: String,
    /// Whether it names the thing practised.
    pub worked: bool,
}

/// How far the author worked on one thing practised in their last parts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PracticeTrace {
    /// Each of the last parts, oldest first.
    pub marks: Vec<PracticeMark>,
}

impl PracticeTrace {
    /// In how many of them it was worked on.
    #[must_use]
    pub fn worked(&self) -> usize {
        self.marks.iter().filter(|mark| mark.worked).count()
    }
}

/// In which of the last `window` entries of the log (newest first) the name of the thing practised appears. None when
/// the log has no entries or names it in none: then the view says nothing.
#[must_use]
pub fn practice_trace(entries: &[String], title: &str, window: usize) -> Option<PracticeTrace> {
    let name = fold(title.trim().trim_end_matches('.'));
    if name.is_empty() {
        return None;
    }
    let mut marks: Vec<PracticeMark> = entries
        .iter()
        .take(window)
        .map(|entry| {
            let (title, note) = entry_words(entry);
            PracticeMark {
                title,
                note,
                worked: fold(entry).contains(&name),
            }
        })
        .collect();
    marks.reverse();
    let trace = PracticeTrace { marks };
    (trace.worked() > 0).then_some(trace)
}

/// What heads an entry of the log and what it says: a section's heading and its first paragraph, or a row's first cell and
/// the others.
fn entry_words(entry: &str) -> (String, String) {
    if entry.starts_with('|') {
        let mut cells = crate::base::lines::cells(entry)
            .into_iter()
            .filter(|cell| !cell.is_empty());
        let title = cells.next().unwrap_or_default();
        return (title, cells.collect::<Vec<_>>().join(" · "));
    }
    let (title, text) = entry.split_once('\n').unwrap_or((entry, ""));
    let said = text
        .trim_start()
        .lines()
        .take_while(|line| !line.trim().is_empty());
    let note = said.flat_map(str::split_whitespace).collect::<Vec<_>>();
    (title.to_owned(), note.join(" "))
}

/// The entries of the practice log, newest first: each `## ` section with its heading. The cycle close writes the newest
/// first; a log whose headings are days `YYYY-MM-DD` is read by those days.
#[must_use]
pub fn log_entries(log: &str) -> Vec<String> {
    let mut entries: Vec<(String, String)> = Vec::new();
    let mut fences = Fences::default();
    for line in crate::front::frontmatter::split(log).body.lines() {
        if !fences.code(line)
            && let Some(title) = line.strip_prefix("## ")
        {
            entries.push((title.trim().to_owned(), String::new()));
        } else if let Some((_, text)) = entries.last_mut() {
            text.push_str(line);
            text.push('\n');
        }
    }
    let dated = entries.iter().all(|(title, _)| is_iso_day(title));
    if dated {
        entries.sort_by(|a, b| b.0.cmp(&a.0));
    }
    entries
        .into_iter()
        .map(|(title, text)| format!("{title}\n{text}"))
        .collect()
}

fn is_iso_day(text: &str) -> bool {
    let bytes = text.as_bytes();
    bytes.len() == 10
        && bytes[4] == b'-'
        && bytes[7] == b'-'
        && bytes
            .iter()
            .enumerate()
            .all(|(at, byte)| at == 4 || at == 7 || byte.is_ascii_digit())
}

/// The rows of the table under the heading that names the log in the guide itself, newest (last) first.
#[must_use]
pub fn table_entries(guide: &str, names: &[String]) -> Vec<String> {
    let mut rows: Vec<String> = Vec::new();
    let mut inside = false;
    for line in crate::front::frontmatter::split(guide).body.lines() {
        let line = line.trim();
        if let Some(title) = line.strip_prefix('#') {
            inside = names_it(title.trim_start_matches('#'), names, true);
            continue;
        }
        if inside && line.starts_with('|') && !line.contains("---") {
            rows.push(line.to_owned());
        }
    }
    // The first row of a table is its header.
    if !rows.is_empty() {
        rows.remove(0);
    }
    rows.reverse();
    rows
}

/// The guide's text with one thing practised settled `today`: its paragraphs leave the heading of now and go, in the
/// same order, to the top of the heading of what is settled (written at the end when the guide has none), its first
/// paragraph with the marker «(asentado del <desde> al <hoy>)» in place of its «(desde …)», or after its name.
///
/// # Errors
/// When the item's paragraph is not there.
pub fn settle(
    document: &Document,
    parts: &GuideParts,
    index: usize,
    words: &ViewWords,
    today: Day,
) -> Result<String, ViewEditError> {
    let item = parts
        .now
        .iter()
        .find(|item| item.index == index)
        .ok_or(ViewEditError::NoBlock(index))?;
    let block = edits::paragraph(document, index)?;
    let first = settled_text(document.text_of(block), item, &words.guide, words, today);
    let mut moved: Vec<Piece> = vec![Piece::New(first)];
    for at in item.blocks.iter().skip(1) {
        let block = document
            .blocks()
            .get(*at)
            .ok_or(ViewEditError::NoBlock(*at))?;
        moved.push(Piece::New(document.text_of(block).to_owned()));
    }
    let mut pieces: Vec<Piece> = Vec::new();
    for at in 0..document.blocks().len() {
        if !item.blocks.contains(&at) {
            pieces.push(Piece::Kept(at));
        }
        if Some(at) == parts.have_heading {
            pieces.append(&mut moved);
        }
    }
    if !moved.is_empty() {
        let heading = capitalized(words.guide.have.first().map_or("", String::as_str));
        pieces.push(Piece::New(format!("## {heading}")));
        pieces.append(&mut moved);
    }
    Ok(edits::rebuild(document, &pieces))
}

/// The item's first paragraph with the settled marker in place of its day, or after its name.
fn settled_text(
    text: &str,
    item: &GuideItem,
    guide: &GuideWords,
    words: &ViewWords,
    today: Day,
) -> String {
    let marker = settled_marker(guide, words, item.since, today);
    if let Some((range, _)) = marked(text, &guide.since) {
        return format!("{}{marker}{}", &text[..range.start], &text[range.end..]);
    }
    let at = name_end(text).unwrap_or_else(|| {
        let end = sentence_end(text, 0);
        text[..end].trim_end_matches(['.', '?', '!']).len()
    });
    format!("{} {marker}{}", &text[..at], &text[at..])
}

fn settled_marker(guide: &GuideWords, words: &ViewWords, since: Option<Day>, today: Day) -> String {
    let word = guide.settled.first().map_or("", String::as_str);
    let on = words.on.first().map_or("", String::as_str);
    match since {
        Some(from) => format!(
            "({word} {} {} {} {})",
            guide.from,
            said_day(from, words),
            guide.to,
            said_day(today, words)
        ),
        None => format!("({word} {on} {})", said_day(today, words)),
    }
}

/// «24 de noviembre», or «24 de noviembre de 2026» when the day says its year.
fn said_day(day: Day, words: &ViewWords) -> String {
    let month = words
        .months
        .get(usize::from(day.month.saturating_sub(1)))
        .map_or("", String::as_str);
    let of = &words.of;
    match day.year {
        Some(year) => format!("{} {of} {month} {of} {year}", day.day),
        None => format!("{} {of} {month}", day.day),
    }
}

/// The document's text with the item `item` of the list at `index` ticked or not. Only the character in its box changes.
///
/// # Errors
/// When the block is not a list or the item has no task box.
pub fn toggle_task(
    document: &Document,
    index: usize,
    item: usize,
    checked: bool,
) -> Result<String, ViewEditError> {
    let block = document
        .blocks()
        .get(index)
        .ok_or(ViewEditError::NoBlock(index))?;
    let text = document.text_of(block);
    let at = task_box(text, item).ok_or(ViewEditError::NoTask(index))?;
    let start = document.start_of(block) + at;
    let source = document.source();
    let mark = if checked { "x" } else { " " };
    Ok(format!(
        "{}{mark}{}",
        &source[..start],
        &source[start + 1..]
    ))
}

/// The byte of the character inside the task box of the list's `item`th item, counting the items at the list's own
/// indent from 0.
fn task_box(list: &str, item: usize) -> Option<usize> {
    let mut indent = None;
    let mut count = 0;
    let mut offset = 0;
    for line in list.split_inclusive('\n') {
        let here = offset;
        offset += line.len();
        let trimmed = line.trim_start_matches(' ');
        let spaces = line.len() - trimmed.len();
        let Some(after) = item_marker(trimmed) else {
            continue;
        };
        if *indent.get_or_insert(spaces) != spaces {
            continue;
        }
        if count == item {
            let rest = &trimmed[after..];
            let skipped = rest.len() - rest.trim_start_matches(' ').len();
            let inside = &rest[skipped..];
            let ticked =
                inside.starts_with("[ ]") || inside.starts_with("[x]") || inside.starts_with("[X]");
            return ticked.then_some(here + spaces + after + skipped + 1);
        }
        count += 1;
    }
    None
}

/// Where a list item's text starts after its marker («- », «1. »), when the line opens one.
fn item_marker(line: &str) -> Option<usize> {
    if let Some(rest) = line.strip_prefix(['-', '*', '+']) {
        return rest.starts_with(' ').then_some(1);
    }
    let digits = line.chars().take_while(char::is_ascii_digit).count();
    let rest = &line[digits..];
    (digits > 0 && rest.starts_with(['.', ')']) && rest[1..].starts_with(' ')).then_some(digits + 1)
}
