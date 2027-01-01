//! A thing of the material: an interview, a transcript, a document, a web page or a picture, kept as one
//! Markdown file in the work's `material/` folder. Its lines are canon lines, with the time they are said
//! before them when there is one, so it is read, searched and attributed as the canon is.

mod read;
mod subtitles;
#[cfg(test)]
mod tests;

pub use read::{from_html, from_paragraphs, from_text};
pub use subtitles::from_subtitles;

use super::{Canon, CanonError, Line, anchored, read_document};
use crate::front::frontmatter::{eol_of, field, quote, split};
use crate::roots::root_header::RootHeader;

/// The folder of the work that holds its material.
pub const FOLDER: &str = "material";

/// The most a file may weigh to be added: it is held whole in memory to be read. Over 100 MB it is kept in the work all
/// the same, and only stays out of the copy in the cloud.
pub const MAX_BYTES: usize = 500 * 1024 * 1024;

/// The front matter keys of a thing.
const KIND: &str = "x-vivarium-kind";
const ADDED: &str = "x-vivarium-added";
const ORIGIN: &str = "x-vivarium-origin";
const MEDIA: &str = "x-vivarium-media";
const PAGES: &str = "x-vivarium-pages";
const UNDERLINED: &str = "x-vivarium-underlined";

/// What a thing is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// Words with who says them, asked and answered.
    Interview,
    /// Words with when they are said.
    Transcript,
    /// Pages or paragraphs to read.
    Document,
    /// The text of a web page on the day it was kept.
    Web,
    /// A picture.
    Image,
}

impl Kind {
    const ALL: [(Self, &str); 5] = [
        (Self::Interview, "interview"),
        (Self::Transcript, "transcript"),
        (Self::Document, "document"),
        (Self::Web, "web"),
        (Self::Image, "image"),
    ];

    /// The word the file writes.
    #[must_use]
    pub fn key(self) -> &'static str {
        Self::ALL
            .iter()
            .find(|(kind, _)| *kind == self)
            .map_or("document", |(_, key)| key)
    }

    fn of(key: &str) -> Self {
        Self::ALL
            .iter()
            .find(|(_, known)| *known == key)
            .map_or(Self::Document, |(kind, _)| *kind)
    }
}

/// One thing a material says, in order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Block {
    /// A heading: a page of a PDF, a section.
    Heading(String),
    /// A line of speech or a paragraph.
    Line {
        /// When it is said.
        time: Option<String>,
        /// Who says it.
        speaker: Option<String>,
        /// To whom, when the line marks it.
        addressee: Option<String>,
        /// What it says.
        text: String,
    },
}

/// A thing to write.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Thing {
    /// What it is.
    pub kind: Kind,
    /// Its title.
    pub title: String,
    /// The day it was added.
    pub added: String,
    /// Where it came from: a file's name or a link.
    pub origin: String,
    /// Its picture or file, relative to the Markdown file.
    pub media: Option<String>,
    /// The pictures of a set after the first, which is `media`.
    pub more: Vec<String>,
    /// How many pages it has.
    pub pages: Option<usize>,
    /// What it says.
    pub blocks: Vec<Block>,
}

/// The front matter of a thing, read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Facts {
    /// What it is.
    pub kind: Kind,
    /// The day it was added.
    pub added: Option<String>,
    /// Where it came from.
    pub origin: Option<String>,
    /// Its picture or file, relative to the Markdown file.
    pub media: Option<String>,
    /// How many pages it has.
    pub pages: Option<usize>,
    /// The anchors of the lines the author underlined.
    pub underlined: Vec<String>,
    /// The pictures it shows, in the order the file has them.
    pub pictures: Vec<String>,
}

/// Reads a thing as the canon is read.
#[must_use]
pub fn parse(source: &str) -> Canon {
    read_document(source, true)
}

/// Reads what a thing says of itself.
#[must_use]
pub fn facts(source: &str) -> Facts {
    let front = split(source).front;
    let text = |key: &str| field(front, key).filter(|found| !found.is_empty());
    Facts {
        kind: Kind::of(&text(KIND).unwrap_or_default()),
        added: text(ADDED),
        origin: text(ORIGIN),
        media: text(MEDIA),
        pages: text(PAGES).and_then(|count| count.parse().ok()),
        underlined: text(UNDERLINED)
            .map(|held| held.split_whitespace().map(str::to_owned).collect())
            .unwrap_or_default(),
        pictures: source.lines().filter_map(picture).collect(),
    }
}

/// The file a line that is only a picture shows.
fn picture(line: &str) -> Option<String> {
    let link = line.trim_end().strip_prefix("![](")?.strip_suffix(')')?;
    Some(link.to_owned())
}

/// Whether the author keeps a thing from the assistants, with the mark a root has for it. A header that
/// cannot be read cannot say it may go, so it does not.
#[must_use]
pub fn kept_back(source: &str) -> bool {
    RootHeader::read(split(source).front).is_none_or(|header| header.context() == "never")
}

