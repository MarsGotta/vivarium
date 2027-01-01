//! The material of a work: what the author consults to write, one Markdown file per thing in `material/`,
//! with its picture or file beside it. Every write goes through the store; what a file or a web page holds
//! is untrusted and is only ever kept as words.

pub(crate) mod api;
pub(crate) mod canon;
mod usage;
mod web;

pub(crate) use usage::{remove, restore, usage};
pub(crate) use web::{Fetched, Page, fetch, openable};

use std::path::{Path, PathBuf};

use serde::Serialize;
use ts_rs::{Config, TS};
use vivarium_core::material::{self, Block, Kind, Thing};

use crate::base::error::EngineError;
use crate::base::trouble_log::Heeded;
use crate::store::{self, Directory, Store};

/// Whether a path names a thing of the material as Vivarium names them: `…/material/<day>-<n>.md`. A link to
/// one that is not there is what removing it left, on this computer or another, and not a fault to report.
pub(crate) fn names_a_thing(path: &Path) -> bool {
    let made_here =
        |stem: &str| stem.len() > 11 && stem.bytes().all(|b| b.is_ascii_digit() || b == b'-');
    path.extension().is_some_and(|extension| extension == "md")
        && path.parent().and_then(Path::file_name) == Some(material::FOLDER.as_ref())
        && path
            .file_stem()
            .and_then(|stem| stem.to_str())
            .is_some_and(made_here)
}

/// The most pages of a PDF that are read.
const MOST_PAGES: usize = 2000;

/// What a file or a link would be, before it is added.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct MaterialPreview {
    /// «interview», «transcript», «document», «web» or «image».
    pub kind: String,
    /// How long it lasts, when its lines say when.
    pub minutes: Option<u32>,
    /// How many people speak in it.
    pub speakers: u32,
}

/// One place of the work where a thing is used.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct MaterialUse {
    /// The file that uses it, inside the work.
    pub id: String,
    /// Whether it is a root.
    pub root: bool,
    /// What it is called.
    pub title: String,
    /// How many quotes of it that file holds.
    pub quotes: u32,
    /// How many of its data name it as their source.
    pub facts: u32,
}

pub(crate) fn declarations(cfg: &Config) -> [String; 2] {
    [MaterialPreview::decl(cfg), MaterialUse::decl(cfg)]
}

