//! What accepting a proposal writes. Every write goes through the store, over the bytes the proposal was
//! pinned to: a document of the layer, a memory with its index line, or a skill, whose previous version
//! is archived beside it and never deleted.

use std::io;
use std::path::{Path, PathBuf};

use vivarium_core::{field, quote, split};

use crate::base::error::EngineError;
use crate::store::outcomes::FOLDER;
use crate::store::{self, Directory, Store};
use crate::team::memory::entries::{self, AgentLayer};
use crate::team::memory::layers::read_text;
use crate::team::memory::stage::Target;
use crate::team::memory::tray::{Stored, TrayOperation};

const HISTORY: &str = "## Historial";
/// The header keys a memory file gets from the engine; any other line of an older header is kept.
const OWN_KEYS: [&str; 11] = [
    "type",
    "status",
    "source",
    "valid-from",
    "valid-from-hash",
    "root",
    "created",
    "modified",
    "invalidated",
    "generated",
    "verified",
];

/// The folder of a skill in its layer: the space's `skills/`, or the work's own skills.
pub(crate) fn skill_folder(layer: AgentLayer, name: &str) -> PathBuf {
    match layer {
        AgentLayer::Space => Path::new("skills").join(name),
        AgentLayer::Work => Path::new(FOLDER).join("skills").join(name),
    }
}

fn unreadable() -> EngineError {
    EngineError::Io("the file cannot be read as plain text".to_owned())
}

fn created(error: io::Error) -> EngineError {
    if error.kind() == io::ErrorKind::AlreadyExists {
        EngineError::ExternalEditConflict
    } else {
        error.into()
    }
}

/// Writes the proposal the author accepted, with `text` as its words.
pub(crate) fn apply(
    store: &mut Store,
    (directory, layer): (&Directory, AgentLayer),
    item: &Stored,
    text: &str,
    today: &str,
) -> Result<(), EngineError> {
    match Target::parse(&item.target) {
        Some(Target::Memory(slug)) => memory(store, directory, item, (&slug, text), today),
        Some(Target::Skill(name)) => skill(store, directory, layer, (&name, text), today),
        Some(target) => document(store, directory, &target.file(layer), item, text),
        None => Err(EngineError::Invalid(
            "the proposal has no target".to_owned(),
        )),
    }
}

fn bytes(text: &str) -> Vec<u8> {
    format!("{}\n", text.trim_end()).into_bytes()
}

/// Identity, author or work: the whole file, new or over the exact bytes it had.
fn document(
    store: &mut Store,
    directory: &Directory,
    relative: &Path,
    item: &Stored,
    text: &str,
) -> Result<(), EngineError> {
    match &item.base {
        None => store
            .create_inside(directory, relative, &bytes(text), true)
            .map_err(created),
        Some(base) => Ok(store.write_inside(directory, relative, &bytes(text), base)?),
    }
}

fn skill(
    store: &mut Store,
    directory: &Directory,
    layer: AgentLayer,
    (name, text): (&str, &str),
    today: &str,
) -> Result<(), EngineError> {
    let folder = skill_folder(layer, name);
    let manifest = folder.join("SKILL.md");
    match directory.read(&manifest) {
        Ok(old) => {
            archive(store, directory, &folder, &old, today)?;
            Ok(store.write_inside(directory, &manifest, &bytes(text), &store::hash(&old))?)
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => store
            .create_inside(directory, &manifest, &bytes(text), true)
            .map_err(created),
        Err(error) => Err(error.into()),
    }
}

/// Keeps the version a skill had in the skill's own `.archive/` folder.
fn archive(
    store: &mut Store,
    directory: &Directory,
    folder: &Path,
    old: &[u8],
    today: &str,
) -> Result<(), EngineError> {
    let proof = store::hash(old);
    let name = format!("{today}-{}.md", &proof[..8.min(proof.len())]);
    match store.create_inside(directory, &folder.join(".archive").join(name), old, true) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => Ok(()),
        Err(error) => Err(error.into()),
    }
}

