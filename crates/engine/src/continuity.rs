//! The links of the author's own files that lead nowhere: a file that is not there, or a heading the
//! file has no more. It is deterministic and only reads: nothing is fixed, and nothing asks a model.
//!
//! The check covers the Markdown of the space (the works, the voice, the practice guide, the skills and
//! every other folder of the author's), and leaves out what is a historical copy, comes from the
//! app or is not Vivarium's to look after: the archive of each work, the versions made for reading,
//! the hidden folders, and the author's `redes/` and `marca/` folders, which stay outside Vivarium.

use std::collections::HashMap;
use std::ffi::OsString;
use std::path::{Component, Path, PathBuf};

use serde::Serialize;
use ts_rs::TS;
use vivarium_core::{
    Destination, RootHeader, destination, heading_anchors, names_a_heading, split, text_links,
};

use crate::decisions::PlaceKind;
use crate::migration::nfc;
use crate::store::Directory;
use crate::tree;

/// What is wrong with a link.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum LinkProblemKind {
    /// The file the link points at is not there.
    MissingFile,
    /// The file is there, and has no heading by that name.
    MissingHeading,
}

/// A link that leads nowhere, as the file writes it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct BrokenLink {
    /// What the link says.
    pub text: String,
    /// Where it points, exactly as written.
    pub target: String,
    /// What is wrong.
    pub kind: LinkProblemKind,
}

/// A file with links that lead nowhere.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct LinkFile {
    /// The work the file belongs to, when it belongs to one.
    pub work_id: Option<String>,
    /// The file's id in its work, or its path in the space when `kind` is `file`.
    pub id: String,
    /// What kind of place it is: it says how the screen opens it.
    pub kind: PlaceKind,
    /// The file's path in the space.
    pub name: String,
    /// What the file is called, for the author: its title, its first heading, or its name in words.
    pub title: String,
    /// Its broken links, in the order of the text.
    pub problems: Vec<BrokenLink>,
}

/// The folders that are not looked at, wherever they are.
const SKIPPED: [&str; 3] = ["archive", "node_modules", "target"];

/// The folders of the author's own that are not looked at when they sit at the top of the space: their
/// social-media and brand files keep their own folders, and Vivarium does not touch them.
const OUTSIDE: [&str; 2] = ["redes", "marca"];

/// The folder at the top of the space where the app puts what it exports (the versions made for
/// reading, what is made to paste on a website): it is not looked at.
const OUTPUT: &str = "output";

/// Everything the check learns about the space while it runs: which names are in each folder, and
/// the headings of each file it was asked about.
struct Space<'a> {
    directory: &'a Directory,
    folders: HashMap<PathBuf, Vec<(OsString, bool)>>,
    headings: HashMap<PathBuf, Option<Vec<String>>>,
}

impl<'a> Space<'a> {
    fn new(directory: &'a Directory) -> Self {
        Self {
            directory,
            folders: HashMap::new(),
            headings: HashMap::new(),
        }
    }

    fn names(&mut self, folder: &Path) -> &[(OsString, bool)] {
        self.folders
            .entry(folder.to_owned())
            .or_insert_with(|| self.directory.entries(folder).unwrap_or_default())
    }

    /// The file or folder at `path` as the disk names it, and whether it is a folder. Names are
    /// compared in their composed form, so an accent written one way finds the file written the other.
    fn locate(&mut self, path: &Path) -> Option<(PathBuf, bool)> {
        let mut found = PathBuf::new();
        let mut is_dir = true;
        for part in path.components() {
            let Component::Normal(wanted) = part else {
                return None;
            };
            if !is_dir {
                return None;
            }
            let wanted = nfc(&wanted.to_string_lossy());
            let (name, folder) = self
                .names(&found)
                .iter()
                .find(|(name, _)| nfc(&name.to_string_lossy()) == wanted)
                .map(|(name, folder)| (name.clone(), *folder))?;
            found.push(name);
            is_dir = folder;
        }
        Some((found, is_dir))
    }

