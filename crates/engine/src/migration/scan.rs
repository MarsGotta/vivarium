//! What a folder in the author's current format holds, read without any AI.

use std::collections::BTreeSet;

use std::fs;
use std::io;
use std::path::Path;
use unicode_normalization::UnicodeNormalization;

use vivarium_core::{
    Kit, Labels, field, heading, read_labels, section_named, split, split_manuscript, status_table,
    type_of,
};

/// Folders of the space that are not the tree: social media and brand. They are never read or touched.
const OUTSIDE: [&str; 5] = ["redes", "marca", "social", "brand", "output"];
/// Files that address other agents and are never read, brought in or copied into a work.
const NEVER_READ: [&str; 2] = ["AGENTS.md", "CLAUDE.md"];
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
    /// A guide of the manuscript, which is not a part: it may say where the work stands and the state
    /// of each chapter.
    Guide,
    /// A typed note of a graph generated from the work, which the kit maps to a root.
    Graph,
    /// A file the author labelled with a `tipo` of her own (`vivarium.tipo`): it is what she says, and
    /// what her label says wins over any guess.
    Labelled,
    /// A file the author labelled `ignorar`: it is not read for anything and stays where it is.
    Ignored,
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
    /// What its own `vivarium:` block says of it.
    pub(crate) labels: Labels,
}

/// What an extra source is: a file outside the folder's own tree that the conversion makes a document of.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ExtraKind {
    /// A skill that says how the author narrates.
    Voice,
    /// A guide of what the author practises.
    Practice,
    /// A log of what the author learned or prefers.
    Learnings,
    /// The list of phrases the author retired, kept outside Vivarium.
    Retired,
}

/// A file the conversion reads and makes something of without moving it: the author's voice skill and
/// narrative guide may live in the space, beside the folder.
#[derive(Debug, Clone)]
pub(crate) struct Extra {
    /// Its path, relative to the space.
    pub(crate) rel: String,
    pub(crate) kind: ExtraKind,
    pub(crate) text: String,
}

/// Every file the folder holds that is part of the tree or that nothing recognizes.
#[derive(Debug, Clone, Default)]
pub(crate) struct Scan {
    pub(crate) files: Vec<Found>,
    /// Sources next to the folder, in the space.
    pub(crate) extras: Vec<Extra>,
    /// Files the conversion leaves where they are, untouched: the version from before cannot hold them
    /// (git-ignored) or they cannot be read, so they could not be put back.
    pub(crate) left: Vec<String>,
}

impl Scan {
    pub(crate) fn of(&self, role: Role) -> impl Iterator<Item = &Found> {
        self.files.iter().filter(move |found| found.role == role)
    }

