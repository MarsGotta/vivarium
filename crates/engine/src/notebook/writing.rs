//! An entry's file: made under a free name, changed over the revision the author saw, and removed.

use std::path::{Path, PathBuf};

use vivarium_core::{RootHeader, RootSpec, root_file, split, with_entry_text, with_list};

use super::media::body_with;
use super::reading::{is_legacy, kind_of_path};
use super::{CONVERSATION, DECISION, EDITED, KindDef, NOTE, NotebookEdit, NotebookEntry, entry_of};
use crate::base::error::EngineError;
use crate::kit::DecisionsConfig;
use crate::roots::root_slug;
use crate::store::layout::NOTEBOOK;
use crate::store::{self, Directory, Store};

fn first_free(work: &Directory, folder: &Path, title: &str) -> PathBuf {
    let stem = root_slug(title);
    let mut path = folder.join(format!("{stem}.md"));
    let mut suffix = 2;
    while work.has_name(&path).unwrap_or(false) {
        path = folder.join(format!("{stem}-{suffix}.md"));
        suffix += 1;
    }
    path
}

fn quoted(key: &str, value: &str) -> String {
    format!("{key}: {}", vivarium_core::quote(value))
}

/// What a new entry starts with.
#[derive(Default)]
pub(crate) struct NewEntry<'a> {
    /// The kind it is of.
    pub(crate) kind: &'a str,
    pub(crate) title: &'a str,
    /// The day it is made.
    pub(crate) date: &'a str,
    /// The branch it is about, when it is about one.
    pub(crate) about: Option<&'a str>,
    /// The conversation it was saved from, when it was.
    pub(crate) conversation: Option<&'a str>,
    /// Its text, when it already has one.
    pub(crate) body: &'a str,
}

/// The file of a new entry of `kind`.
fn new_file(
    keys: &DecisionsConfig,
    kind: &KindDef,
    title: &str,
    new: &NewEntry<'_>,
) -> Result<String, EngineError> {
    let mut lines = vec![quoted(&keys.notebook.date, new.date)];
    if let Some(about) = new.about.filter(|about| !about.is_empty()) {
        lines.push(quoted(&keys.notebook.about, about));
    }
    lines.extend(
        new.conversation
            .map(|conversation| quoted(CONVERSATION, conversation)),
    );
    if kind.id == DECISION {
        lines.push(format!("{}: decidida", keys.state));
    }
    let text = root_file(&RootSpec {
        kind: &kind.type_id,
        title,
        draft: false,
        lines,
        sources: Vec::new(),
        body: new.body,
    });
    if title.is_empty() {
        return with_front(&text, "title", "");
    }
    Ok(text)
}

/// The file with one key of its front matter set, or taken away when the value is empty, and nothing else touched.
pub(crate) fn with_front(source: &str, key: &str, value: &str) -> Result<String, EngineError> {
    let parts = split(source);
    let front = set(parts.front, key, value)?;
    Ok(format!("{}{front}{}", parts.bom, parts.body))
}

/// What a new entry's file is named after: its title, or, for a note that has only text, the first sentence of it.
fn name_for(new: &NewEntry<'_>, title: &str) -> Result<String, EngineError> {
    let name = match (title.is_empty(), new.kind == NOTE) {
        (false, _) => Some(title.to_owned()),
        (true, true) => vivarium_core::first_sentence(new.body)
            .or_else(|| (!new.body.trim().is_empty()).then(|| NOTE.to_owned())),
        (true, false) => None,
    };
    name.ok_or_else(|| EngineError::Invalid("an entry needs a title".to_owned()))
}

/// Writes a new entry through the store, at the first free name for its title.
pub(crate) fn create(
    store: &mut Store,
    work: &Directory,
    keys: &DecisionsConfig,
    new: &NewEntry<'_>,
) -> Result<NotebookEntry, EngineError> {
    let title = new.title.split_whitespace().collect::<Vec<_>>().join(" ");
    let name = name_for(new, &title)?;
    let kind = keys
        .kind(new.kind)
        .ok_or_else(|| EngineError::Invalid("unknown notebook kind".to_owned()))?;
    let text = new_file(keys, &kind, &title, new)?;
    let folder = Path::new(NOTEBOOK).join(&kind.folder);
    loop {
        let path = first_free(work, &folder, &name);
        match store.create_inside(work, &path, text.as_bytes(), true) {
            Ok(()) => {
                let id = path.to_string_lossy().into_owned();
                return entry_of(keys, &kind.id, &id, &text, false)
                    .ok_or_else(|| EngineError::Invalid("the entry cannot be read".to_owned()));
            }
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(error) => return Err(error.into()),
        }
    }
}

/// Writes a new entry with `lines` as its front matter and no text, at the first free name.
pub(crate) fn create_with(
    store: &mut Store,
    work: &Directory,
    keys: &DecisionsConfig,
    kind: &str,
    title: &str,
    lines: &[(&str, &str)],
) -> Result<PathBuf, EngineError> {
    let kind = keys
        .kind(kind)
        .ok_or_else(|| EngineError::Invalid("unknown notebook kind".to_owned()))?;
    let text = root_file(&RootSpec {
        kind: &kind.type_id,
        title,
        draft: false,
        lines: lines
            .iter()
            .map(|(key, value)| quoted(key, value))
            .collect(),
        sources: Vec::new(),
        body: "",
    });
    let folder = Path::new(NOTEBOOK).join(&kind.folder);
    let path = first_free(work, &folder, title);
    store.create_inside(work, &path, text.as_bytes(), true)?;
    Ok(path)
}