    /// The headings a Markdown file answers to, or none when it cannot be read.
    fn headings_of(&mut self, path: &Path) -> Option<&[String]> {
        let directory = self.directory;
        self.headings
            .entry(path.to_owned())
            .or_insert_with(|| {
                let source = String::from_utf8(directory.read(path).ok()?).ok()?;
                let body = split(&source).body;
                let mut anchors = heading_anchors(body);
                // A line of a transcript or of the material is linked by its own anchor.
                anchors.extend(line_anchors(body));
                Some(anchors)
            })
            .as_deref()
    }
}

/// The `l0004` of every line that ends in `^l0004`.
fn line_anchors(body: &str) -> impl Iterator<Item = String> + '_ {
    body.lines().filter_map(|line| {
        let (_, anchor) = line.trim_end().rsplit_once(" ^")?;
        let digits = anchor.strip_prefix('l')?;
        (!digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit()))
            .then(|| anchor.to_owned())
    })
}

/// Every file of the space that has a link leading nowhere, by path.
pub(crate) fn broken_links(space: &Directory, root: &Path) -> Vec<LinkFile> {
    links_below(space, root, Path::new(""))
}

/// The Markdown files of one work that the check reads, relative to the space, in order.
pub(crate) fn work_files(space: &Directory, work: &str) -> Vec<PathBuf> {
    let mut files = Vec::new();
    collect(space, Path::new(work), &mut files);
    files.sort();
    files
}

/// The files among `files` (relative to the space, in order) with links that lead nowhere.
pub(crate) fn links_of(space: &Directory, root: &Path, files: &[PathBuf]) -> Vec<LinkFile> {
    let mut known = Space::new(space);
    files
        .iter()
        .filter_map(|file| check_file(&mut known, root, file))
        .collect()
}

fn links_below(space: &Directory, root: &Path, folder: &Path) -> Vec<LinkFile> {
    let mut files = Vec::new();
    collect(space, folder, &mut files);
    files.sort();
    let mut known = Space::new(space);
    files
        .iter()
        .filter_map(|file| check_file(&mut known, root, file))
        .collect()
}

/// The Markdown files below `folder`, relative to the space.
fn collect(space: &Directory, folder: &Path, files: &mut Vec<PathBuf>) {
    for (name, is_dir) in space.entries(folder).unwrap_or_default() {
        let Some(text) = name.to_str().filter(|text| !text.starts_with('.')) else {
            continue;
        };
        let path = folder.join(text);
        if !is_dir {
            if text.ends_with(".md") {
                files.push(path);
            }
        } else if !SKIPPED.contains(&text)
            && !(folder.as_os_str().is_empty() && text == OUTPUT)
            && !(folder.as_os_str().is_empty() && OUTSIDE.contains(&text))
        {
            collect(space, &path, files);
        }
    }
}

fn check_file(known: &mut Space<'_>, root: &Path, file: &Path) -> Option<LinkFile> {
    let source = String::from_utf8(known.directory.read(file).ok()?).ok()?;
    let body = split(&source).body;
    let own = heading_anchors(body);
    let base = base_of(root, file);
    let problems: Vec<BrokenLink> = text_links(body)
        .into_iter()
        .filter_map(|link| {
            let kind = problem(known, file, &base, &own, &link.target)?;
            Some(BrokenLink {
                text: link.text,
                target: link.target,
                kind,
            })
        })
        .collect();
    if problems.is_empty() {
        return None;
    }
    let (work_id, kind, id) = place_of(root, file);
    Some(LinkFile {
        work_id,
        id,
        kind,
        name: file.display().to_string(),
        title: title_of(&source, body, file),
        problems,
    })
}

/// What a file is called for the author, never its path: the title of its front matter, its first
/// heading, or its file name in words.
pub(crate) fn title_of(source: &str, body: &str, file: &Path) -> String {
    let titled = RootHeader::read(split(source).front)
        .and_then(|header| header.text("title").map(str::to_owned));
    let heading = || {
        body.lines()
            .find_map(|line| line.strip_prefix("# "))
            .map(|text| text.trim().to_owned())
    };
    titled
        .filter(|title| !title.trim().is_empty())
        .or_else(heading)
        .filter(|title| !title.is_empty())
        .unwrap_or_else(|| {
            let stem = file
                .file_stem()
                .and_then(|stem| stem.to_str())
                .unwrap_or("");
            stem.replace(['-', '_'], " ")
        })
}