    pub(crate) fn of_roles<'a>(&'a self, roles: &'a [Role]) -> impl Iterator<Item = &'a Found> {
        self.files
            .iter()
            .filter(move |found| roles.contains(&found.role))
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
    // A folder whose index is Vivarium's own is a work already: only one that is OKF but not Vivarium's
    // (a map somebody else made of it) is still a folder to bring in.
    let source = fs::read_to_string(folder.join("index.md")).unwrap_or_default();
    if field(split(&source).front, "x-vivarium-kit").is_some() {
        return false;
    }
    let shape = shape_of_folder(folder);
    shape.bible || shape.manuscript || shape.tone
}

/// Whether a folder that has an index still keeps the author's bible or manuscript as it was: it is one to bring in, not a tree.
pub(crate) fn is_still_to_bring_in(folder: &Path) -> bool {
    let shape = shape_of_folder(folder);
    (shape.bible || shape.manuscript) && is_candidate(folder)
}

/// What of a work kept outside Vivarium a folder has, by the names it uses.
pub(crate) struct Shape {
    pub bible: bool,
    pub manuscript: bool,
    pub tone: bool,
}

pub(crate) fn shape_of_folder(folder: &Path) -> Shape {
    let holds = |names: &[&str]| names.iter().any(|name| folder.join(name).is_dir());
    Shape {
        bible: holds(&BIBLE),
        manuscript: holds(&MANUSCRIPT),
        tone: TONE.iter().any(|name| folder.join(name).is_file()),
    }
}

/// Reads the folder.
pub(crate) fn scan(folder: &Path, kit: &Kit) -> io::Result<Scan> {
    let mut files = Vec::new();
    let mut left = Vec::new();
    let kept = kept_by_git(folder);
    walk(folder, "", kept.as_ref(), kit, &mut files, &mut left)?;
    files.sort_by(|a, b| a.rel.cmp(&b.rel));
    left.sort();
    let extras = extras(folder, &files, kit);
    Ok(Scan {
        files,
        extras,
        left,
    })
}

fn read_text(path: &Path) -> Option<String> {
    fs::read(path)
        .ok()
        .and_then(|bytes| String::from_utf8(bytes).ok())
}

/// Whether any of the words is in the text, ignoring case.
fn has(words: &[String], text: &str) -> bool {
    let text = text.to_lowercase();
    words.iter().any(|word| text.contains(&word.to_lowercase()))
}

/// The first of some sources, by path, made an extra of this kind.
fn first_of(mut found: Vec<(String, String)>, kind: ExtraKind) -> Option<Extra> {
    if kind != ExtraKind::Retired {
        found.sort();
    }
    found
        .into_iter()
        .next()
        .map(|(rel, text)| Extra { rel, kind, text })
}

/// The voice skill and the narrative guide of the author, in the folder or in the space beside it.
fn extras(folder: &Path, files: &[Found], kit: &Kit) -> Vec<Extra> {
    let Some(space) = folder.parent() else {
        return Vec::new();
    };
    let name = folder
        .file_name()
        .map_or_else(String::new, |name| name.to_string_lossy().into_owned());
    let voice = first_of(voices(space, &name, files, kit), ExtraKind::Voice);
    let practice = first_of(
        guides(space, &name, files, &kit.bring_in.practice_guide_words),
        ExtraKind::Practice,
    );
    let learnings = first_of(
        guides(space, &name, files, &kit.bring_in.learnings_words),
        ExtraKind::Learnings,
    );
    let retired = first_of(retired_lists(folder, space, &name, kit), ExtraKind::Retired);
    voice
        .into_iter()
        .chain(practice)
        .chain(learnings)
        .chain(retired)
        .collect()
}

/// The files the kit says hold a list of retired phrases, in the folder or in the space beside it: each
/// one's path relative to the space and its text. Hidden folders are where such lists live, so they
/// are asked for by name; the rest of the walk never goes into them.
fn retired_lists(folder: &Path, space: &Path, name: &str, kit: &Kit) -> Vec<(String, String)> {
    let mut found = Vec::new();
    for file in &kit.bring_in.retired.files {
        if let Some(text) = read_text(&folder.join(file)) {
            found.push((format!("{name}/{file}"), text));
        }
    }
    for file in &kit.bring_in.retired.files {
        if let Some(text) = read_text(&space.join(file)) {
            found.push((file.clone(), text));
        }
    }
    found
}

/// The skills whose name says they are the author's voice, in the folder's own skills or in the space's:
/// each one's path relative to the space and its text.
fn voices(space: &Path, name: &str, files: &[Found], kit: &Kit) -> Vec<(String, String)> {
    let words = &kit.bring_in.voice_words;
    let mut found: Vec<(String, String)> = files
        .iter()
        .filter(|found| found.role == Role::Skill)
        .filter_map(|found| {
            let (dir, rest) = found.rel.strip_prefix("skills/")?.split_once('/')?;
            (rest == "SKILL.md" && has(words, dir)).then(|| {
                (
                    format!("{name}/{}", found.rel),
                    found.text.clone().unwrap_or_default(),
                )
            })
        })
        .collect();
    let entries = fs::read_dir(space.join("skills"));
    for entry in entries.into_iter().flatten().filter_map(Result::ok) {
        let dir = entry.file_name().to_string_lossy().into_owned();
        if has(words, &dir)
            && let Some(text) = read_text(&entry.path().join("SKILL.md"))
        {
            found.push((format!("skills/{dir}/SKILL.md"), text));
        }
    }
    found
}

/// The Markdown files whose name says they are the author's practice guide, in the folder, in the space or
/// one folder down: each one's path relative to the space and its text.
fn guides(space: &Path, name: &str, files: &[Found], words: &[String]) -> Vec<(String, String)> {
    let mut found: Vec<(String, String)> = files
        .iter()
        .filter(|found| found.rel.ends_with(".md") && found.role == Role::Unrecognized)
        .filter(|found| has(words, &found.rel))
        .map(|found| {
            (
                format!("{name}/{}", found.rel),
                found.text.clone().unwrap_or_default(),
            )
        })
        .collect();
    let beside = fs::read_dir(space)
        .into_iter()
        .flatten()
        .filter_map(Result::ok)
        .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_dir()))
        .filter(|entry| {
            let dir = entry.file_name().to_string_lossy().into_owned();
            !dir.starts_with('.') && !OUTSIDE.contains(&dir.as_str()) && dir != name
        })
        .map(|entry| entry.path());
    for dir in std::iter::once(space.to_path_buf()).chain(beside) {
        for entry in fs::read_dir(&dir)
            .into_iter()
            .flatten()
            .filter_map(Result::ok)
        {
            let file = entry.file_name().to_string_lossy().into_owned();
            if file.ends_with(".md")
                && has(words, &file)
                && let Some(text) = read_text(&entry.path())
                && let Ok(rel) = entry.path().strip_prefix(space)
            {
                found.push((rel.to_string_lossy().into_owned(), text));
            }
        }
    }
    found
}

