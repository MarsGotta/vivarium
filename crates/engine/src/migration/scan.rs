//! What a folder in the author's current format holds, read without any AI.

use std::collections::BTreeSet;
use std::fs;
use std::io;
use std::path::Path;

use vivarium_core::{field, heading, split};

/// Folders of the space that are not the tree: social media and brand. They are never read or touched.
const OUTSIDE: [&str; 4] = ["redes", "marca", "social", "brand"];
const BIBLE: [&str; 2] = ["bible", "biblia"];
const MANUSCRIPT: [&str; 2] = ["manuscript", "manuscrito"];
const TONE: [&str; 2] = ["tone.md", "tono.md"];
/// Folders of a tree that is already in Vivarium's format: what is in them stays where it is.
const IN_TREE: [&str; 2] = ["roots", "branches"];

/// What a file of the folder is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Role {
    /// A profile in the bible.
    Character,
    /// The relationships of the bible.
    Relationships,
    /// The secrets of the bible.
    Secrets,
    /// A part of the manuscript.
    Part,
    /// The tone.
    Tone,
    /// A file of one of the author's skills.
    Skill,
    /// A Markdown file of a tree already in Vivarium's format, inside the folder: it stays where it is,
    /// and the author decides when the conversion would make a file of the same name.
    InTree,
    /// A Markdown file nothing recognizes.
    Unrecognized,
    /// A file that is not text, or not Markdown: a document, a PDF, an image. It is not read, and the
    /// author decides whether it is archived as it is or left where it is.
    Unreadable,
}

/// One file of the folder.
#[derive(Debug, Clone)]
pub(crate) struct Found {
    /// Its path inside the folder.
    pub(crate) rel: String,
    /// What it is.
    pub(crate) role: Role,
    /// Its text, for a Markdown file that is text.
    pub(crate) text: Option<String>,
}

/// Every file the folder holds that is part of the tree or that nothing recognizes.
#[derive(Debug, Clone, Default)]
pub(crate) struct Scan {
    pub(crate) files: Vec<Found>,
    /// Files the conversion leaves where they are, untouched: the version from before cannot hold them
    /// (git-ignored) or they cannot be read, so they could not be put back.
    pub(crate) left: Vec<String>,
}

impl Scan {
    pub(crate) fn of(&self, role: Role) -> impl Iterator<Item = &Found> {
        self.files.iter().filter(move |found| found.role == role)
    }

    pub(crate) fn find(&self, rel: &str) -> Option<&Found> {
        self.files.iter().find(|found| found.rel == rel)
    }
}

/// Whether a folder of the space looks like the author's current format and is not yet a work.
pub(crate) fn is_candidate(folder: &Path) -> bool {
    if folder
        .file_name()
        .and_then(|name| name.to_str())
        .is_none_or(|name| name.starts_with('.') || OUTSIDE.contains(&name))
    {
        return false;
    }
    let source = fs::read_to_string(folder.join("index.md")).unwrap_or_default();
    if field(split(&source).front, "okf_version").is_some() {
        return false;
    }
    BIBLE
        .iter()
        .chain(&MANUSCRIPT)
        .any(|name| folder.join(name).is_dir())
        || TONE.iter().any(|name| folder.join(name).is_file())
}

/// Reads the folder.
pub(crate) fn scan(folder: &Path) -> io::Result<Scan> {
    let mut files = Vec::new();
    let mut left = Vec::new();
    let kept = kept_by_git(folder);
    walk(folder, "", kept.as_ref(), &mut files, &mut left)?;
    files.sort_by(|a, b| a.rel.cmp(&b.rel));
    left.sort();
    Ok(Scan { files, left })
}