/// `new`, a thing written again, with every entry of the header of `old` that Vivarium does not write,
/// so that what the author added there stays.
#[must_use]
pub fn keeping_entries(old: &str, new: &str) -> String {
    let mut theirs = String::new();
    let mut keeping = false;
    for line in split(old).front.split_inclusive('\n') {
        if line.trim_end() == "---" {
            continue;
        }
        if !line.starts_with([' ', '\t', '-']) {
            let key = line.split(':').next().unwrap_or_default();
            keeping = ![
                "type", "title", KIND, ADDED, ORIGIN, MEDIA, PAGES, UNDERLINED,
            ]
            .contains(&key);
        }
        if keeping {
            theirs.push_str(line);
        }
    }
    match new
        .strip_prefix("---\n")
        .and_then(|rest| rest.split_once("\n---\n"))
    {
        Some((front, body)) => format!("---\n{front}\n{theirs}---\n{body}"),
        None => new.to_owned(),
    }
}

/// The Markdown of a new thing.
#[must_use]
pub fn compose(thing: &Thing) -> String {
    let title = one_line(&thing.title);
    let link = thing.media.as_deref().and_then(destination);
    let mut out = format!(
        "---\ntype: Material\ntitle: {}\n{KIND}: {}\n{ADDED}: {}\n{ORIGIN}: {}\n",
        quote(&title),
        thing.kind.key(),
        quote(&thing.added),
        quote(&one_line(&thing.origin)),
    );
    if let (Some(media), Some(_)) = (&thing.media, &link) {
        out.push_str(&format!("{MEDIA}: {}\n", quote(media)));
    }
    if let Some(pages) = thing.pages {
        out.push_str(&format!("{PAGES}: {pages}\n"));
    }
    out.push_str(&format!("---\n\n# {}\n", escape(&title)));
    if thing.kind == Kind::Image {
        for link in link
            .into_iter()
            .chain(thing.more.iter().filter_map(|more| destination(more)))
        {
            out.push_str(&format!("\n![]({link})\n"));
        }
    }
    write_blocks(&mut out, &thing.blocks);
    out
}

/// A file beside the thing as a link's destination: only a relative path that stays below, with what
/// would end or break the link percent-encoded.
fn destination(media: &str) -> Option<String> {
    let relative = !media.is_empty()
        && !media.starts_with('/')
        && !media.contains(':')
        && !media.chars().any(char::is_control)
        && media.split('/').all(|part| part != "..");
    relative.then(|| {
        media
            .chars()
            .map(|c| match c {
                ' ' | '(' | ')' | '<' | '>' | '\\' | '%' => format!("%{:02X}", u32::from(c)),
                other => other.to_string(),
            })
            .collect()
    })
}

/// Who speaks and to whom, as a line opens: the names are words, never markup.
fn head(speaker: Option<&str>, addressee: Option<&str>) -> String {
    let name = |name: Option<&str>| name.map(one_line).filter(|name| !name.is_empty());
    match (name(speaker), name(addressee)) {
        (Some(speaker), Some(addressee)) => {
            format!("**{}** → **{}**: ", escape(&speaker), escape(&addressee))
        }
        (Some(speaker), None) => format!("**{}**: ", escape(&speaker)),
        _ => String::new(),
    }
}

/// The name up to the `**` that closes it, passing over what is escaped, and what follows.
fn closing(text: &str) -> Option<(&str, &str)> {
    let mut escaped = false;
    for (at, character) in text.char_indices() {
        if escaped {
            escaped = false;
        } else if character == '\\' {
            escaped = true;
        } else if text[at..].starts_with("**") {
            return Some((&text[..at], &text[at + 2..]));
        }
    }
    None
}

/// The head of a line, apart from its words, which are left as written.
fn split_head(body: &str) -> (Option<&str>, Option<&str>, &str) {
    let none = (None, None, body);
    let Some((speaker, after)) = body.strip_prefix("**").and_then(closing) else {
        return none;
    };
    if let Some(words) = after.strip_prefix(": ") {
        return (Some(speaker), None, words);
    }
    let named = after
        .strip_prefix(" → **")
        .and_then(closing)
        .and_then(|(addressee, rest)| Some((addressee, rest.strip_prefix(": ")?)));
    match named {
        Some((addressee, words)) => (Some(speaker), Some(addressee), words),
        None => none,
    }
}

