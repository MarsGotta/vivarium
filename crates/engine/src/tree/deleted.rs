//! The branches and roots the author deleted, which the version history still holds, and bringing
//! one back to the place it had.

use std::path::{Component, Path, PathBuf};

use vivarium_core::{Kit, field, read_branch_header, split, yaml_text};

use crate::base::error::EngineError;
use crate::store::{self, Change, Removed};
use crate::tree;
use crate::tree::payload::{DeletedFile, DeletedKind};

/// How many deleted files are listed: the newest ones.
pub(crate) const LISTED: usize = 200;

/// The last text of a deleted branch or root of the work, when `relative` is one of those listed.
pub(crate) fn deleted_bytes(root: &Path, work_id: &str, relative: &Path) -> Option<Vec<u8>> {
    let plain = !relative.as_os_str().is_empty()
        && relative
            .components()
            .all(|part| matches!(part, Component::Normal(_)));
    if !plain {
        return None;
    }
    let (removed, _) = removed_in(root, work_id)
        .ok()?
        .into_iter()
        .find(|(_, path)| path == relative)?;
    let bytes = store::before_removal(root, &removed)?;
    kind_of(relative, &bytes).map(|_| bytes)
}

/// What a deleted container held, when `relative` is its own file: everything else the same version took from its folder and
/// that is not there now, to be made again with it.
pub(crate) fn held_with(
    root: &Path,
    work: &store::Directory,
    work_id: &str,
    relative: &Path,
) -> Result<Vec<Change>, EngineError> {
    let Some(folder) = relative
        .parent()
        .filter(|_| relative.ends_with("branch.md"))
    else {
        return Ok(Vec::new());
    };
    let removed = removed_in(root, work_id)?;
    let own = removed.iter().find(|(_, path)| path == relative);
    let Some(version) = own.map(|(removed, _)| &removed.version) else {
        return Ok(Vec::new());
    };
    let with_it = removed.iter().filter(|(removed, path)| {
        removed.version == *version && path != relative && path.starts_with(folder)
    });
    let mut held = Vec::new();
    for (removed, path) in with_it {
        if !work.has_name(path)? {
            held.push(made_again(root, removed, path)?);
        }
    }
    Ok(held)
}

fn made_again(root: &Path, removed: &Removed, path: &Path) -> Result<Change, EngineError> {
    let bytes = store::before_removal(root, removed)
        .ok_or_else(|| EngineError::Io("a deleted file could not be read".to_owned()))?;
    Ok(Change {
        path: path.to_path_buf(),
        before: None,
        after: Some(bytes),
        permissions: None,
    })
}

/// The files the work lost, with their paths from the work's folder.
pub(crate) fn removed_in(
    root: &Path,
    work_id: &str,
) -> Result<Vec<(Removed, PathBuf)>, EngineError> {
    let removed = store::removed_under(root, work_id)
        .ok_or_else(|| EngineError::Io("the deleted files could not be read".to_owned()))?;
    Ok(removed
        .into_iter()
        .filter_map(|removed| {
            let relative = Path::new(&removed.path)
                .strip_prefix(work_id)
                .ok()?
                .to_path_buf();
            let plain = relative
                .components()
                .all(|part| matches!(part, Component::Normal(name) if !name.as_encoded_bytes().starts_with(b".")));
            (plain && relative.extension().is_some_and(|ext| ext == "md"))
                .then_some((removed, relative))
        })
        .collect())
}

/// Each of these with what it held before it was removed, asked of git all at once. One whose text git does not give is
/// left out.
pub(crate) fn held_before<'a>(
    root: &Path,
    removed: &'a [(Removed, PathBuf)],
) -> impl Iterator<Item = (&'a Removed, &'a Path, Vec<u8>)> + use<'a> {
    let held = store::before_removals(root, removed.iter().map(|(removed, _)| removed));
    removed.iter().filter_map(move |(removed, relative)| {
        let bytes = held.get(&removed.blob)?.clone();
        Some((removed, relative.as_path(), bytes))
    })
}

/// Whether the path holds exactly what the deleted file held: it was brought back and waits for its
/// version. Anything else there, a link or a folder included, has taken the place.
pub(crate) fn is_brought_back(work: &store::Directory, relative: &Path, bytes: &[u8]) -> bool {
    work.read(relative).is_ok_and(|now| now == bytes)
}

/// What the file was: a branch by its front matter, a root by where it lived.
pub(crate) fn kind_of(relative: &Path, bytes: &[u8]) -> Option<DeletedKind> {
    let source = std::str::from_utf8(bytes).ok()?;
    let front = split(source).front;
    if field(front, "type").as_deref() == Some("Branch") {
        Some(DeletedKind::Branch)
    } else {
        relative.starts_with("roots").then_some(DeletedKind::Root)
    }
}

/// The name with where it was: the chapter and the episode it sat in, as the tree names them now,
/// such as «8 · Aida › Parte (IV)». A branch whose container is gone keeps its name alone.
pub(crate) fn in_place(nodes: &[tree::Node], relative: &Path, name: &str) -> String {
    let parent = relative
        .parent()
        .map(|folder| folder.join("branch.md").to_string_lossy().into_owned());
    let at = parent.and_then(|id| nodes.iter().position(|node| node.id == id));
    let Some(at) = at else {
        return name.to_owned();
    };
    let trail = tree::trail(nodes, at);
    let from = trail.len().saturating_sub(1);
    let mut places = trail[from..].to_vec();
    places.push(name.to_owned());
    places.join(" › ")
}

/// The deleted file as the list shows it, unless it is back already. A branch that says no name, title or label is called what
/// the tree of `nodes` would call it, and one of no type by the name of its file or its folder.
pub(crate) fn describe(
    removed: &Removed,
    relative: &Path,
    bytes: &[u8],
    work: &store::Directory,
    nodes: &[tree::Node],
    kit: &Kit,
) -> Option<DeletedFile> {
    if is_brought_back(work, relative, bytes) {
        return None;
    }
    let kind = kind_of(relative, bytes)?;
    let source = std::str::from_utf8(bytes).ok()?;
    let front = split(source).front;
    let stem = relative
        .file_stem()
        .map(|stem| stem.to_string_lossy().into_owned())?;
    let named = |key: &str| {
        yaml_text(front, key)
            .map(|text| text.trim().to_owned())
            .filter(|text| !text.is_empty())
    };
    let id = relative.to_string_lossy().into_owned();
    let name = match kind {
        DeletedKind::Branch => read_branch_header(front)
            .and_then(|info| {
                let said = info.name.clone().or_else(|| info.title.clone());
                said.or_else(|| info.label.clone())
                    .or_else(|| tree::label_if_back(nodes, kit, &id, info))
            })
            .unwrap_or_else(|| {
                // A container is its folder: its own file is always «branch».
                let folder = relative
                    .parent()
                    .filter(|_| relative.ends_with("branch.md"));
                let folder = folder.and_then(Path::file_name);
                folder.map_or(stem, |name| name.to_string_lossy().into_owned())
            }),
        DeletedKind::Root => named("title").unwrap_or(stem),
    };
    Some(DeletedFile {
        id,
        kind,
        name,
        at: removed.committed,
    })
}