/// The files of the folder the space's version would hold, as paths inside the folder. None when the space
/// keeps no versions, which stops the conversion before it moves anything.
fn kept_by_git(folder: &Path) -> Option<BTreeSet<String>> {
    let space = folder.parent()?;
    let name = folder.file_name()?.to_str()?;
    let prefix = format!("{name}/");
    let listed = crate::store::tracked_files(space, &[prefix.as_str()])?;
    Some(
        listed
            .into_iter()
            .filter_map(|path| path.strip_prefix(&prefix).map(str::to_owned))
            .collect(),
    )
}

/// Whether the walk leaves a folder or file alone: what is hidden, what is not the tree, the archive of an earlier conversion.
fn skipped(rel: &str, name: &str, is_dir: bool) -> bool {
    let at_top = rel.is_empty();
    name.starts_with('.')
        || (at_top && OUTSIDE.contains(&name))
        || (at_top && is_dir && name == "archive")
}

fn walk(
    dir: &Path,
    rel: &str,
    kept: Option<&BTreeSet<String>>,
    out: &mut Vec<Found>,
    left: &mut Vec<String>,
) -> io::Result<()> {
    let mut entries: Vec<_> = fs::read_dir(dir)?.filter_map(Result::ok).collect();
    entries.sort_by_key(fs::DirEntry::file_name);
    for entry in entries {
        let name = entry.file_name().to_string_lossy().into_owned();
        let kind = entry.file_type()?;
        if skipped(rel, &name, kind.is_dir()) {
            continue;
        }
        let path = rel_join(rel, &name);
        if kind.is_dir() {
            walk(&entry.path(), &path, kept, out, left)?;
        } else if kind.is_file() {
            let ignored = kept.is_some_and(|kept| !kept.contains(&path));
            if ignored || fs::File::open(entry.path()).is_err() {
                left.push(path);
            } else {
                out.push(read(&entry.path(), path));
            }
        }
    }
    Ok(())
}

fn rel_join(rel: &str, name: &str) -> String {
    if rel.is_empty() {
        name.to_owned()
    } else {
        format!("{rel}/{name}")
    }
}

fn read(path: &Path, rel: String) -> Found {
    let text = if rel.ends_with(".md") {
        fs::read(path)
            .ok()
            .and_then(|bytes| String::from_utf8(bytes).ok())
    } else {
        None
    };
    let role = role_of(&rel, text.as_deref());
    Found { rel, role, text }
}

fn role_of(rel: &str, text: Option<&str>) -> Role {
    let parts: Vec<&str> = rel.split('/').collect();
    match parts.as_slice() {
        ["skills", _, ..] => Role::Skill,
        _ if text.is_none() => Role::Unreadable,
        [name] if TONE.contains(name) => Role::Tone,
        [dir, name] if is_bible_file(dir, name) => bible_role(name, text),
        [dir, rest @ ..] => folder_role(dir, rest.len()),
        [] => Role::Unrecognized,
    }
}

/// A numbered Markdown file of the bible's folder.
fn is_bible_file(dir: &str, name: &str) -> bool {
    BIBLE.contains(&dir) && numbered(name)
}

/// A Markdown file inside one of the folders of the top level, `depth` folders below it.
fn folder_role(dir: &str, depth: usize) -> Role {
    if IN_TREE.contains(&dir) {
        Role::InTree
    } else if MANUSCRIPT.contains(&dir) && (1..=3).contains(&depth) {
        Role::Part
    } else {
        Role::Unrecognized
    }
}

/// What a numbered file of the bible is, by its name and then by what it says.
fn bible_role(name: &str, text: Option<&str>) -> Role {
    let lower = name.to_lowercase();
    if lower.contains("relacion") || lower.contains("relationship") {
        Role::Relationships
    } else if lower.contains("secreto") || lower.contains("secret") {
        Role::Secrets
    } else if text.and_then(heading).is_some() {
        Role::Character
    } else {
        Role::Unrecognized
    }
}

/// `04-nora-vance.md`: the number the author gave it in the bible.
fn numbered(name: &str) -> bool {
    name.ends_with(".md") && name.chars().next().is_some_and(|c| c.is_ascii_digit())
}
