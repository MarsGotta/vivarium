//! Canon: what a work is built upon and must not contradict, kept as Markdown with a stable anchor on
//! every line. A transcript becomes a canon document; each line says who speaks and to whom when it can,
//! each scene and episode is a heading, and a search answers «who said what to whom, and where».
//!
//! A canon line is one paragraph ending in its anchor: `**NAME** → **OTHER**: words ^l0001`, or the
//! words alone when nobody is marked. Anchors never change once made, so a reference to a line lasts.

pub mod material;
mod search;
mod transcript;

use crate::front::frontmatter::quote;
use crate::front::frontmatter::{field, split};
use transcript::{Marked, Piece, mark, squeeze};

pub use search::{Query, lines_of, search};

/// The folder of the work that holds canon documents.
pub const FOLDER: &str = "canon";

/// What a source is written in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Format {
    /// An HTML page.
    Html,
    /// Plain text or Markdown.
    Text,
}

impl Format {
    /// The format a file name says, or `None` for a file that is not a transcript.
    #[must_use]
    pub fn of(name: &str) -> Option<Self> {
        let name = name.to_lowercase();
        if name.ends_with(".html") || name.ends_with(".htm") {
            Some(Self::Html)
        } else if name.ends_with(".txt") || name.ends_with(".md") || name.ends_with(".markdown") {
            Some(Self::Text)
        } else {
            None
        }
    }
}

/// Why a canon edit cannot be made.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum CanonError {
    /// The document has no such line.
    #[error("there is no line {0} in the canon")]
    NoSuchLine(String),
    /// An addressee needs a speaker.
    #[error("an addressee needs a speaker")]
    AddresseeWithoutSpeaker,
}

/// A transcript made into a canon document.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Imported {
    /// The Markdown of the document.
    pub markdown: String,
    /// How many lines it holds.
    pub lines: usize,
    /// How many of them mark who speaks.
    pub attributed: usize,
    /// How many scenes and episodes it has.
    pub scenes: usize,
}

/// A heading of the document: an episode (level 2) or a scene (level 3).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Scene {
    /// Its anchor.
    pub id: String,
    /// Its title.
    pub title: String,
    /// 2 for an episode, 3 for a scene.
    pub level: u8,
    /// The position of the episode it belongs to, for a scene.
    pub episode: Option<usize>,
}

/// One line of a canon document.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Line {
    /// Its anchor.
    pub id: String,
    /// The position of the scene or episode it is in, when it is in one.
    pub scene: Option<usize>,
    /// Who speaks, when known.
    pub speaker: Option<String>,
    /// Whom they speak to, when known.
    pub addressee: Option<String>,
    /// What is said.
    pub text: String,
    /// When it is said, in a thing of the material: «03:14».
    pub time: Option<String>,
    /// Its line in the file, from 1.
    pub at: usize,
}

/// A canon document read.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Canon {
    /// Whether it is a thing of the material, whose lines may open with their time and escape their marks.
    timed: bool,
    /// Its title.
    pub title: String,
    /// Where it came from, as the author's folder names it.
    pub source: Option<String>,
    /// Its scenes and episodes, in order.
    pub scenes: Vec<Scene>,
    /// Its lines, in order.
    pub lines: Vec<Line>,
}

impl Canon {
    /// The episode a line is in, and the scene when it is in one.
    #[must_use]
    pub fn place(&self, line: &Line) -> (Option<&Scene>, Option<&Scene>) {
        let Some(scene) = line.scene.and_then(|at| self.scenes.get(at)) else {
            return (None, None);
        };
        match scene.episode.and_then(|at| self.scenes.get(at)) {
            Some(episode) => (Some(episode), Some(scene)),
            None => (Some(scene), None),
        }
    }
}

/// Makes a canon document of a transcript. `title` falls back to the page's own.
#[must_use]
pub fn import(input: &str, format: Format, title: &str, source: Option<&str>) -> Imported {
    let (own, pieces) = match format {
        Format::Html => transcript::from_html(input),
        Format::Text => (None, transcript::from_text(input)),
    };
    let title = if title.trim().is_empty() {
        own.unwrap_or_else(|| "Canon".to_owned())
    } else {
        squeeze(title)
    };
    let mut writer = Writer::new(&title, source);
    for piece in pieces {
        writer.piece(piece);
    }
    writer.done()
}

struct Writer {
    out: String,
    lines: usize,
    attributed: usize,
    scenes: usize,
    sections: usize,
}