fn set(front: &str, key: &str, value: &str) -> Result<String, EngineError> {
    let header = RootHeader::read(front).ok_or_else(unreadable)?;
    if value.is_empty() {
        return if header.text(key).is_none() {
            Ok(front.to_owned())
        } else {
            header.without(key).ok_or_else(unreadable)
        };
    }
    header.with_text(key, value).ok_or_else(unreadable)
}

fn unreadable() -> EngineError {
    EngineError::Invalid("the entry has front matter that cannot be edited".to_owned())
}

/// The file with the author's changes applied, and nothing else touched.
pub(crate) fn edited(
    keys: &DecisionsConfig,
    source: &str,
    edit: &NotebookEdit,
) -> Result<String, EngineError> {
    let parts = split(source);
    let mut front = parts.front.to_owned();
    let words = keys;
    let single = [
        ("title", edit.title.as_deref()),
        (words.decided_on.as_str(), edit.date.as_deref()),
        (words.decided_by.as_str(), edit.decided_by.as_deref()),
        (words.decision.as_str(), edit.decision.as_deref()),
        (words.replaces.as_str(), edit.replaces.as_deref()),
        (words.state.as_str(), edit.state.as_deref()),
        (keys.notebook.about.as_str(), edit.about.as_deref()),
    ];
    for (key, value) in single {
        if let Some(value) = value {
            let value = value.split_whitespace().collect::<Vec<_>>().join(" ");
            if key == "title" && value.is_empty() {
                return Err(EngineError::Invalid("an entry needs a title".to_owned()));
            }
            front = set(&front, key, &value)?;
        }
    }
    if let Some(phrases) = &edit.phrases {
        let phrases: Vec<String> = phrases
            .iter()
            .map(|phrase| phrase.split_whitespace().collect::<Vec<_>>().join(" "))
            .filter(|phrase| !phrase.is_empty())
            .collect();
        front = with_list(&front, &words.retired_phrases, &phrases).ok_or_else(unreadable)?;
    }
    let source = format!("{}{front}{}", parts.bom, parts.body);
    let body = split(&source).body.to_owned();
    Ok(
        match body_with(&body, edit.text.as_deref(), edit.media.as_deref()) {
            Some(body) => with_entry_text(&source, &body),
            None => source,
        },
    )
}

/// The kind of the entry this path holds, and whether it is a decision kept as a root.
fn entry_kind(
    work: &Directory,
    keys: &DecisionsConfig,
    id: &str,
) -> Result<(String, bool), EngineError> {
    match kind_of_path(keys, id) {
        Some(kind) => Ok((kind.id, false)),
        None if is_legacy(work, keys, id) => Ok((DECISION.to_owned(), true)),
        None => Err(EngineError::NotFound(id.to_owned())),
    }
}

/// A note she changed also says when.
fn stamped(kind: &str, now: &str, before: &str, next: String) -> Result<String, EngineError> {
    if next != before && kind == NOTE {
        with_front(&next, EDITED, now)
    } else {
        Ok(next)
    }
}

/// Saves the author's changes to an entry, when the file is still the one they saw.
pub(crate) fn save(
    store: &mut Store,
    work: &Directory,
    keys: &DecisionsConfig,
    id: &str,
    (base, now): (&str, &str),
    edit: &NotebookEdit,
) -> Result<NotebookEntry, EngineError> {
    let (kind, legacy) = entry_kind(work, keys, id)?;
    let path = Path::new(id);
    let bytes = work
        .read(path)
        .map_err(|_| EngineError::ExternalEditConflict)?;
    if store::hash(&bytes) != base {
        return Err(EngineError::ExternalEditConflict);
    }
    let source = String::from_utf8(bytes).map_err(|_| unreadable())?;
    let next = stamped(&kind, now, &source, edited(keys, &source, edit)?)?;
    if next != source {
        store.write_inside(work, path, next.as_bytes(), base)?;
    }
    entry_of(keys, &kind, id, &next, legacy)
        .ok_or_else(|| EngineError::Invalid("the entry cannot be read".to_owned()))
}

/// The bytes of a note of the notebook as they are saved, when they are the ones the author saw (`base`).
/// Only a file of the notebook itself goes: a decision kept as a root is deleted as a root.
pub(crate) fn removal(
    work: &Directory,
    keys: &DecisionsConfig,
    id: &str,
    base: &str,
) -> Result<Vec<u8>, EngineError> {
    kind_of_path(keys, id).ok_or_else(|| EngineError::NotFound(id.to_owned()))?;
    let bytes = work
        .read(Path::new(id))
        .map_err(|_| EngineError::NotFound(id.to_owned()))?;
    if store::hash(&bytes) != base {
        return Err(EngineError::ExternalEditConflict);
    }
    Ok(bytes)
}

/// Takes a note out of the notebook: its file goes, over the bytes the author saw, through the store.
pub(crate) fn delete(
    store: &mut Store,
    work: &Directory,
    keys: &DecisionsConfig,
    id: &str,
    base: &str,
) -> Result<(), EngineError> {
    let bytes = removal(work, keys, id, base)?;
    let change = store::Change {
        path: PathBuf::from(id),
        before: Some(bytes),
        after: None,
        permissions: None,
    };
    store.reorder(work, &[change]).map_err(EngineError::from)
}