/// What a chosen file holds, ready to be written.
struct Read {
    kind: Kind,
    title: Option<String>,
    blocks: Vec<Block>,
    /// The bytes kept beside the file, and the extension they are kept under.
    media: Option<(&'static str, Vec<u8>)>,
    pages: Option<usize>,
}

fn unreadable(name: &str) -> EngineError {
    EngineError::Invalid(format!("{name} cannot be read"))
}

fn extension(name: &str) -> String {
    Path::new(name)
        .extension()
        .and_then(|found| found.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase()
}

/// The picture extensions kept, each with the bytes its files open with.
const PICTURES: [(&str, &str, &[u8]); 5] = [
    ("png", "png", b"\x89PNG"),
    ("jpg", "jpg", b"\xff\xd8\xff"),
    ("jpeg", "jpg", b"\xff\xd8\xff"),
    ("gif", "gif", b"GIF8"),
    ("webp", "webp", b"RIFF"),
];

/// How far into a file the mark of a PDF may stand.
pub(crate) const OPENING: usize = 1024;

/// Whether a kept file may be shown by what draws files: a PDF by the mark within its first bytes, or a picture by its signature,
/// and named as one of those, because what draws it goes by the name. The file came from outside, so nothing else is taken for it:
/// a page or a drawing with scripts stays closed, whatever its header calls it.
pub(crate) fn may_be_opened(name: &str, start: &[u8]) -> bool {
    let asked = extension(name);
    if asked == "pdf" {
        return start.windows(5).any(|window| window == b"%PDF-");
    }
    PICTURES.iter().any(|(known, ..)| *known == asked)
        && PICTURES
            .iter()
            .any(|(.., signature)| start.starts_with(signature))
}

fn read_picture(name: &str, bytes: &[u8]) -> Option<Read> {
    let asked = extension(name);
    let (_, kept, start) = PICTURES.iter().find(|(known, ..)| *known == asked)?;
    bytes.starts_with(start).then(|| Read {
        kind: Kind::Image,
        title: None,
        blocks: Vec::new(),
        media: Some((kept, bytes.to_vec())),
        pages: None,
    })
}

/// A PDF, with the text of each of its pages as macOS read it.
fn read_pdf(bytes: &[u8], pages: &[String]) -> Read {
    let mut blocks = Vec::new();
    for (at, text) in pages.iter().take(MOST_PAGES).enumerate() {
        let lines: Vec<String> = text.lines().map(str::to_owned).collect();
        blocks.push(Block::Heading(format!("Página {}", at + 1)));
        blocks.extend(material::from_paragraphs(&lines));
    }
    Read {
        kind: Kind::Document,
        title: None,
        blocks,
        media: Some(("pdf", bytes.to_vec())),
        pages: Some(pages.len()),
    }
}

/// The extension the file of a text is kept under, as it came: Markdown as plain text, so that nothing
/// reads it as a file of the work.
fn original(name: &str) -> &'static str {
    match extension(name).as_str() {
        "srt" => "srt",
        "vtt" => "vtt",
        "html" | "htm" => "html",
        _ => "txt",
    }
}

fn read_words(name: &str, text: &str) -> Option<Read> {
    let (title, kind, blocks) = match extension(name).as_str() {
        "srt" | "vtt" => {
            let blocks = material::from_subtitles(text);
            let spoken = blocks.iter().any(|block| {
                matches!(
                    block,
                    Block::Line {
                        speaker: Some(_),
                        ..
                    }
                )
            });
            let kind = if spoken {
                Kind::Interview
            } else {
                Kind::Transcript
            };
            (None, kind, blocks)
        }
        "html" | "htm" => material::from_html(text),
        "txt" | "md" | "markdown" => {
            let (kind, blocks) = material::from_text(text);
            (None, kind, blocks)
        }
        _ => return None,
    };
    let says = blocks
        .iter()
        .any(|block| matches!(block, Block::Line { .. }));
    says.then_some(Read {
        kind,
        title,
        blocks,
        media: None,
        pages: None,
    })
}

/// Reads a file the author chose. `pages` is the text of a PDF, which only the app can read.
fn read_file(name: &str, bytes: &[u8], pages: Option<&[String]>) -> Result<Read, EngineError> {
    let found = match (extension(name).as_str(), pages) {
        ("pdf", Some(pages)) if !pages.is_empty() => Some(read_pdf(bytes, pages)),
        ("pdf", _) => None,
        _ => read_picture(name, bytes).or_else(|| {
            let text = std::str::from_utf8(bytes).ok()?;
            let read = read_words(name, text.strip_prefix('\u{feff}').unwrap_or(text))?;
            Some(Read {
                media: Some((original(name), bytes.to_vec())),
                ..read
            })
        }),
    };
    found.ok_or_else(|| unreadable(name))
}

fn count(number: usize) -> u32 {
    u32::try_from(number).unwrap_or(u32::MAX)
}

/// The whole minutes the last time said reaches.
pub(crate) fn minutes(time: &str) -> u32 {
    let seconds = time.split(':').fold(0_u32, |sum, part| {
        sum * 60 + part.parse::<u32>().unwrap_or(0)
    });
    seconds.div_ceil(60).max(1)
}

/// What a file would be, without adding it.
pub(crate) fn preview(
    name: &str,
    bytes: &[u8],
    pages: Option<&[String]>,
) -> Result<MaterialPreview, EngineError> {
    let read = read_file(name, bytes, pages)?;
    let mut speakers = std::collections::BTreeSet::new();
    let mut last = None;
    for block in &read.blocks {
        if let Block::Line { time, speaker, .. } = block {
            speakers.extend(speaker.as_deref());
            last = time.as_deref().or(last);
        }
    }
    Ok(MaterialPreview {
        kind: read.kind.key().to_owned(),
        minutes: last.map(minutes),
        speakers: count(speakers.len()),
    })
}

/// A name in `material/` that nothing holds or still says: the day and a number, never a title or a file's name.
fn free_stem(work: &Directory, day: &str) -> Result<String, EngineError> {
    let left = usage::names_left(work);
    for number in 1..10_000 {
        let stem = format!("{day}-{number}");
        let taken = left.contains(&stem)
            || work.has_name(&folder().join(format!("{stem}.md")))?
            || work.has_name(&folder().join(format!("{stem}.assets")))?;
        if !taken {
            return Ok(stem);
        }
    }
    Err(EngineError::FolderTaken)
}

fn folder() -> &'static Path {
    Path::new(material::FOLDER)
}