fn memory(
    store: &mut Store,
    directory: &Directory,
    item: &Stored,
    (slug, text): (&str, &str),
    today: &str,
) -> Result<(), EngineError> {
    let relative = entries::path_of(slug);
    let held = read_text(directory, &relative).map_err(|_| unreadable())?;
    let file = memory_file(held.as_deref(), item, text, today);
    match &held {
        None => store
            .create_inside(directory, &relative, file.as_bytes(), true)
            .map_err(created)?,
        Some(old) => {
            store.write_inside(
                directory,
                &relative,
                file.as_bytes(),
                &store::hash(old.as_bytes()),
            )?;
        }
    }
    let invalid = item.operation == TrayOperation::Invalidate;
    update_index(store, directory, slug, (&item.title, invalid))
}

/// The memory's file: its header as the engine writes it, and its words.
fn memory_file(held: Option<&str>, item: &Stored, text: &str, today: &str) -> String {
    let old = held.map(split);
    let old_front = old.map_or("", |parts| parts.front);
    let invalid = item.operation == TrayOperation::Invalidate;
    let mut lines = header(old_front, item, today);
    lines.extend(other_lines(old_front));
    let body = if invalid {
        old.map_or("", |parts| parts.body).trim().to_owned()
    } else {
        text.trim().to_owned()
    };
    format!("---\n{}\n---\n{body}\n", lines.join("\n"))
}

/// The header lines the engine owns: what the memory is, where it came from, when, and who vouches.
fn header(old_front: &str, item: &Stored, today: &str) -> Vec<String> {
    let invalid = item.operation == TrayOperation::Invalidate;
    let created = field(old_front, "created").unwrap_or_else(|| today.to_owned());
    let kept = |key: &str, new: &Option<String>| new.clone().or_else(|| field(old_front, key));
    let mut lines = vec![
        format!("type: {}", item.label_or(old_front)),
        format!("status: {}", if invalid { "invalid" } else { "accepted" }),
        format!("source: {}", quote(&item.source)),
    ];
    for (key, value) in [
        ("valid-from", kept("valid-from", &item.valid_from)),
        (
            "valid-from-hash",
            kept("valid-from-hash", &item.valid_from_hash),
        ),
        ("root", kept("root", &item.root)),
    ] {
        lines.extend(value.map(|value| format!("{key}: {}", quote(&value))));
    }
    lines.push(format!("created: {created}"));
    lines.push(format!("modified: {today}"));
    if invalid {
        lines.push(format!("invalidated: {today}"));
    }
    let by = if invalid {
        old_front_by(old_front)
    } else {
        item.by.clone()
    };
    lines.push(format!(
        "generated: {{ by: {}, at: {} }}",
        quote(&by),
        quote(today)
    ));
    lines.push(format!(
        "verified: {{ by: \"human:author\", at: {} }}",
        quote(today)
    ));
    lines
}

/// Who generated the memory, as its header says; the engine when it does not say.
fn old_front_by(front: &str) -> String {
    front
        .lines()
        .find(|line| line.starts_with("generated:"))
        .and_then(|line| line.split("by:").nth(1))
        .and_then(|rest| rest.split(',').next())
        .map(|value| value.trim().trim_matches('"').to_owned())
        .unwrap_or_else(|| "engine".to_owned())
}

/// The lines of an older header that are none of the engine's own.
fn other_lines(front: &str) -> Vec<String> {
    front
        .lines()
        .filter(|line| !matches!(line.trim_end(), "---" | "..."))
        .filter(|line| {
            let key = line.split(':').next().unwrap_or_default().trim();
            !OWN_KEYS.contains(&key) && !line.trim().is_empty()
        })
        .map(str::to_owned)
        .collect()
}

impl Stored {
    /// The memory's type: the proposal's, or else the one its header already had.
    fn label_or(&self, front: &str) -> String {
        if entries::is_kind(&self.label) {
            self.label.clone()
        } else {
            field(front, "type").unwrap_or_else(|| "agreement".to_owned())
        }
    }
}

