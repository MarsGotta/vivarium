//! The traits of the current voice as plain Markdown. Each trait is one item of a list:
//!
//! ```markdown
//! - **Frases cortas en la tensión**
//!
//!   Cuando la tensión sube, las frases se acortan.
//!
//!   **Cuándo no:** En las escenas de feria.
//!
//!   **Así suena**
//!
//!   > Amarró la barca despacio.
//!   >
//!   > — [Tidewater · 8 (II)](../../tidewater/part-2.md)
//!
//!   *Quiero cambiarlo.*
//! ```
//!
//! A list item that holds only a line, as Vivarium wrote them before, is a trait with a name (or a
//! name and text, when it opens in bold). Every change rewrites the lines of its own item and leaves
//! every other byte alone; what the reader does not know stays where it is.

use std::ops::Range;

use unicode_normalization::UnicodeNormalization;
use unicode_normalization::char::is_combining_mark;

use crate::inline::parse_runs;
use crate::{Document, split};

const WHEN_NOT: &str = "**Cuándo no:**";
const SOUNDS: &str = "**Así suena**";
const CHANGE: &str = "*Quiero cambiarlo.*";
const KEEP: &str = "*Me gusta así.*";
const INDENT: &str = "  ";

/// A passage of the author's own that shows a trait.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Example {
    /// The passage.
    pub text: String,
    /// Where it is from, as shown: empty for a pasted text.
    pub label: String,
    /// The part it was taken from, as a relative link.
    pub link: Option<String>,
}

/// One trait of how the author writes.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Trait {
    /// Its name, as plain text.
    pub name: String,
    /// «Cómo es», as Markdown.
    pub how: String,
    /// «Cuándo no», as Markdown; empty when there is none.
    pub when_not: String,
    /// «Así suena».
    pub examples: Vec<Example>,
    /// Whether the author wants to change it.
    pub change: bool,
    /// Whether the file says «Me gusta así» in words, which is kept.
    pub keep_said: bool,
    /// Blocks under «Así suena» that are not passages, kept as they are.
    pub extra: Vec<String>,
}

/// A trait with the bytes of the file it stands in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TraitItem {
    /// The trait.
    pub item: Trait,
    /// Its lines, without the last line ending.
    pub span: Range<usize>,
}

struct Line<'a> {
    start: usize,
    text: &'a str,
}

impl Line<'_> {
    fn end(&self) -> usize {
        self.start + self.text.len()
    }
}

fn lines_from(source: &str, from: usize) -> Vec<Line<'_>> {
    let mut at = from;
    source[from..]
        .split_inclusive('\n')
        .map(|raw| {
            let start = at;
            at += raw.len();
            Line {
                start,
                text: raw.trim_end_matches(['\n', '\r']),
            }
        })
        .collect()
}

fn opens_item(line: &str) -> bool {
    line == "-" || line.starts_with("- ")
}

fn opens_block(line: &str) -> bool {
    let line = line.trim_start();
    let numbered = line.split_once(['.', ')']).is_some_and(|(n, rest)| {
        !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()) && rest.starts_with(' ')
    });
    numbered
        || ["#", ">", "- ", "* ", "+ ", "```", "~~~"]
            .iter()
            .any(|mark| line.starts_with(mark))
}

fn indented(line: &str) -> bool {
    line.starts_with([' ', '\t']) && !line.trim().is_empty()
}