impl Writer {
    fn new(title: &str, source: Option<&str>) -> Self {
        let mut out = format!("---\ntype: canon\ntitle: {}\n", quote(title));
        if let Some(source) = source {
            out.push_str(&format!("source: {}\n", quote(source)));
        }
        out.push_str(&format!("---\n\n# {title}\n"));
        Self {
            out,
            lines: 0,
            attributed: 0,
            scenes: 0,
            sections: 0,
        }
    }

    fn piece(&mut self, piece: Piece) {
        match piece {
            Piece::Heading { level, text } if level <= 2 => {
                self.sections = 0;
                self.heading(2, &text);
            }
            Piece::Heading { text, .. } => self.heading(3, &text),
            Piece::Break => {
                self.sections += 1;
                self.heading(3, &format!("Sección {}", self.sections + 1));
            }
            Piece::Line(text) => self.line(&text),
        }
    }

    fn heading(&mut self, level: usize, text: &str) {
        self.scenes += 1;
        self.out.push_str(&format!(
            "\n{} {} ^s{:03}\n",
            "#".repeat(level),
            text,
            self.scenes
        ));
    }

    fn line(&mut self, text: &str) {
        self.lines += 1;
        let (speaker, addressee, words) = match mark(text) {
            Some(Marked {
                speaker,
                addressee,
                text,
            }) => {
                self.attributed += 1;
                (Some(speaker), addressee, text)
            }
            None => (None, None, text.to_owned()),
        };
        let id = format!("l{:04}", self.lines);
        self.out.push('\n');
        self.out.push_str(&render_line(
            &id,
            speaker.as_deref(),
            addressee.as_deref(),
            &words,
        ));
    }

    fn done(self) -> Imported {
        Imported {
            markdown: self.out,
            lines: self.lines,
            attributed: self.attributed,
            scenes: self.scenes,
        }
    }
}

/// A line as the document writes it, with its end of line.
fn render_line(id: &str, speaker: Option<&str>, addressee: Option<&str>, text: &str) -> String {
    let words = escape_start(text);
    let head = match (speaker.and_then(clean), addressee.and_then(clean)) {
        (Some(speaker), Some(addressee)) => format!("**{speaker}** → **{addressee}**: "),
        (Some(speaker), None) => format!("**{speaker}**: "),
        _ => String::new(),
    };
    format!("{head}{words} ^{id}\n")
}

/// A name that the document can hold: no emphasis marks, no new lines.
fn clean(name: &str) -> Option<String> {
    let name = squeeze(&name.replace('*', ""));
    (!name.is_empty()).then_some(name)
}

/// Words that start like Markdown syntax are written with the first mark escaped.
fn escape_start(text: &str) -> String {
    let first = text.chars().next();
    let digits = text.chars().take_while(char::is_ascii_digit).count();
    let numbered = digits > 0 && text[digits..].starts_with(['.', ')']);
    if numbered || first.is_some_and(|c| "#>-+*|\\_`".contains(c)) {
        format!("\\{text}")
    } else {
        text.to_owned()
    }
}

fn unescape_start(text: &str) -> &str {
    text.strip_prefix('\\').unwrap_or(text)
}

/// The text of a paragraph without its anchor, and the anchor, when it ends in one of kind `kind`.
fn anchored(paragraph: &str, kind: char) -> Option<(&str, &str)> {
    let (text, id) = paragraph.trim_end().rsplit_once(" ^")?;
    let digits = id.strip_prefix(kind)?;
    (!digits.is_empty() && digits.chars().all(|c| c.is_ascii_digit())).then_some((text, id))
}

/// What a document says outside its title, its headings and its lines: the paragraphs the author writes
/// there herself, and what a picture says of itself.
#[must_use]
pub fn notes(source: &str) -> Vec<String> {
    let mut notes = vec![String::new()];
    for text in split(source).body.lines() {
        // A picture's line is a path: only what she says it shows is words.
        let text = picture_words(text).unwrap_or(text);
        let apart = text.trim().is_empty()
            || text.starts_with("# ")
            || heading(text).is_some()
            || anchored(text, 'l').is_some();
        match notes.last_mut() {
            Some(last) if !apart => {
                if !last.is_empty() {
                    last.push('\n');
                }
                last.push_str(text);
            }
            _ => notes.push(String::new()),
        }
    }
    notes.retain(|note| !note.is_empty());
    notes
}