/// What is wrong with one link of `file`, when something is.
fn problem(
    known: &mut Space<'_>,
    file: &Path,
    base: &Path,
    own: &[String],
    target: &str,
) -> Option<LinkProblemKind> {
    match destination(target) {
        Destination::Outside => None,
        Destination::Heading(heading) => {
            (!names_a_heading(own, &decoded(heading)?)).then_some(LinkProblemKind::MissingHeading)
        }
        Destination::File { path, heading } => {
            let path = resolved(file, base, &decoded(path)?)?;
            file_problem(known, &path, heading.and_then(decoded))
        }
    }
}

/// What is wrong with a link to the file at `path`, which names a heading of it or does not.
fn file_problem(
    known: &mut Space<'_>,
    path: &Path,
    heading: Option<String>,
) -> Option<LinkProblemKind> {
    let Some((path, is_dir)) = known.locate(path) else {
        return (!crate::material::names_a_thing(path)).then_some(LinkProblemKind::MissingFile);
    };
    let heading = heading?;
    if is_dir || path.extension().is_none_or(|extension| extension != "md") {
        return None;
    }
    let anchors = known.headings_of(&path)?;
    (!names_a_heading(anchors, &heading)).then_some(LinkProblemKind::MissingHeading)
}

fn decoded(text: &str) -> Option<String> {
    percent_encoding::percent_decode_str(text)
        .decode_utf8()
        .ok()
        .map(|text| text.into_owned())
}

/// The folder a link that starts with `/` counts from: the work the file is in, or the space.
fn base_of(root: &Path, file: &Path) -> PathBuf {
    let first = file.components().next();
    match first {
        Some(Component::Normal(name))
            if file.components().count() > 1 && is_work(root, name.to_str().unwrap_or("")) =>
        {
            PathBuf::from(name)
        }
        _ => PathBuf::new(),
    }
}

fn is_work(root: &Path, name: &str) -> bool {
    crate::space::work_dir(root, name).is_some()
}

/// The path, relative to the space, that a link written in `file` points at, when it stays inside.
fn resolved(file: &Path, base: &Path, link: &str) -> Option<PathBuf> {
    let joined = match link.strip_prefix('/') {
        Some(rest) => base.join(rest),
        None => file.parent()?.join(link),
    };
    let mut relative = PathBuf::new();
    for part in joined.components() {
        match part {
            Component::Normal(name) => relative.push(name),
            Component::CurDir => {}
            Component::ParentDir if relative.pop() => {}
            _ => return None,
        }
    }
    (!relative.as_os_str().is_empty()).then_some(relative)
}

/// How the screen opens a file: the work it is in, what it is there, and its id.
fn place_of(root: &Path, file: &Path) -> (Option<String>, PlaceKind, String) {
    let whole = file.display().to_string();
    let mut parts = whole.splitn(2, '/');
    let (Some(work), Some(inside)) = (parts.next(), parts.next()) else {
        return (None, PlaceKind::File, whole);
    };
    if !is_work(root, work) {
        return (None, PlaceKind::File, whole);
    }
    match place_in(inside) {
        PlaceKind::File => (None, PlaceKind::File, whole),
        kind => (Some(work.to_owned()), kind, inside.to_owned()),
    }
}

/// What a file is in its work, by its place there.
pub(crate) fn place_in(inside: &str) -> PlaceKind {
    if tree::document_kind(inside).is_some() {
        PlaceKind::Document
    } else if tree::valid_id(inside) {
        PlaceKind::Branch
    } else if inside.starts_with("roots/") {
        PlaceKind::Root
    } else if inside.starts_with("notebook/") {
        PlaceKind::Entry
    } else {
        PlaceKind::File
    }
}