/// What was copied for a thing that was not written does not stay behind.
fn discard(store: &mut Store, work: &Directory, kept: &[(PathBuf, String)]) {
    for (path, hash) in kept {
        store
            .discard_inside(work, path, hash)
            .noted("material", "not-discarded");
    }
}

/// Writes a new thing: its files beside it first, so that nothing is added by halves.
fn write(
    store: &mut Store,
    work: &Directory,
    mut thing: Thing,
    media: Vec<(&str, Vec<u8>)>,
) -> Result<String, EngineError> {
    let stem = free_stem(work, &thing.added)?;
    let mut kept: Vec<(PathBuf, String)> = Vec::new();
    for (number, (extension, bytes)) in (1..).zip(media) {
        let file = if number == 1 {
            format!("{stem}.{extension}")
        } else {
            format!("{stem}-{number}.{extension}")
        };
        let relative = format!("{stem}.assets/{file}");
        let at = folder().join(&relative);
        if let Err(error) = store.create_inside(work, &at, &bytes, true) {
            discard(store, work, &kept);
            return Err(error.into());
        }
        kept.push((at, store::hash(&bytes)));
        match thing.media {
            None => thing.media = Some(relative),
            Some(_) => thing.more.push(relative),
        }
    }
    let id = format!("{stem}.md");
    let text = material::compose(&thing);
    if let Err(error) = store.create_inside(work, &folder().join(&id), text.as_bytes(), true) {
        discard(store, work, &kept);
        return Err(error.into());
    }
    Ok(format!("{}/{id}", material::FOLDER))
}

fn title_of(name: &str) -> String {
    Path::new(name)
        .file_stem()
        .and_then(|stem| stem.to_str())
        .unwrap_or(name)
        .replace(['-', '_'], " ")
}

/// Adds a file the author chose.
pub(crate) fn add_file(
    store: &mut Store,
    work: &Directory,
    name: &str,
    bytes: &[u8],
    pages: Option<&[String]>,
    day: &str,
) -> Result<String, EngineError> {
    let read = read_file(name, bytes, pages)?;
    let thing = Thing {
        kind: read.kind,
        title: read.title.unwrap_or_else(|| title_of(name)),
        added: day.to_owned(),
        origin: name.to_owned(),
        media: None,
        more: Vec::new(),
        pages: read.pages,
        blocks: read.blocks,
    };
    write(store, work, thing, read.media.into_iter().collect())
}

/// One stretch of an interview as it was written: when it begins, as `m:ss`, and what is said.
#[derive(Debug, Clone, PartialEq, Eq, serde::Deserialize)]
pub struct Spoken {
    /// When it begins, when it is known.
    pub time: Option<String>,
    /// What is said.
    pub text: String,
}

/// An interview recorded on a device: who speaks, what was written of it and its sound.
pub(crate) fn add_recording(
    store: &mut Store,
    work: &Directory,
    who: &str,
    lines: &[Spoken],
    sound: &[u8],
    day: &str,
) -> Result<String, EngineError> {
    // An MPEG-4 file says its kind in its first box.
    if sound.get(4..8) != Some(b"ftyp") {
        return Err(unreadable("m4a"));
    }
    let who = who.trim();
    let speaker = (!who.is_empty()).then(|| who.to_owned());
    let title = speaker.clone().unwrap_or_else(|| "Entrevista".to_owned());
    let blocks = lines.iter().map(|line| Block::Line {
        time: line.time.clone(),
        speaker: speaker.clone(),
        addressee: None,
        text: line.text.clone(),
    });
    let thing = Thing {
        kind: Kind::Interview,
        title: title.clone(),
        added: day.to_owned(),
        origin: title,
        media: None,
        more: Vec::new(),
        pages: None,
        blocks: blocks.collect(),
    };
    write(store, work, thing, vec![("m4a", sound.to_vec())])
}