/// How many lines the item opening at `lines[0]` takes: indented lines, blank lines between them and
/// lines that go on with a paragraph without being indented.
fn item_len(lines: &[Line<'_>]) -> usize {
    let mut used = 1;
    for (at, line) in lines.iter().enumerate().skip(1) {
        let blank = line.text.trim().is_empty();
        let lazy = !blank && used == at && !opens_block(line.text);
        if indented(line.text) || lazy {
            used = at + 1;
        } else if !blank {
            break;
        }
    }
    used
}

/// The traits of a current voice, in order, each with its span.
#[must_use]
pub fn trait_items(source: &str) -> Vec<TraitItem> {
    let start = source.len() - split(source).body.len();
    let lines = lines_from(source, start);
    let mut out = Vec::new();
    let mut at = 0;
    while at < lines.len() {
        if !opens_item(lines[at].text) {
            at += 1;
            continue;
        }
        let used = item_len(&lines[at..]);
        let item = read_item(&lines[at..at + used]);
        if !item.name.is_empty() {
            out.push(TraitItem {
                item,
                span: lines[at].start..lines[at + used - 1].end(),
            });
        }
        at += used;
    }
    out
}

/// The item's lines without its marker and the indentation a list item gives.
fn dedented(lines: &[Line<'_>]) -> Vec<String> {
    lines
        .iter()
        .enumerate()
        .map(|(at, line)| {
            if at == 0 {
                return line
                    .text
                    .get(2..)
                    .unwrap_or_default()
                    .trim_start()
                    .to_owned();
            }
            let spaces = line.text.len() - line.text.trim_start_matches([' ', '\t']).len();
            line.text[spaces.min(INDENT.len())..].to_owned()
        })
        .collect()
}

/// Blocks of lines separated by blank lines.
fn blocks_of(lines: &[String]) -> Vec<String> {
    lines
        .split(|line| line.trim().is_empty())
        .filter(|block| !block.is_empty())
        .map(|block| block.join("\n"))
        .collect()
}

fn plain(source: &str) -> String {
    let shown: String = parse_runs(source).into_iter().map(|run| run.text).collect();
    shown.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Where the bold opening words of a line close.
fn closing_bold(line: &str) -> Option<usize> {
    let rest = line.strip_prefix("**")?;
    rest.match_indices("**")
        .find(|(at, _)| *at > 0 && !rest[..*at].ends_with('\\'))
        .map(|(at, _)| at + 2)
}

/// The name of a trait and what of the first block is already «Cómo es».
fn read_head(block: &str) -> (String, String) {
    let mut lines = block.lines();
    let first = lines.next().unwrap_or_default();
    let rest: Vec<&str> = lines.collect();
    if let Some(close) = closing_bold(first) {
        let after: Vec<&str> = std::iter::once(first[close + 2..].trim_start())
            .chain(rest)
            .filter(|line| !line.is_empty())
            .collect();
        return (plain(&first[2..close]), after.join("\n"));
    }
    let cut = rest
        .iter()
        .position(|line| opens_block(line))
        .unwrap_or(rest.len());
    let name: Vec<&str> = std::iter::once(first)
        .chain(rest[..cut].iter().copied())
        .collect();
    (plain(&name.join(" ")), rest[cut..].join("\n"))
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Section {
    How,
    WhenNot,
    Sounds,
}

fn read_item(lines: &[Line<'_>]) -> Trait {
    let blocks = blocks_of(&dedented(lines));
    let Some(first) = blocks.first() else {
        return Trait::default();
    };
    let (name, lead) = read_head(first);
    let mut reading = Reading {
        item: Trait {
            name,
            ..Trait::default()
        },
        how: Vec::new(),
        when_not: Vec::new(),
        section: Section::How,
    };
    if !lead.is_empty() {
        reading.how.push(lead);
    }
    for block in blocks.into_iter().skip(1) {
        reading.take(block);
    }
    reading.item.how = reading.how.join("\n\n");
    reading.item.when_not = reading.when_not.join("\n\n");
    reading.item
}

/// A trait while its blocks are read.
struct Reading {
    item: Trait,
    how: Vec<String>,
    when_not: Vec<String>,
    section: Section,
}

impl Reading {
    fn take(&mut self, block: String) {
        match (block.as_str(), when_not_opening(&block)) {
            (CHANGE | "*Quiero cambiarlo*", _) => self.item.change = true,
            (KEEP | "*Me gusta así*", _) => self.item.keep_said = true,
            (SOUNDS | "**Así suena:**", _) => self.section = Section::Sounds,
            (_, Some(after)) => {
                self.section = Section::WhenNot;
                self.when_not.extend((!after.is_empty()).then_some(after));
            }
            _ => self.prose(block),
        }
    }

    /// A block that is not a mark: a passage, or words of the section being read.
    fn prose(&mut self, block: String) {
        match (self.section, read_example(&block)) {
            (Section::Sounds, Some(example)) => self.item.examples.push(example),
            (_, Some(example)) if example.link.is_some() => self.item.examples.push(example),
            (Section::Sounds, None) => self.item.extra.push(block),
            (Section::WhenNot, _) => self.when_not.push(block),
            (Section::How, _) => self.how.push(block),
        }
    }
}

fn when_not_opening(block: &str) -> Option<String> {
    [WHEN_NOT, "**Cuándo no**", "*Cuándo no:*"]
        .iter()
        .find_map(|label| block.strip_prefix(label))
        .map(|after| after.trim_start().to_owned())
}

/// A quote block, with its attribution line when it has one.
fn read_example(block: &str) -> Option<Example> {
    let mut lines: Vec<&str> = block
        .lines()
        .map(|line| {
            let rest = line.trim_start().strip_prefix('>')?;
            Some(rest.strip_prefix(' ').unwrap_or(rest))
        })
        .collect::<Option<_>>()?;
    let mut example = Example::default();
    if let Some(from) = lines.last().and_then(|line| line.strip_prefix("— ")) {
        (example.label, example.link) = read_link(from);
        lines.pop();
        while lines.last().is_some_and(|line| line.is_empty()) {
            lines.pop();
        }
    }
    example.text = lines.join("\n");
    (!example.text.is_empty()).then_some(example)
}

/// `[label](link)` or a bare label.
#[must_use]
pub fn read_link(text: &str) -> (String, Option<String>) {
    let linked = text
        .strip_prefix('[')
        .and_then(|rest| rest.strip_suffix(')'))
        .and_then(|rest| rest.split_once("]("));
    match linked {
        Some((label, link)) => {
            let link = link
                .strip_prefix('<')
                .and_then(|l| l.strip_suffix('>'))
                .unwrap_or(link);
            (label.to_owned(), Some(link.to_owned()))
        }
        None => (text.to_owned(), None),
    }
}

/// `[label](link)`, or the bare label when there is no link.
#[must_use]
pub fn write_link(label: &str, link: Option<&str>) -> String {
    match link {
        Some(link) if link.contains([' ', '(', ')']) => format!("[{label}](<{link}>)"),
        Some(link) => format!("[{label}]({link})"),
        None => label.to_owned(),
    }
}

/// The lines of a quote, each with its `>`.
pub(crate) fn quoted(text: &str) -> String {
    let lines: Vec<String> = text
        .lines()
        .map(|line| {
            if line.is_empty() {
                ">".to_owned()
            } else {
                format!("> {line}")
            }
        })
        .collect();
    lines.join("\n")
}

fn example_block(example: &Example) -> String {
    let quote = quoted(example.text.trim_end());
    if example.label.is_empty() && example.link.is_none() {
        return quote;
    }
    format!(
        "{quote}\n>\n> — {}",
        write_link(&example.label, example.link.as_deref())
    )
}

/// A name written so that it reads back as the same plain text.
fn written_name(name: &str) -> String {
    let name = name.split_whitespace().collect::<Vec<_>>().join(" ");
    if plain(&name) == name {
        return name;
    }
    name.chars()
        .flat_map(|c| {
            let mark = matches!(c, '\\' | '*' | '_' | '`' | '[' | ']' | '~' | '<');
            mark.then_some('\\').into_iter().chain([c])
        })
        .collect()
}

/// Whether a trait is its name and nothing else, and that name can stand as a bare list item.
fn is_bare(item: &Trait, name: &str) -> bool {
    item.how.is_empty()
        && item.when_not.is_empty()
        && item.examples.is_empty()
        && item.extra.is_empty()
        && !item.change
        && !item.keep_said
        && !opens_block(name)
        && !name.starts_with("**")
}

fn blocks_to_write(item: &Trait) -> Vec<String> {
    let mut blocks = Vec::new();
    blocks.extend((!item.how.is_empty()).then(|| item.how.clone()));
    if !item.when_not.is_empty() {
        let joined = if opens_block(&item.when_not) {
            "\n\n"
        } else {
            " "
        };
        blocks.push(format!("{WHEN_NOT}{joined}{}", item.when_not));
    }
    if !item.examples.is_empty() || !item.extra.is_empty() {
        blocks.push(SOUNDS.to_owned());
        blocks.extend(item.examples.iter().map(example_block));
        blocks.extend(item.extra.iter().cloned());
    }
    if item.change {
        blocks.push(CHANGE.to_owned());
    } else if item.keep_said {
        blocks.push(KEEP.to_owned());
    }
    blocks
}

/// The lines of a trait, joined with `eol`, without a last line ending.
#[must_use]
pub fn render_trait(item: &Trait, eol: &str) -> String {
    let name = written_name(&item.name);
    if is_bare(item, &name) {
        return format!("- {name}");
    }
    let mut lines = vec![format!("- **{name}**")];
    for block in blocks_to_write(item) {
        lines.push(String::new());
        lines.extend(block.lines().map(|line| {
            if line.is_empty() {
                String::new()
            } else {
                format!("{INDENT}{line}")
            }
        }));
    }
    lines.join(eol)
}

/// The line ending a file uses.
#[must_use]
pub(crate) fn eol_of(source: &str) -> &'static str {
    if source.contains("\r\n") {
        "\r\n"
    } else {
        "\n"
    }
}

/// Whether two traits differ only in whether she wants to change it.
fn only_the_mark(old: &Trait, new: &Trait) -> bool {
    let same = Trait {
        change: old.change,
        keep_said: old.keep_said,
        ..new.clone()
    };
    same == *old
}

/// The item with its mark block taken away and the new one added at its end.
fn remarked(chunk: &str, new: &Trait, eol: &str) -> String {
    let mut lines: Vec<&str> = chunk.split(eol).collect();
    lines.retain(|line| {
        !matches!(
            line.trim(),
            CHANGE | KEEP | "*Quiero cambiarlo*" | "*Me gusta así*"
        )
    });
    while lines.last().is_some_and(|line| line.trim().is_empty()) {
        lines.pop();
    }
    let mut out = lines.join(eol);
    let mark = if new.change {
        Some(CHANGE)
    } else {
        new.keep_said.then_some(KEEP)
    };
    if let Some(mark) = mark {
        out = format!("{out}{eol}{eol}{INDENT}{mark}");
    }
    out
}

/// The file with the trait at `index` saying `new`: the same file when it already says it.
#[must_use]
pub fn replace_trait(source: &str, index: usize, new: &Trait) -> Option<String> {
    let old = trait_items(source).into_iter().nth(index)?;
    if old.item == *new {
        return Some(source.to_owned());
    }
    let eol = eol_of(source);
    let chunk = if only_the_mark(&old.item, new) {
        remarked(&source[old.span.clone()], new, eol)
    } else {
        render_trait(new, eol)
    };
    let mut out = source.to_owned();
    out.replace_range(old.span, &chunk);
    Some(out)
}

/// The file with `chunk`, the lines of a trait, added as the trait number `at`, or after the last.
#[must_use]
pub fn insert_chunk(source: &str, at: usize, chunk: &str) -> String {
    let eol = eol_of(source);
    let items = trait_items(source);
    let chunk = chunk.replace("\r\n", "\n").replace('\n', eol);
    let mut out = source.to_owned();
    let apart = |other: &Range<usize>| chunk.contains(eol) || source[other.clone()].contains(eol);
    if let Some(next) = items.get(at) {
        let gap = if apart(&next.span) { eol } else { "" };
        out.insert_str(next.span.start, &format!("{chunk}{eol}{gap}"));
    } else if let Some(last) = items.last() {
        let gap = if apart(&last.span) { eol } else { "" };
        out.insert_str(last.span.end, &format!("{eol}{gap}{chunk}"));
    } else {
        if !out.ends_with('\n') {
            out.push_str(eol);
        }
        out.push_str(&format!("{eol}{chunk}{eol}"));
    }
    out
}

/// The file with one more trait, as the trait number `at`, or after the last.
#[must_use]
pub fn insert_trait(source: &str, at: usize, item: &Trait) -> String {
    insert_chunk(source, at, &render_trait(item, eol_of(source)))
}

/// The file without the trait at `index`.
#[must_use]
pub fn remove_trait(source: &str, index: usize) -> Option<String> {
    let items = trait_items(source);
    let span = items.get(index)?.span.clone();
    let after = &source[span.end..];
    let trimmed = after.trim_start_matches(['\r', '\n']);
    let mut out = source[..span.start].to_owned();
    if trimmed.is_empty() {
        // The last thing in the file: what ended it now ends what comes before.
        let ending = if after.is_empty() { "" } else { eol_of(source) };
        out.truncate(out.trim_end_matches(['\r', '\n']).len());
        out.push_str(ending);
    } else {
        out.push_str(trimmed);
    }
    Some(out)
}

/// The file with the trait at `from` standing at `to`: the items change places and what is between
/// them stays where it was.
#[must_use]
pub fn move_trait(source: &str, from: usize, to: usize) -> Option<String> {
    let items = trait_items(source);
    if from >= items.len() || to >= items.len() {
        return None;
    }
    let mut chunks: Vec<&str> = items
        .iter()
        .map(|item| &source[item.span.clone()])
        .collect();
    let moved = chunks.remove(from);
    chunks.insert(to, moved);
    let mut out = String::new();
    let mut at = 0;
    for (item, chunk) in items.iter().zip(chunks) {
        out.push_str(&source[at..item.span.start]);
        out.push_str(chunk);
        at = item.span.end;
    }
    out.push_str(&source[at..]);
    Some(out)
}

/// A trait in one line, as the voice was written before traits: its name, or its bold name and the
/// first paragraph of «Cómo es».
#[must_use]
pub fn trait_line(item: &Trait) -> String {
    let first = item.how.split("\n\n").next().unwrap_or_default();
    if first.is_empty() || opens_block(first) {
        return item.name.clone();
    }
    format!("**{}** {}", item.name, first.replace('\n', " "))
}

/// What a current voice says besides its title and its traits, kept as it is: one text for each
/// stretch of it.
#[must_use]
pub fn kept_text(source: &str) -> Vec<String> {
    let start = source.len() - split(source).body.len();
    let mut stretches = Vec::new();
    let mut at = start;
    for item in trait_items(source) {
        stretches.push(&source[at..item.span.start]);
        at = item.span.end;
    }
    stretches.push(&source[at..]);
    let mut titled = false;
    stretches
        .iter()
        .filter_map(|stretch| {
            let lines: Vec<&str> = stretch
                .lines()
                .filter(|line| {
                    let title = !titled && line.starts_with("# ");
                    titled |= title;
                    !title
                })
                .collect();
            let text = lines.join("\n").trim().to_owned();
            (!text.is_empty()).then_some(text)
        })
        .collect()
}

/// A text without the case and the accents, to look for words in it.
#[must_use]
pub fn folded(text: &str) -> String {
    text.nfd()
        .filter(|c| !is_combining_mark(*c))
        .flat_map(char::to_lowercase)
        .collect()
}

/// The words of a text as it is shown: no emphasis marks, one space between words. Two stretches of
/// a part and of the voice say the same when these are equal or one holds the other.
#[must_use]
pub fn shown_words(text: &str) -> String {
    let bare: String = text
        .chars()
        .filter(|c| !matches!(c, '*' | '_' | '`' | '\\'))
        .collect();
    bare.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn split_sentences(text: &str, out: &mut Vec<String>) {
    let mut start = 0;
    let mut chars = text.char_indices().peekable();
    while let Some((at, c)) = chars.next() {
        if !matches!(c, '.' | '!' | '?' | '…') {
            continue;
        }
        let mut end = at + c.len_utf8();
        while let Some(&(next, close)) = chars.peek() {
            if !matches!(close, '.' | '!' | '?' | '…' | '»' | '"' | '”' | ')') {
                break;
            }
            end = next + close.len_utf8();
            chars.next();
        }
        if chars.peek().is_none_or(|(_, after)| after.is_whitespace()) {
            out.push(text[start..end].trim().to_owned());
            start = end;
        }
    }
    out.push(text[start..].trim().to_owned());
}

/// The sentences of a part's prose, as the editor shows them.
#[must_use]
pub fn sentences_of(source: &str) -> Vec<String> {
    let document = Document::parse(source.to_owned());
    let mut out = Vec::new();
    for block in document.blocks() {
        let shown: String = document
            .runs_of(block)
            .into_iter()
            .map(|run| run.text)
            .collect();
        split_sentences(&shown, &mut out);
    }
    out.retain(|sentence| !sentence.is_empty());
    out
}

/// The sentence that shares most words with `text`, when it shares enough of them to be what became
/// of it.
#[must_use]
pub fn closest_sentence(sentences: &[String], text: &str) -> Option<String> {
    let words = |text: &str| -> std::collections::BTreeSet<String> {
        folded(text)
            .split(|c: char| !c.is_alphanumeric())
            .filter(|word| !word.is_empty())
            .map(str::to_owned)
            .collect()
    };
    let wanted = words(text);
    sentences
        .iter()
        .filter_map(|sentence| {
            let found = words(sentence);
            let shared = found.intersection(&wanted).count();
            let all = found.union(&wanted).count();
            (shared * 5 >= all * 2).then(|| (shared * 1000 / all.max(1), sentence))
        })
        .max_by_key(|(score, _)| *score)
        .map(|(_, sentence)| sentence.clone())
}

#[cfg(test)]
#[path = "voice_traits_tests.rs"]
mod tests;
