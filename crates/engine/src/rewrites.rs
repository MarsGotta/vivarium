//! What the author redid in a published part, kept in the notebook as it happens, or as the work is
//! published again when it comes out whole: one entry for each passage, with how it read and how it
//! reads now, under the day. The reason is the entry's own text,
//! written by the author when she likes and never by Vivarium.

use std::path::{Path, PathBuf};

use vivarium_core::{Rewrite, markdown_prose, quote, rewritten_passages, split};

use crate::error::EngineError;
use crate::kit::DecisionsConfig;
use crate::notebook::{self, AFTER, BEFORE, NotebookEntry, REVISION};
use crate::store::{Change, Directory, Store};

/// How much of a passage names its entry.
const EXCERPT: usize = 40;

/// One opening of a published part that is being redone.
pub(crate) struct Redone<'a> {
    /// The part's identifier.
    pub(crate) about: &'a str,
    /// What the part is called on one line.
    pub(crate) name: &'a str,
    /// The day.
    pub(crate) day: &'a str,
    /// The part's source as it was when the author unlocked it.
    pub(crate) from: &'a str,
    /// Its source as saved now.
    pub(crate) to: &'a str,
}

/// Brings the entries of this opening up to what the part says now. An entry the author gave a reason
/// keeps it; one for a passage that reads as before again, with no reason, goes.
///
/// # Errors
/// When the notebook cannot be written.
pub(crate) fn record(
    store: &mut Store,
    work: &Directory,
    keys: &DecisionsConfig,
    redone: &Redone<'_>,
) -> Result<(), EngineError> {
    let passages = rewritten_passages(redone.from, redone.to);
    let mine: Vec<NotebookEntry> = notebook::read_entries(work, keys)
        .into_iter()
        .filter(|entry| entry.kind == REVISION && entry.about.as_deref() == Some(redone.about))
        .filter(|entry| entry.date.as_deref() == Some(redone.day))
        .filter(|entry| {
            entry
                .before
                .as_ref()
                .is_some_and(|before| redone.from.contains(before.lines().next().unwrap_or("")))
        })
        .collect();
    for passage in &passages {
        match mine
            .iter()
            .find(|entry| entry.before.as_deref() == Some(&passage.before))
        {
            Some(entry) => update(store, work, entry, &passage.after)?,
            None => write(store, work, keys, redone, passage)?,
        }
    }
    for entry in &mine {
        let gone = !passages
            .iter()
            .any(|passage| entry.before.as_deref() == Some(&passage.before));
        if gone && entry.text.trim().is_empty() {
            remove(store, work, entry)?;
        }
    }
    Ok(())
}

/// Notes every passage of a text that is being published again with other words. Nothing written
/// before is touched.
///
/// # Errors
/// When the notebook cannot be written.
pub(crate) fn note(
    store: &mut Store,
    work: &Directory,
    keys: &DecisionsConfig,
    redone: &Redone<'_>,
) -> Result<(), EngineError> {
    rewritten_passages(redone.from, redone.to)
        .iter()
        .try_for_each(|passage| write(store, work, keys, redone, passage))
}

fn update(
    store: &mut Store,
    work: &Directory,
    entry: &NotebookEntry,
    after: &str,
) -> Result<(), EngineError> {
    if entry.after.as_deref() == Some(after) {
        return Ok(());
    }
    let path = Path::new(&entry.id);
    let source = String::from_utf8(work.read(path)?)
        .map_err(|_| EngineError::Invalid("the entry is not UTF-8 text".to_owned()))?;
    let front = split(&source).front;
    let Some(line) = front.lines().find(|line| line.starts_with(AFTER)) else {
        return Ok(());
    };
    let next = source.replacen(line, &format!("{AFTER}: {}", quote(after)), 1);
    store
        .write_inside(work, path, next.as_bytes(), &entry.revision)
        .map_err(crate::engine::refused)
}

fn write(
    store: &mut Store,
    work: &Directory,
    keys: &DecisionsConfig,
    redone: &Redone<'_>,
    passage: &Rewrite,
) -> Result<(), EngineError> {
    let title = format!("{}: {}", redone.name, excerpt(&passage.before));
    let lines = [
        (keys.notebook.date.as_str(), redone.day),
        (keys.notebook.about.as_str(), redone.about),
        (BEFORE, &passage.before),
        (AFTER, &passage.after),
    ];
    notebook::create_with(store, work, keys, REVISION, &title, &lines).map(drop)
}

fn remove(store: &mut Store, work: &Directory, entry: &NotebookEntry) -> Result<(), EngineError> {
    let path = PathBuf::from(&entry.id);
    let change = Change {
        before: Some(work.read(&path)?),
        path,
        after: None,
        permissions: None,
    };
    store
        .reorder(work, &[change])
        .map_err(crate::engine::refused)
}

/// The first words of a passage, without its marks.
fn excerpt(passage: &str) -> String {
    let plain = markdown_prose(passage);
    let plain = plain.split_whitespace().collect::<Vec<_>>().join(" ");
    if plain.chars().count() <= EXCERPT {
        return plain;
    }
    let cut: String = plain.chars().take(EXCERPT).collect();
    let whole = cut.rsplit_once(' ').map_or(cut.as_str(), |(head, _)| head);
    format!("{whole}…")
}