/// The words a line that is only a picture gives it, empty when it gives none.
fn picture_words(text: &str) -> Option<&str> {
    let rest = text.trim().strip_prefix("![")?.strip_suffix(')')?;
    rest.split_once("](").map(|(words, _)| words)
}

/// Reads a canon document.
#[must_use]
pub fn parse(source: &str) -> Canon {
    read_document(source, false)
}

fn read_document(source: &str, timed: bool) -> Canon {
    let parts = split(source);
    let mut canon = Canon {
        timed,
        title: field(parts.front, "title").unwrap_or_default(),
        source: field(parts.front, "source"),
        ..Canon::default()
    };
    let first = parts.bom.len() + parts.front.len();
    let mut offset = source[..first].matches('\n').count();
    for text in parts.body.lines() {
        offset += 1;
        canon.read(text, offset);
    }
    canon
}

impl Canon {
    fn read(&mut self, text: &str, at: usize) {
        if let Some(mut scene) = heading(text) {
            if self.timed {
                scene.title = material::unescape(&scene.title);
            }
            self.add_scene(scene);
        } else if let Some(line) = line(text, at, self.scenes.len().checked_sub(1)) {
            self.lines.push(if self.timed {
                material::read_line(line, text)
            } else {
                line
            });
        } else if let Some(title) = text.strip_prefix("# ").filter(|_| self.title.is_empty()) {
            title.trim().clone_into(&mut self.title);
        }
    }

    fn add_scene(&mut self, mut scene: Scene) {
        if scene.level == 3 {
            scene.episode = self.scenes.iter().rposition(|other| other.level == 2);
        }
        self.scenes.push(scene);
    }
}

fn heading(text: &str) -> Option<Scene> {
    let (level, rest) = if let Some(rest) = text.strip_prefix("### ") {
        (3, rest)
    } else {
        (2, text.strip_prefix("## ")?)
    };
    let (title, id) = anchored(rest, 's')?;
    Some(Scene {
        id: id.to_owned(),
        title: title.trim().to_owned(),
        level,
        episode: None,
    })
}

fn line(text: &str, at: usize, scene: Option<usize>) -> Option<Line> {
    let (body, id) = anchored(text, 'l')?;
    let (speaker, addressee, words) = speakers(body);
    Some(Line {
        id: id.to_owned(),
        scene,
        speaker,
        addressee,
        text: unescape_start(words).to_owned(),
        time: None,
        at,
    })
}

/// The speaker and the addressee a line's head names, and what remains.
fn speakers(body: &str) -> (Option<String>, Option<String>, &str) {
    let Some(rest) = body.strip_prefix("**") else {
        return (None, None, body);
    };
    let Some((speaker, after)) = rest.split_once("**") else {
        return (None, None, body);
    };
    if let Some(words) = after.strip_prefix(": ") {
        return (Some(speaker.to_owned()), None, words);
    }
    let named = after
        .strip_prefix(" → **")
        .and_then(|more| more.split_once("**: "));
    match named {
        Some((addressee, words)) => (Some(speaker.to_owned()), Some(addressee.to_owned()), words),
        None => (None, None, body),
    }
}

/// The document with the speaker and the addressee of one line set; `None` takes them away.
///
/// # Errors
/// If the document has no such line or an addressee comes without a speaker.
pub fn set_attribution(
    source: &str,
    id: &str,
    speaker: Option<&str>,
    addressee: Option<&str>,
) -> Result<String, CanonError> {
    if speaker.and_then(clean).is_none() && addressee.and_then(clean).is_some() {
        return Err(CanonError::AddresseeWithoutSpeaker);
    }
    let mut out = String::with_capacity(source.len() + 32);
    let mut found = false;
    for text in source.split_inclusive('\n') {
        let body = text.trim_end_matches(['\r', '\n']);
        let ending = &text[body.len()..];
        match anchored(body, 'l').filter(|(_, own)| *own == id) {
            Some((head, _)) => {
                found = true;
                let (_, _, words) = speakers(head);
                let line = render_line(id, speaker, addressee, unescape_start(words));
                out.push_str(line.trim_end_matches('\n'));
                out.push_str(if ending.is_empty() { "\n" } else { ending });
            }
            None => out.push_str(text),
        }
    }
    if found {
        Ok(out)
    } else {
        Err(CanonError::NoSuchLine(id.to_owned()))
    }
}

#[cfg(test)]
mod tests;