/// The index with one line for the memory `slug`: among the active ones, or under «Historial».
pub(crate) fn index_with(index: &str, slug: &str, title: &str, invalid: bool) -> String {
    let without = entries::index_without(index, slug).unwrap_or_else(|| index.to_owned());
    let lines: Vec<&str> = without.lines().collect();
    let at = lines.iter().position(|line| line.trim() == HISTORY);
    let (head, tail) = lines.split_at(at.unwrap_or(lines.len()));
    let own = |lines: &[&str]| {
        let mut lines: Vec<String> = lines.iter().map(|line| (*line).to_owned()).collect();
        trim_end(&mut lines);
        lines
    };
    let (mut head, mut tail) = (own(head), own(tail));
    let line = format!("- [{title}](memory/{slug}.md)");
    if head.is_empty() {
        head.push("# Memoria".to_owned());
    }
    if invalid {
        if tail.is_empty() {
            tail.push(HISTORY.to_owned());
        }
        tail.push(line);
    } else {
        head.push(line);
    }
    let mut out = spaced(head);
    if !tail.is_empty() {
        out.push(String::new());
        out.extend(spaced(tail));
    }
    format!("{}\n", out.join("\n"))
}

/// The lines, with a blank one after a heading that is followed straight away by a line of text.
fn spaced(lines: Vec<String>) -> Vec<String> {
    let mut out = Vec::with_capacity(lines.len() + 1);
    for (at, line) in lines.iter().enumerate() {
        out.push(line.clone());
        let crowded = lines
            .get(at + 1)
            .is_some_and(|next| !next.trim().is_empty());
        if line.starts_with('#') && crowded {
            out.push(String::new());
        }
    }
    out
}

fn trim_end(lines: &mut Vec<String>) {
    while lines.last().is_some_and(|line| line.trim().is_empty()) {
        lines.pop();
    }
}

fn update_index(
    store: &mut Store,
    directory: &Directory,
    slug: &str,
    (title, invalid): (&str, bool),
) -> Result<(), EngineError> {
    let relative = Path::new(FOLDER).join("memory.md");
    let held = read_text(directory, &relative).map_err(|_| unreadable())?;
    let next = index_with(held.as_deref().unwrap_or_default(), slug, title, invalid);
    match held {
        None => store
            .create_inside(directory, &relative, next.as_bytes(), true)
            .map_err(created),
        Some(old) if old == next => Ok(()),
        Some(old) => Ok(store.write_inside(
            directory,
            &relative,
            next.as_bytes(),
            &store::hash(old.as_bytes()),
        )?),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_memory_goes_among_the_active_lines_and_an_invalid_one_under_the_history() {
        let first = index_with("", "ritmo", "Ritmo", false);
        assert_eq!(first, "# Memoria\n\n- [Ritmo](memory/ritmo.md)\n");
        let second = index_with(&first, "faro", "El faro", false);
        let gone = index_with(&second, "ritmo", "Ritmo", true);
        assert_eq!(
            gone,
            "# Memoria\n\n- [El faro](memory/faro.md)\n\n## Historial\n\n- [Ritmo](memory/ritmo.md)\n"
        );
        let more = index_with(&gone, "tono", "Tono", false);
        assert!(
            more.contains("- [Tono](memory/tono.md)\n\n## Historial"),
            "{more}"
        );
    }

    #[test]
    fn the_lines_the_author_wrote_in_the_index_are_left_as_they_were() {
        let hers = "# Mi memoria\n\nUna nota mía.\n- [A](memory/a.md) — con gancho\n";
        let next = index_with(hers, "b", "B", false);
        assert!(
            next.starts_with("# Mi memoria\n\nUna nota mía.\n- [A](memory/a.md) — con gancho\n")
        );
        assert!(next.ends_with("- [B](memory/b.md)\n"));
    }
}