/// The files of the folder the space's version would hold, as paths inside the folder. None when the space
/// keeps no versions, which stops the conversion before it moves anything.
fn kept_by_git(folder: &Path) -> Option<BTreeSet<String>> {
    let space = folder.parent()?;
    let name = folder.file_name()?.to_str()?;
    // The system lists a name composed, the folder may spell it decomposed: ask for both, compare composed.
    let composed = format!("{}/", nfc(name));
    let decomposed = format!("{}/", name.nfd().collect::<String>());
    let listed = crate::store::tracked_files(space, &[composed.as_str(), decomposed.as_str()])?;
    Some(
        listed
            .into_iter()
            .map(|path| nfc(&path))
            .filter_map(|path| path.strip_prefix(&composed).map(str::to_owned))
            .collect(),
    )
}

/// Whether a name at the top of the space is one the conversion never touches nor reads: the author's social
/// Whether a name at the top of the space holds historical copies that stay byte for byte as they are: her
/// saved versions. Every other Markdown file of the space only has its link targets followed.
pub(crate) fn untouched(name: &str, at_top: bool) -> bool {
    at_top && name == "output"
}

/// A name in its composed form, which is how every name is compared.
pub(crate) fn nfc(name: &str) -> String {
    name.nfc().collect()
}

/// Whether the walk leaves a folder or file alone: what is hidden, what is not the tree, the archive of an earlier conversion.
fn skipped(rel: &str, name: &str, is_dir: bool) -> bool {
    let at_top = rel.is_empty();
    name.starts_with('.')
        || (at_top && OUTSIDE.contains(&name))
        || (at_top && !is_dir && NEVER_READ.contains(&name))
        || (at_top && is_dir && name == "archive")
}

/// What a folder lists. A folder that is gone by the time it is read, as a conversion that is running
/// empties and removes it, holds nothing.
fn entries_of(dir: &Path) -> io::Result<Vec<fs::DirEntry>> {
    match fs::read_dir(dir) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(Vec::new()),
        other => Ok(other?.filter_map(Result::ok).collect()),
    }
}

