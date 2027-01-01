//! The roots a work holds: every file under their folder, as the lists and the search read them.

use std::fs;
use std::io;
use std::path::{Component, Path, PathBuf};
use std::sync::{Arc, Mutex};

use vivarium_core::{Document, RootHeader, split};

use super::aliases::flag_uncounted_aliases;
use super::paths::{checked_path, is_assets_folder, supersession};
use super::summary::{named, summary};
use super::{OpenRoot, Said, groups};
use crate::base::error::EngineError;
use crate::base::reads;
use crate::kit::payload::RootType;
use crate::kit::templates;
use crate::roots::Telling;
use crate::roots::payload::{RootCatalogue, RootSummary};
use crate::store;
use crate::store::layout::{DIRECTORY, concept, visible_component};

impl OpenRoot {
    /// What the root says, for the searches: its summary, the state its header gives and the words of its
    /// card, as they stand at `moment` when a run stands somewhere.
    pub(crate) fn searched(
        &self,
        types: &[RootType],
        moment: Option<&Telling<'_>>,
    ) -> Searched<'_> {
        let front = crate::roots::seen(self.document.front());
        let header = self.header_of(&front);
        let mut summary = summary(&self.id, header.as_ref(), types, self.revision.clone());
        if summary.malformed {
            summary.name = named(&summary.name, self.document.source());
        }
        Searched {
            fields: self.words(&summary, types, moment),
            status: header.as_ref().map(|header| header.status().to_owned()),
            summary,
            document: &self.document,
        }
    }
}

/// A root as the search of the work reads it.
pub(crate) struct Searched<'a> {
    pub(crate) summary: RootSummary,
    pub(crate) status: Option<String>,
    pub(crate) fields: Vec<Said>,
    pub(crate) document: &'a Document,
}

/// Every root file of a work for its search, read through the held directory: what the navigator would list,
/// and apart, the ids of the files and folders that cannot be read.
pub(crate) fn search_files(
    work: &store::Directory,
    types: &[RootType],
) -> (Vec<OpenRoot>, Vec<String>) {
    let mut found = (Vec::new(), Vec::new());
    walk_search(work, types, Path::new(DIRECTORY), &mut found);
    found.0.sort_by(|left, right| left.id.cmp(&right.id));
    share_names(&mut found.0);
    found
}

/// Gives the roots of one reading each other's names, as their own headers say them: whom they name is not read again.
fn share_names(roots: &mut [OpenRoot]) {
    let names = roots
        .iter()
        .map(|root| (PathBuf::from(&root.id), root.title()))
        .collect();
    let names = Arc::new(Mutex::new(names));
    for root in roots {
        root.names = Some(Arc::clone(&names));
    }
}

fn walk_search(
    work: &store::Directory,
    types: &[RootType],
    folder: &Path,
    found: &mut (Vec<OpenRoot>, Vec<String>),
) {
    let entries = match work.entries(folder) {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return,
        Err(_) => {
            found.1.push(folder.to_string_lossy().into_owned());
            return;
        }
    };
    for (name, directory) in entries {
        let path = folder.join(&name);
        if !visible_component(Component::Normal(&name)) {
            continue;
        }
        if directory && !is_assets_folder(&path) {
            walk_search(work, types, &path, found);
        } else if !directory && concept(&path) {
            search_file(work, types, &path, found);
        }
    }
}

fn search_file(
    work: &store::Directory,
    types: &[RootType],
    path: &Path,
    found: &mut (Vec<OpenRoot>, Vec<String>),
) {
    let Some(id) = path.to_str() else {
        return;
    };
    let Ok(bytes) = work.read(path) else {
        found.1.push(id.to_owned());
        return;
    };
    if std::str::from_utf8(&bytes).is_err() {
        found.1.push(id.to_owned());
        return;
    }
    let text = String::from_utf8_lossy(&bytes);
    let header = RootHeader::read(split(&text).front);
    let replaced = header.as_ref().and_then(supersession).is_some();
    let listed = header.is_some()
        || RootHeader::is_candidate(&text)
        || sits_in_a_type_folder(id, &text, types);
    if listed && !replaced {
        found
            .0
            .push(OpenRoot::holding(work.path(), id.to_owned(), &bytes));
    }
}

