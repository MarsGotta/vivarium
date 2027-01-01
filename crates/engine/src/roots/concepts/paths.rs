//! Where a root is: the path its id names, the file a link names and the root that replaced it.

use std::fs;
use std::path::{Component, Path, PathBuf};

use vivarium_core::{RootHeader, split};

use crate::base::error::EngineError;
use crate::store;
use crate::store::layout::{DIRECTORY, concept, visible_component};
use crate::tree;

pub(crate) fn reference_path(id: &str, value: &str) -> Option<PathBuf> {
    let decoded = percent_encoding::percent_decode_str(value)
        .decode_utf8()
        .ok()?;
    let path = match decoded.strip_prefix('/') {
        Some(relative) => PathBuf::from(relative),
        None => Path::new(id).parent()?.join(decoded.as_ref()),
    };
    package_path(&path)
}

/// The file the link `href` of the file `id` names, by where it is now: a link is written once, and what it names may have
/// moved since.
pub(crate) fn linked_now(moves: &tree::Locations, id: &str, href: &str) -> Option<String> {
    let file = href.split('#').next().unwrap_or_default();
    let named = reference_path(id, file)?;
    Some(moves.current(named.to_str()?).to_owned())
}

fn package_path(path: &Path) -> Option<PathBuf> {
    let mut relative = PathBuf::new();
    for part in path.components() {
        match part {
            Component::Normal(name) => relative.push(name),
            Component::CurDir => {}
            Component::ParentDir if relative.pop() => {}
            _ => return None,
        }
    }
    Some(relative)
}

pub(super) fn root_path(work: &Path, id: &str) -> Result<PathBuf, EngineError> {
    let id = Path::new(id);
    let invalid = || EngineError::NotFound(id.display().to_string());
    if !id.starts_with(DIRECTORY) || !concept(id) {
        return Err(invalid());
    }
    let path = checked_path(work, id)?;
    if !path.is_file() {
        return Err(invalid());
    }
    Ok(path)
}

pub(super) fn checked_path(work: &Path, relative: &Path) -> Result<PathBuf, EngineError> {
    let mut path = work.to_owned();
    for part in relative.components() {
        let Component::Normal(name) = part else {
            return Err(EngineError::Invalid("invalid root path".to_owned()));
        };
        if name.to_str().is_none_or(|name| name.starts_with('.')) {
            return Err(EngineError::Invalid("hidden root path".to_owned()));
        }
        path.push(name);
        match fs::symlink_metadata(&path) {
            Ok(info) if info.is_symlink() => {
                return Err(EngineError::Invalid("linked root path".to_owned()));
            }
            Ok(_) => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => return Err(error.into()),
        }
    }
    Ok(path)
}

pub(super) fn supersession<'a>(header: &'a RootHeader<'_>) -> Option<&'a str> {
    (header.status() == "deprecated")
        .then(|| header.text("superseded_by"))
        .flatten()
}

pub(crate) fn live_id(directory: &store::Directory, id: &str) -> Option<String> {
    succession(directory, id)?.pop()
}

/// The root `id` and each one that replaced the one before it, up to the live one, which is the last.
pub(super) fn succession(directory: &store::Directory, id: &str) -> Option<Vec<String>> {
    let mut current = id.to_owned();
    let mut visited = Vec::new();
    while !visited.contains(&current) {
        visited.push(current.clone());
        let path = Path::new(&current);
        if !path.starts_with(DIRECTORY)
            || !concept(path)
            || !path.components().all(visible_component)
        {
            return None;
        }
        let source = directory.read(path).ok()?;
        let target = std::str::from_utf8(&source)
            .ok()
            .and_then(|source| RootHeader::read(split(source).front))
            .and_then(|header| {
                supersession(&header).and_then(|target| reference_path(&current, target))
            });
        match target {
            Some(target) => current = target.to_str()?.to_owned(),
            None => return Some(visited),
        }
    }
    None
}

/// Whether a folder is where a file keeps its own files (`<stem>.assets/`): what it holds is never a root.
pub(super) fn is_assets_folder(folder: &Path) -> bool {
    folder
        .extension()
        .is_some_and(|extension| extension == "assets")
}
