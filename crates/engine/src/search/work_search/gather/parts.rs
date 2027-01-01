//! The text of the parts, and of any branch that holds some, in reading order.

use std::io;
use std::path::{Path, PathBuf};

use super::{Doc, Gathered, Parsed, Reading, block_passages};
use crate::search::work_search::Unread;
use crate::search::work_search::types::{SearchArea, SearchGroup, SearchPlace, SearchUnread};
use crate::store;
use crate::tree::{self, Node};

pub(super) fn read(reading: &Reading<'_>, gathered: &mut Gathered) {
    let nodes = tree::scan_readable(&reading.work, reading.kit, &|file| last_good(reading, file));
    for (index, node) in nodes.iter().enumerate() {
        if let Some(dir) = node.dir.as_deref() {
            read_folder(reading, gathered, &nodes, index, dir);
        }
        if !node.headless {
            read_part(reading, gathered, &nodes, index);
        }
    }
}

/// What a file that cannot be read now last held, as the versions have it.
fn last_good(reading: &Reading<'_>, file: &Path) -> Option<Vec<u8>> {
    let path = reading.work.path().join(file);
    let inside = path.strip_prefix(reading.space).ok()?;
    store::last_saved(reading.space, inside).map(|saved| saved.bytes)
}

/// A folder that cannot be listed hides what is in it, so it is told.
fn read_folder(
    reading: &Reading<'_>,
    gathered: &mut Gathered,
    nodes: &[Node],
    index: usize,
    dir: &Path,
) {
    let Ok(relative) = dir.strip_prefix(reading.work.path()) else {
        return;
    };
    let listed = reading.work.entries(relative);
    if listed.is_err_and(|error| error.kind() != io::ErrorKind::NotFound) {
        missed(gathered, nodes, index);
    }
}

fn missed(gathered: &mut Gathered, nodes: &[Node], index: usize) {
    let id = &nodes[index].id;
    if gathered.unread.iter().any(|unread| &unread.id == id) {
        return;
    }
    gathered.unread.push(SearchUnread {
        area: SearchArea::Branches,
        id: id.clone(),
        label: missed_label(nodes, index),
        parent_label: nodes[index].parent.map(|at| nodes[at].label.clone()),
    });
}

/// The name of a branch that could not be read. When not even its header could, its file's name, after the
/// name of what holds it.
fn missed_label(nodes: &[Node], index: usize) -> String {
    let node = &nodes[index];
    if node.typed || node.title.is_some() {
        return tree::code_label(nodes, index);
    }
    let file = Path::new(&node.id);
    let named = if node.dir.is_some() {
        file.parent().and_then(Path::file_name)
    } else {
        file.file_stem()
    };
    let name = named.map_or_else(
        || node.label.clone(),
        |name| name.to_string_lossy().into_owned(),
    );
    match node.parent {
        Some(parent) => format!("{} · {name}", nodes[parent].label),
        None => name,
    }
}

fn read_part(reading: &Reading<'_>, gathered: &mut Gathered, nodes: &[Node], index: usize) {
    let node = &nodes[index];
    let verse = node.level.verse;
    let parsed = reading
        .memory
        .parsed(&reading.work, &PathBuf::from(&node.id), |source| {
            Some(Parsed::of(None, block_passages(source.to_owned(), verse)))
        });
    match parsed {
        Ok(parsed) => gathered.docs.push(doc(nodes, index, parsed)),
        Err(Unread::Unreadable) => missed(gathered, nodes, index),
        Err(Unread::Absent) => {}
    }
}

fn doc(nodes: &[Node], index: usize, parsed: Parsed) -> Doc {
    let node = &nodes[index];
    let top = std::iter::successors(Some(index), |&at| nodes[at].parent)
        .last()
        .unwrap_or(index);
    let group = &nodes[top];
    Doc {
        place: SearchPlace::Branches {
            branch_id: node.id.clone(),
            label: node.label.clone(),
            short: tree::code_label(nodes, index),
            parent_label: node.parent.map(|at| nodes[at].label.clone()),
            group_id: group.id.clone(),
            group_label: group.label.clone(),
            group_title: group.title.clone(),
            status: node.shown,
        },
        group: Some(SearchGroup {
            id: group.id.clone(),
            label: group.label.clone(),
            title: group.title.clone(),
            count: 0,
        }),
        passages: parsed.passages,
    }
}