fn walk(
    dir: &Path,
    rel: &str,
    kept: Option<&BTreeSet<String>>,
    kit: &Kit,
    out: &mut Vec<Found>,
    left: &mut Vec<String>,
) -> io::Result<()> {
    let mut entries = entries_of(dir)?;
    entries.sort_by_key(fs::DirEntry::file_name);
    for entry in entries {
        let name = entry.file_name().to_string_lossy().into_owned();
        let Ok(kind) = entry.file_type() else {
            continue;
        };
        if skipped(rel, &name, kind.is_dir()) {
            continue;
        }
        let path = rel_join(rel, &name);
        if kind.is_dir() {
            walk(&entry.path(), &path, kept, kit, out, left)?;
        } else if kind.is_file() {
            let ignored = kept.is_some_and(|kept| !kept.contains(&nfc(&path)));
            if ignored || fs::File::open(entry.path()).is_err() {
                left.push(path);
            } else {
                out.push(read(&entry.path(), path, kit));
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

fn read(path: &Path, rel: String, kit: &Kit) -> Found {
    let text = if rel.ends_with(".md") {
        fs::read(path)
            .ok()
            .and_then(|bytes| String::from_utf8(bytes).ok())
    } else {
        None
    };
    let labels = text.as_deref().map(read_labels).unwrap_or_default();
    let role = role_of(&rel, text.as_deref(), kit, &labels);
    Found {
        rel,
        role,
        text,
        labels,
    }
}

/// What the author's own label says a file is, when it says: left out, or something of its own. Her label
/// counts nowhere inside a tree already in Vivarium's format, and nowhere inside the manuscript or the
/// skills, where a file is a part or a skill whatever it says.
fn labelled(parts: &[&str], labels: &Labels) -> Option<Role> {
    let first = parts.first()?;
    if IN_TREE.contains(first) || parts.len() > 1 && *first == "skills" {
        return None;
    }
    if labels.ignored() {
        return Some(Role::Ignored);
    }
    (labels.kind.is_some() && !MANUSCRIPT.contains(first)).then_some(Role::Labelled)
}

fn role_of(rel: &str, text: Option<&str>, kit: &Kit, labels: &Labels) -> Role {
    let parts: Vec<&str> = rel.split('/').collect();
    text.and_then(|_| labelled(&parts, labels))
        .unwrap_or_else(|| shape_of(&parts, text, kit))
}

/// What a file is by where it is and what it says.
fn shape_of(parts: &[&str], text: Option<&str>, kit: &Kit) -> Role {
    match parts {
        ["skills", _, ..] => Role::Skill,
        _ if text.is_none() => Role::Unreadable,
        [name] if TONE.contains(name) => Role::Tone,
        [dir, name] if is_bible_file(dir, name) => bible_role(name, text),
        [dir, rest @ ..] => folder_role(dir, rest, text, kit),
        _ => fallback(text, kit),
    }
}

/// What a file nothing else recognizes is: a typed note the kit maps to a root, or nothing.
fn fallback(text: Option<&str>, kit: &Kit) -> Role {
    if text.is_some_and(|text| graph_root(text, kit).is_some()) {
        Role::Graph
    } else {
        Role::Unrecognized
    }
}

/// The root type a typed note of a generated graph becomes, by the type its front matter gives it.
pub(crate) fn graph_root(text: &str, kit: &Kit) -> Option<String> {
    let kind = type_of(text)?.to_lowercase();
    kit.bring_in
        .graph_types
        .iter()
        .find(|graph| {
            graph
                .words
                .iter()
                .any(|word| kind.contains(&word.to_lowercase()))
        })
        .and_then(|graph| graph.root.clone())
}

/// A numbered Markdown file of the bible's folder.
fn is_bible_file(dir: &str, name: &str) -> bool {
    BIBLE.contains(&dir) && numbered(name)
}

/// A Markdown file inside one of the folders of the top level, `rest` below it.
fn folder_role(dir: &str, rest: &[&str], text: Option<&str>, kit: &Kit) -> Role {
    let depth = rest.len();
    if IN_TREE.contains(&dir) {
        Role::InTree
    } else if MANUSCRIPT.contains(&dir) && (1..=3).contains(&depth) {
        if depth == 1 && text.is_some_and(|text| is_guide(rest[0], text, kit)) {
            Role::Guide
        } else {
            Role::Part
        }
    } else {
        fallback(text, kit)
    }
}

/// Whether a file at the top of the manuscript is a guide, not an episode: it holds no episode or
/// chapter of its own and is named like a guide, says where the work stands or holds a status table.
fn is_guide(name: &str, text: &str, kit: &Kit) -> bool {
    if split_manuscript(text, kit).is_some() {
        return false;
    }
    let lower = name.to_lowercase();
    kit.bring_in
        .guide_words
        .iter()
        .any(|word| lower.contains(&word.to_lowercase()))
        || section_named(text, &kit.bring_in.where_we_are).is_some()
        || !status_table(text, kit).is_empty()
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