fn write_blocks(out: &mut String, blocks: &[Block]) {
    let (mut headings, mut lines) = (0, 0);
    for block in blocks {
        match block {
            Block::Heading(text) => {
                headings += 1;
                out.push_str(&format!(
                    "\n## {} ^s{headings:03}\n",
                    escape(&one_line(text))
                ));
            }
            Block::Line {
                time,
                speaker,
                addressee,
                text,
            } => {
                lines += 1;
                let time = time.as_ref().map(|at| format!("[{at}] "));
                out.push_str(&format!(
                    "\n{}{}{} ^l{lines:04}\n",
                    time.unwrap_or_default(),
                    head(speaker.as_deref(), addressee.as_deref()),
                    escape_line(&one_line(text))
                ));
            }
        }
    }
}

fn one_line(text: &str) -> String {
    super::squeeze(text)
}

/// Text from outside, written so that Markdown reads it as words: no link, picture, tag or emphasis forms.
fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for character in text.chars() {
        if "\\`*_[]<>|^&".contains(character) {
            out.push('\\');
        }
        out.push(character);
    }
    out
}

/// A line, whose first mark may also be read as a heading, a list or a quote.
fn escape_line(text: &str) -> String {
    let text = escape(text);
    let digits = text.chars().take_while(char::is_ascii_digit).count();
    if digits > 0 && text[digits..].starts_with(['.', ')']) {
        let (number, rest) = text.split_at(digits);
        return format!("{number}\\{rest}");
    }
    if text.starts_with(['#', '-', '+', '=', '~']) {
        format!("\\{text}")
    } else {
        text
    }
}

pub(super) fn unescape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut characters = text.chars().peekable();
    while let Some(character) = characters.next() {
        let escaped = (character == '\\')
            .then(|| characters.next_if(char::is_ascii_punctuation))
            .flatten();
        out.push(escaped.unwrap_or(character));
    }
    out
}

/// The time a line opens with, `[m:ss]` or `[h:mm:ss]`, and what follows it.
fn timed(body: &str) -> Option<(&str, &str)> {
    let (time, rest) = body.strip_prefix('[')?.split_once("] ")?;
    is_time(time).then_some((time, rest))
}

fn is_time(text: &str) -> bool {
    let parts: Vec<&str> = text.split(':').collect();
    (2..=3).contains(&parts.len())
        && parts
            .iter()
            .all(|part| (1..=3).contains(&part.len()) && part.chars().all(|c| c.is_ascii_digit()))
}

/// A canon line read again as a line of material: its time apart and its marks unescaped.
pub(super) fn read_line(line: Line, source: &str) -> Line {
    let body = anchored(source, 'l').map_or(source, |(body, _)| body);
    let (time, rest) = match timed(body) {
        Some((time, rest)) => (Some(time.to_owned()), rest),
        None => (None, body),
    };
    let (speaker, addressee, words) = split_head(rest);
    Line {
        speaker: speaker.map(unescape),
        addressee: addressee.map(unescape),
        text: unescape(words),
        time,
        ..line
    }
}

/// The document with who speaks one line set: only the line's head is written again, its time kept and its
/// words left byte for byte.
///
/// # Errors
/// If the document has no such line or an addressee comes without a speaker.
pub fn attribute(
    source: &str,
    id: &str,
    speaker: Option<&str>,
    addressee: Option<&str>,
) -> Result<String, CanonError> {
    let named = |name: Option<&str>| name.is_some_and(|name| !name.trim().is_empty());
    if !named(speaker) && named(addressee) {
        return Err(CanonError::AddresseeWithoutSpeaker);
    }
    let mut out = String::with_capacity(source.len() + 64);
    let mut found = false;
    for text in source.split_inclusive('\n') {
        let body = text.trim_end_matches(['\r', '\n']);
        let Some((held, _)) = anchored(body, 'l').filter(|(_, own)| *own == id) else {
            out.push_str(text);
            continue;
        };
        found = true;
        let (time, rest) = match timed(held) {
            Some((time, rest)) => (format!("[{time}] "), rest),
            None => (String::new(), held),
        };
        let (_, _, words) = split_head(rest);
        out.push_str(&format!("{time}{}{words} ^{id}", head(speaker, addressee)));
        out.push_str(&text[body.len()..]);
    }
    if found {
        Ok(out)
    } else {
        Err(CanonError::NoSuchLine(id.to_owned()))
    }
}

/// The document with the underlining of one line set.
#[must_use]
pub fn underline(source: &str, id: &str, on: bool) -> String {
    let mut held = facts(source).underlined;
    held.retain(|anchor| anchor != id);
    if on {
        held.push(id.to_owned());
    }
    held.sort();
    let parts = split(source);
    let mut front: String = parts
        .front
        .split_inclusive('\n')
        .filter(|line| !line.starts_with(&format!("{UNDERLINED}:")))
        .collect();
    if !held.is_empty() && !front.is_empty() {
        let added = format!("{UNDERLINED}: {}{}", quote(&held.join(" ")), eol_of(&front));
        let closing = front.trim_end().rfind('\n').map_or(0, |at| at + 1);
        front.insert_str(closing, &added);
    }
    format!("{}{front}{}", parts.bom, parts.body)
}