/// Adds several pictures chosen together as one thing under one title; all of them or none.
pub(crate) fn add_pictures(
    store: &mut Store,
    work: &Directory,
    title: &str,
    files: &[(String, Vec<u8>)],
    day: &str,
) -> Result<String, EngineError> {
    let mut media = Vec::new();
    for (name, bytes) in files {
        let read = read_picture(name, bytes).ok_or_else(|| unreadable(name))?;
        media.extend(read.media);
    }
    if media.is_empty() {
        return Err(unreadable(title));
    }
    let thing = Thing {
        kind: Kind::Image,
        title: title.to_owned(),
        added: day.to_owned(),
        origin: files
            .first()
            .map(|(name, _)| name.clone())
            .unwrap_or_default(),
        media: None,
        more: Vec::new(),
        pages: None,
        blocks: Vec::new(),
    };
    write(store, work, thing, media)
}

fn web_thing(link: &str, page: Option<Page>, day: &str) -> Thing {
    let (title, paragraphs) = page.map_or((None, Vec::new()), |page| (page.title, page.paragraphs));
    Thing {
        kind: Kind::Web,
        title: title.unwrap_or_else(|| web::host(link).unwrap_or_else(|| link.to_owned())),
        added: day.to_owned(),
        origin: link.to_owned(),
        media: None,
        more: Vec::new(),
        pages: None,
        blocks: material::from_paragraphs(&paragraphs),
    }
}

/// Adds a web page: with its text, or with its link alone when there was no connection.
pub(crate) fn add_link(
    store: &mut Store,
    work: &Directory,
    link: &str,
    page: Option<Page>,
    day: &str,
) -> Result<String, EngineError> {
    write(store, work, web_thing(link, page, day), Vec::new())
}

/// Keeps a web page again, over the text kept before, which stays in the versions.
pub(crate) fn keep_again(
    store: &mut Store,
    work: &Directory,
    id: &str,
    page: Page,
    day: &str,
) -> Result<(), EngineError> {
    let path = canon::path_of(id)?;
    let current = work.read(&path)?;
    let held = std::str::from_utf8(&current).map_err(|_| unreadable(id))?;
    let link = material::facts(held).origin.ok_or_else(|| unreadable(id))?;
    let mut thing = web_thing(&link, Some(page), day);
    let title = material::parse(held).title;
    if !title.is_empty() {
        thing.title = title;
    }
    let text = material::keeping_entries(held, &material::compose(&thing));
    store.write_inside(work, &path, text.as_bytes(), &store::hash(&current))?;
    Ok(())
}

/// Underlines a line, or takes the underlining away.
pub(crate) fn underline(
    store: &mut Store,
    work: &Directory,
    id: &str,
    line: &str,
    on: bool,
) -> Result<(), EngineError> {
    let path = canon::path_of(id)?;
    let current = work.read(&path)?;
    let text = std::str::from_utf8(&current).map_err(|_| unreadable(id))?;
    let changed = material::underline(text, line, on);
    store.write_inside(work, &path, changed.as_bytes(), &store::hash(&current))?;
    Ok(())
}

/// The file kept beside a thing, inside the work.
pub(crate) fn media_of(id: &str, media: &str) -> Option<String> {
    let stem = id.strip_suffix(".md")?.strip_prefix("material/")?;
    let file = media.strip_prefix(&format!("{stem}.assets/"))?;
    let plain = !file.starts_with('.') && !file.contains(['/', '\\']);
    plain.then(|| format!("{}/{media}", material::FOLDER))
}
