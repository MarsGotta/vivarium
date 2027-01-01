use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use vivarium_core::{RootHeader, quote, split};

use super::{OpenRoot, reference_path, root_slug, supersession};
use crate::base::error::EngineError;
use crate::kit::payload::RootType;
use crate::roots;
use crate::roots::payload::RootGroup;
use crate::store::assets::{self, AssetsMove};
use crate::store::layout::{DIRECTORY, concept, visible_component};
use crate::store::{self, Directory, Store};

const GROUP_INDEX: &str = "index.md";

fn type_folder(kind: &RootType) -> PathBuf {
    Path::new(DIRECTORY).join(&kind.folder)
}

pub(crate) fn membership(root: &Path) -> Option<String> {
    let parent = root.parent()?;
    (parent.components().count() > 2).then(|| {
        parent
            .components()
            .take(3)
            .collect::<PathBuf>()
            .to_string_lossy()
            .into_owned()
    })
}

pub(super) fn catalogue(work: &Path, types: &[RootType]) -> Result<Vec<RootGroup>, EngineError> {
    let directory = Directory::open(work)?;
    let mut groups = Vec::new();
    for kind in types {
        let folder = type_folder(kind);
        let entries = match directory.entries(&folder) {
            Ok(entries) => entries,
            Err(error) if error.kind() == ErrorKind::NotFound => continue,
            Err(error) => return Err(error.into()),
        };
        groups.extend(entries.into_iter().filter_map(|(name, is_directory)| {
            let path = folder.join(&name);
            if !is_directory || !path.components().all(visible_component) || is_media_folder(&name)
            {
                return None;
            }
            let name = group_name(&directory, &path)
                .unwrap_or_else(|| name.to_string_lossy().into_owned());
            Some(RootGroup {
                id: path.to_str()?.to_owned(),
                type_id: kind.id.clone(),
                name,
            })
        }));
    }
    groups.sort_by_cached_key(|group| (group.name.to_lowercase(), group.id.clone()));
    Ok(groups)
}

/// Where the groups of the roots are named, whether such a file is there or not, by its place in the work.
pub(crate) fn index_files(work: &Directory) -> Vec<PathBuf> {
    let folders = |parent: PathBuf| -> Vec<PathBuf> {
        let entries = work.entries(&parent).unwrap_or_default();
        let folders = entries.into_iter().filter(|(_, folder)| *folder);
        folders.map(|(name, _)| parent.join(name)).collect()
    };
    folders(DIRECTORY.into())
        .into_iter()
        .flat_map(folders)
        .map(|group| group.join(GROUP_INDEX))
        .collect()
}

/// A folder that holds the media of the root beside it (`nora-vance.assets`), not a group of roots.
fn is_media_folder(name: &std::ffi::OsStr) -> bool {
    name.to_str().is_some_and(|name| name.ends_with(".assets"))
}

fn group_name(directory: &Directory, group: &Path) -> Option<String> {
    let source = String::from_utf8(directory.read(&group.join(GROUP_INDEX)).ok()?).ok()?;
    RootHeader::read(split(&source).front)?
        .text("title")
        .map(str::to_owned)
}

pub(crate) fn create_group(
    store: &mut Store,
    work: &Directory,
    kind: &RootType,
    name: &str,
) -> Result<(), EngineError> {
    let name = name.trim();
    if name.is_empty() || name.chars().any(char::is_control) {
        return Err(EngineError::Invalid("invalid root group name".to_owned()));
    }
    let folder = type_folder(kind).join(root_slug(name));
    if work.has_name(&folder)? {
        return Err(EngineError::Invalid(
            "the root group already exists".to_owned(),
        ));
    }
    let source = format!("---\ntype: RootGroup\ntitle: {}\n---\n", quote(name));
    store.create_inside(work, &folder.join(GROUP_INDEX), source.as_bytes(), true)?;
    Ok(())
}

pub(super) fn folder_for(
    work: &Directory,
    kind: &RootType,
    group: Option<&str>,
) -> Result<PathBuf, EngineError> {
    let folder = type_folder(kind);
    let Some(group) = group else {
        return Ok(folder);
    };
    let path = Path::new(group);
    if path.parent() != Some(folder.as_path()) || !path.components().all(visible_component) {
        return Err(EngineError::Invalid(
            "the group must belong to this root type".to_owned(),
        ));
    }
    work.entries(path)?;
    Ok(path.to_owned())
}

pub(crate) fn move_to_group(
    store: &mut Store,
    work: &Directory,
    kind: &RootType,
    root_id: &str,
    group: &str,
    base: &str,
) -> Result<OpenRoot, EngineError> {
    let from = Path::new(root_id);
    let source = movable_source(work, kind, from, base)?;
    let folder = folder_for(work, kind, Some(group))?;
    if from.parent() == Some(folder.as_path()) {
        return OpenRoot::read(work.path(), root_id);
    }
    let (to, stub) = vacant_target(work, kind, from, &folder)?;
    let id = to.to_str().ok_or_else(super::unreadable)?;
    let (pictures, carried) = carry_pictures(work, root_id, id)?;
    let moved = rebase(work, &source, (root_id, id, carried.as_ref()), kind).ok_or_else(|| {
        EngineError::Invalid("the root has metadata that cannot be moved independently".to_owned())
    })?;
    let carrying = carried.as_ref().map(|folder| (pictures.as_slice(), folder));
    store.relocate_root(work, (from, &to), base, (moved, stub), carrying)?;
    OpenRoot::read(work.path(), id)
}

