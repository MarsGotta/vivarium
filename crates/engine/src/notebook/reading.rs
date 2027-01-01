//! The entries a work holds: what each folder lists, what the team may read and what cannot be read.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use vivarium_core::{RootHeader, split};

use super::{DECISION, KindDef, NOTE, NotebookEntry, UnreadableNote, entry_of};
use crate::kit::DecisionsConfig;
use crate::roots::{self, RootSource, root_sources};
use crate::store::Directory;
use crate::store::layout::NOTEBOOK;

fn read_text(work: &Directory, id: &Path) -> Option<String> {
    String::from_utf8(work.read(id).ok()?).ok()
}

fn files_of(work: &Directory, folder: &str) -> Vec<PathBuf> {
    let base = Path::new(NOTEBOOK).join(folder);
    let mut found: Vec<PathBuf> = work
        .entries(&base)
        .unwrap_or_default()
        .into_iter()
        .filter(|(name, directory)| {
            let name = name.to_string_lossy();
            !directory
                && name.ends_with(".md")
                && !name.starts_with('.')
                && name != "index.md"
                && name != "log.md"
        })
        .map(|(name, _)| base.join(name))
        .collect();
    found.sort();
    found
}

/// The entries a kind keeps as files of its own folder, as the folder lists them.
pub(crate) fn filed(
    work: &Directory,
    keys: &DecisionsConfig,
    kind: &KindDef,
) -> Vec<NotebookEntry> {
    let entry = |path: PathBuf| {
        let id = path.to_string_lossy().into_owned();
        let source = read_text(work, &path)?;
        entry_of(keys, &kind.id, &id, &source, false)
    };
    files_of(work, &kind.folder)
        .into_iter()
        .filter_map(entry)
        .collect()
}

/// Every entry of the notebook, in both places: the files under `notebook/` and the decisions that are
/// roots. Newest first inside a kind; what has no day comes last.
pub(crate) fn read_entries(work: &Directory, keys: &DecisionsConfig) -> Vec<NotebookEntry> {
    entries_among(work, keys, &root_sources(work))
}

/// [`read_entries`] for whoever has the roots read already.
pub(crate) fn entries_among(
    work: &Directory,
    keys: &DecisionsConfig,
    roots: &[RootSource],
) -> Vec<NotebookEntry> {
    let mut found = Vec::new();
    for kind in keys.kinds() {
        found.extend(filed(work, keys, &kind));
    }
    for root in roots {
        let is_decision = RootHeader::read(split(root.seen()).front)
            .is_some_and(|header| header.text("type") == Some(keys.decision_type.as_str()));
        if is_decision {
            found.extend(entry_of(keys, DECISION, &root.id, &root.source, true));
        }
    }
    newest_first(&mut found);
    found
}

/// The order of a kind's entries: newest first, a note by the day it was last edited, and what has no day last.
pub(crate) fn newest_first(found: &mut [NotebookEntry]) {
    let day = |entry: &NotebookEntry| entry.edited.clone().or_else(|| entry.date.clone());
    found.sort_by(|left, right| {
        day(right)
            .cmp(&day(left))
            .then_with(|| left.title.to_lowercase().cmp(&right.title.to_lowercase()))
            .then_with(|| left.id.cmp(&right.id))
    });
}

/// Every file of the notebook as its kind and its id, unread.
pub(crate) fn listed(work: &Directory, keys: &DecisionsConfig) -> Vec<(String, PathBuf)> {
    let files = |kind: KindDef| {
        let found = files_of(work, &kind.folder).into_iter();
        found.map(move |path| (kind.id.clone(), path))
    };
    keys.kinds().into_iter().flat_map(files).collect()
}

/// The entries an assistant may be given: every reader that feeds a model takes them from here, or
/// leaves out the ones of [`kept_from_team`].
pub(crate) fn read_team_entries(work: &Directory, keys: &DecisionsConfig) -> Vec<NotebookEntry> {
    let mut entries = read_entries(work, keys);
    let kept = kept_from_team(work, &entries);
    entries.retain(|entry| !kept.contains(&entry.id));
    entries
}

/// The ids of the entries the author keeps from the team: the one that says
/// `x-vivarium-context: never`, and the one that says anything of a root she keeps, under any key of
/// its header. A header that cannot be read says neither.
pub(crate) fn kept_from_team(work: &Directory, entries: &[NotebookEntry]) -> BTreeSet<String> {
    let headers = entries.iter().filter_map(|entry| {
        let bytes = work.read(Path::new(&entry.id)).ok()?;
        let source = String::from_utf8_lossy(&bytes).into_owned();
        Some((entry.id.as_str(), source))
    });
    let mut kept = roots::headers_speaking_of_kept(work, headers);
    // Old notes say who and what they are about in their text, not in their header.
    let in_the_text = entries.iter().flat_map(|entry| {
        let said = [&entry.about, &entry.who, &entry.until]
            .into_iter()
            .flatten();
        said.map(|said| (entry.id.as_str(), said.as_str()))
    });
    kept.extend(roots::speaking_of_kept(work, in_the_text));
    let marked = entries
        .iter()
        .filter(|entry| says_never(work, &entry.id) || roots::kept_from_team(work, &entry.id));
    kept.extend(marked.map(|entry| entry.id.clone()));
    kept
}

/// Whether the entry's own header keeps it back. One whose file cannot be read is not offered.
fn says_never(work: &Directory, id: &str) -> bool {
    work.read(Path::new(id)).map_or(true, |bytes| {
        let source = String::from_utf8_lossy(&bytes);
        RootHeader::keeps_back(split(&source).front)
    })
}

/// A file of the notebook, and the kind its folder says it is, or nothing when the id is not one.
pub(super) fn kind_of_path(keys: &DecisionsConfig, id: &str) -> Option<KindDef> {
    let path = Path::new(id);
    let mut parts = path.components();
    let (first, second) = (parts.next()?, parts.next()?);
    (first.as_os_str() == NOTEBOOK && parts.count() == 1)
        .then(|| {
            keys.kinds()
                .into_iter()
                .find(|kind| second.as_os_str() == Path::new(&kind.folder).as_os_str())
        })
        .flatten()
}

/// Whether the id is that of a file of the notebook's notes.
pub(crate) fn is_note(keys: &DecisionsConfig, id: &str) -> bool {
    kind_of_path(keys, id).is_some_and(|kind| kind.id == NOTE)
}

/// The notes that are there and cannot be read.
pub(crate) fn unreadable_notes(work: &Directory, keys: &DecisionsConfig) -> Vec<UnreadableNote> {
    let folder = keys.kind(NOTE).map(|kind| kind.folder).unwrap_or_default();
    files_of(work, &folder)
        .into_iter()
        .filter_map(|path| {
            let id = path.to_string_lossy().into_owned();
            let read =
                read_text(work, &path).and_then(|source| entry_of(keys, NOTE, &id, &source, false));
            let title = path.file_stem()?.to_string_lossy().into_owned();
            read.is_none().then_some(UnreadableNote { id, title })
        })
        .collect()
}

pub(super) fn is_legacy(work: &Directory, keys: &DecisionsConfig, id: &str) -> bool {
    root_sources(work).iter().any(|root| {
        root.id == id
            && RootHeader::read(split(root.seen()).front)
                .is_some_and(|header| header.text("type") == Some(keys.decision_type.as_str()))
    })
}