/// The roots the text can name: what the work keeps in its notebook, such as the decisions an author
/// recorded as roots, is working memory and is not in the catalogue, whatever the places that list roots.
pub(crate) fn catalogue(work: &Path, types: &[RootType]) -> Result<RootCatalogue, EngineError> {
    let named: Vec<RootType> = types
        .iter()
        .filter(|kind| !kind.notebook)
        .cloned()
        .collect();
    let mut roots: Vec<_> = root_files(work)?
        .iter()
        .filter_map(|path| scanned_root(work, path, types))
        .filter(|root| {
            !types
                .iter()
                .any(|kind| kind.notebook && kind.id == root.type_id)
        })
        .collect();
    roots.sort_by_cached_key(|root| (root.name.to_lowercase(), root.id.clone()));
    flag_uncounted_aliases(work, types, &mut roots);
    let groups = groups::catalogue(work, &named)?;
    let used: Vec<&str> = roots
        .iter()
        .map(|root| root.type_id.as_str())
        .chain(groups.iter().map(|group| group.type_id.as_str()))
        .collect();
    let types = templates::offered(work, named, &used);
    Ok(RootCatalogue {
        groups,
        types,
        roots,
    })
}

pub(crate) fn root_files(work: &Path) -> Result<Vec<PathBuf>, EngineError> {
    let mut files = Vec::new();
    let dir = checked_path(work, Path::new(DIRECTORY))?;
    if dir.exists() {
        scan(&dir, &mut files)?;
    }
    Ok(files)
}

/// Every file the list of roots reads, by its id, with what it holds: each is opened once.
pub(crate) fn root_texts(work: &Path) -> Result<Vec<(String, String)>, EngineError> {
    let text = |path: &PathBuf| {
        let id = path.strip_prefix(work).ok()?.to_str()?.to_owned();
        Some((id, reads::read_to_string(path).ok()?))
    };
    Ok(root_files(work)?.iter().filter_map(text).collect())
}

/// Whether a name is a hidden one, or no name that can be read.
fn is_hidden(name: &std::ffi::OsStr) -> bool {
    name.to_str().is_none_or(|name| name.starts_with('.'))
}

fn scan(dir: &Path, files: &mut Vec<PathBuf>) -> Result<(), EngineError> {
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        if !is_hidden(&entry.file_name()) {
            scanned_entry(&entry, files)?;
        }
    }
    Ok(())
}

fn scanned_entry(entry: &fs::DirEntry, files: &mut Vec<PathBuf>) -> Result<(), EngineError> {
    let kind = entry.file_type()?;
    let path = entry.path();
    if kind.is_dir() && !is_assets_folder(&path) {
        scan(&path, files)?;
    } else if kind.is_file() && concept(&path) {
        files.push(path);
    }
    Ok(())
}

fn scanned_root(work: &Path, path: &Path, types: &[RootType]) -> Option<RootSummary> {
    let id = path.strip_prefix(work).ok()?.to_str()?;
    let bytes = reads::read(path).ok()?;
    let header = std::str::from_utf8(&bytes)
        .ok()
        .and_then(|source| RootHeader::read(split(source).front));
    if header.as_ref().and_then(supersession).is_some() {
        return None;
    }
    let text = String::from_utf8_lossy(&bytes);
    (header.is_some() || RootHeader::is_candidate(&text) || sits_in_a_type_folder(id, &text, types))
        .then(|| {
            let mut root = summary(id, header.as_ref(), types, store::hash(&bytes));
            if root.malformed {
                root.name = named(&root.name, &text);
            }
            root
        })
}

/// A file with a readable header and no type that the author left in one of the kit's type folders:
/// it is a root that lost its type, so the navigator shows it instead of hiding it.
fn sits_in_a_type_folder(id: &str, text: &str, types: &[RootType]) -> bool {
    let in_folder = Path::new(id).components().nth(1).is_some_and(|part| {
        types
            .iter()
            .any(|kind| part.as_os_str() == Path::new(&kind.folder).as_os_str())
    });
    in_folder
        && !split(text).front.is_empty()
        && RootHeader::fault(split(text).front) == Some(vivarium_core::HeaderFault::MissingType)
}