/// What carries the root's folder of pictures with it: the checked changes that move it and the folder moved. A place already in use, or
/// a folder too big to carry, leaves the pictures where they are, and the root's paths then lead back to them.
fn carry_pictures(
    work: &Directory,
    from: &str,
    to: &str,
) -> Result<(Vec<store::Change>, Option<AssetsMove>), EngineError> {
    let mut pictures = Vec::new();
    match assets::carry(work, (from, to), &mut pictures) {
        Ok(carried) => Ok((pictures, carried)),
        Err(EngineError::Invalid(_)) => Ok((Vec::new(), None)),
        Err(error) => Err(error),
    }
}

fn vacant_target(
    work: &Directory,
    kind: &RootType,
    from: &Path,
    folder: &Path,
) -> Result<(PathBuf, String), EngineError> {
    let stem = from
        .file_stem()
        .and_then(|name| name.to_str())
        .ok_or_else(super::unreadable)?;
    for number in 1..=u32::MAX {
        let name = if number == 1 {
            format!("{stem}.md")
        } else {
            format!("{stem}-{number}.md")
        };
        let to = folder.join(name);
        let id = to.to_str().ok_or_else(super::unreadable)?;
        let stub = points_to(&kind.id, id);
        match work.read(&to) {
            Ok(bytes) if bytes == stub.as_bytes() => return Ok((to, stub)),
            Ok(_) => {}
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok((to, stub)),
            Err(error) => return Err(error.into()),
        }
    }
    super::no_filename()
}

/// The file a root leaves at its old place, which only says where it is now.
pub(crate) fn points_to(type_id: &str, id: &str) -> String {
    format!(
        "---\ntype: {}\nstatus: deprecated\nsuperseded_by: {}\n---\n",
        quote(type_id),
        quote(&bundle_path(id))
    )
}

fn movable_source(
    work: &Directory,
    kind: &RootType,
    path: &Path,
    base: &str,
) -> Result<String, EngineError> {
    if !path.starts_with(type_folder(kind))
        || !concept(path)
        || !path.components().all(visible_component)
    {
        return Err(EngineError::Invalid("invalid root path".to_owned()));
    }
    let bytes = work.read(path)?;
    if store::hash(&bytes) != base {
        return Err(EngineError::ExternalEditConflict);
    }
    let source = String::from_utf8(bytes).map_err(std::io::Error::other)?;
    let header = RootHeader::read(split(&source).front).ok_or_else(super::unreadable)?;
    if supersession(&header).is_some() || header.text("type") != Some(kind.id.as_str()) {
        return Err(EngineError::Invalid(
            "invalid root for this group".to_owned(),
        ));
    }
    drop(header);
    Ok(source)
}

/// The root's text for its new place. `carry` says the media folder moves with the file, so that only its name follows; otherwise the
/// media paths lead back to where the files are.
fn rebase(
    work: &Directory,
    source: &str,
    (from, to, carried): (&str, &str, Option<&AssetsMove>),
    kind: &RootType,
) -> Option<String> {
    let parts = split(source);
    let path = |value: &str| destination(value, from, to, |_| true);
    let resource = |value: &str| {
        destination(value, from, to, |resolved| {
            value.starts_with("./")
                || value.starts_with("../")
                || work.open_regular(resolved).is_ok()
        })
    };
    let mut front = parts.front.to_owned();
    for field in ["sources", "resource", "computation", "executor", "attester"] {
        let rewritten = RootHeader::read(&front)?.rewrite_paths(field, &["resource"], resource)?;
        front = rewritten;
    }
    for field in kind
        .fields
        .iter()
        .filter(|field| !field.references.is_empty())
    {
        let columns: Vec<_> = field.columns.iter().map(String::as_str).collect();
        let rewritten = RootHeader::read(&front)?.rewrite_paths(&field.key, &columns, path)?;
        front = rewritten;
    }
    let front = roots::rebase_new(&front, resource)?;
    media_paths(
        &format!("{}{front}{}", parts.bom, parts.body),
        (from, to, carried),
    )
}

/// The media paths of a root that moves: with its folder (`carry`) only the folder's name follows; otherwise they lead back to the files.
fn media_paths(
    source: &str,
    (from, to, carried): (&str, &str, Option<&AssetsMove>),
) -> Option<String> {
    match carried {
        Some(folder) => roots::carry_paths(source, folder.names()?),
        None => roots::follow_move(source, from, to),
    }
}

fn destination(
    value: &str,
    from: &str,
    to: &str,
    is_path: impl FnOnce(&Path) -> bool,
) -> Option<String> {
    let end = value.find(['?', '#']).unwrap_or(value.len());
    let path = &value[..end];
    if path.is_empty() || path.starts_with('/') || path.contains(':') {
        return None;
    }
    let resolved = reference_path(from, path)?;
    if !is_path(&resolved) || reference_path(to, path).as_ref() == Some(&resolved) {
        return None;
    }
    Some(format!(
        "{}{}",
        bundle_path(resolved.to_str()?),
        &value[end..]
    ))
}

fn bundle_path(id: &str) -> String {
    const RESERVED: &percent_encoding::AsciiSet = &percent_encoding::NON_ALPHANUMERIC
        .remove(b'-')
        .remove(b'.')
        .remove(b'_')
        .remove(b'~')
        .remove(b'/');
    format!("/{}", percent_encoding::utf8_percent_encode(id, RESERVED))
}
