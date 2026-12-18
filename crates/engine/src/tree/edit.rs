//! What the author does to a branch that is neither moving it nor writing in it: giving it a name,
//! archiving it and taking it back. Each is one checked change through the store, over the bytes
//! that were read, and none of them touches the prose.

use std::path::{Path, PathBuf};

use vivarium_core::{
    Kit, next_order, read_branch_header, split, with_archived, with_name, with_order, with_type,
};

use super::reorder::{checked_source, find, invalid_move, read_node, siblings};
use super::scan_open;
use crate::engine::refused;
use crate::error::EngineError;
use crate::store::{Change, Directory, Store, hash};

/// The longest name a branch may be given.
const NAME_LIMIT: usize = 80;

/// Gives the branch a name, or takes the name away when `name` is `None` or blank.
pub(crate) fn rename(
    store: &mut Store,
    work: &Directory,
    kit: &Kit,
    id: &str,
    name: Option<&str>,
    open: Option<(&str, &str)>,
) -> Result<(), EngineError> {
    let name = name.map(|name| name.split_whitespace().collect::<Vec<_>>().join(" "));
    let name = name.filter(|name| !name.is_empty());
    if name
        .as_ref()
        .is_some_and(|name| name.chars().count() > NAME_LIMIT)
    {
        return Err(EngineError::Invalid("the name is too long".to_owned()));
    }
    let nodes = scan_open(work, kit);
    let node = &nodes[find(&nodes, id)?];
    let path = PathBuf::from(&node.id);
    let (before, existed) = read_node(work, node)?;
    let source = checked_source(&before, node, open)?;
    let after = with_name(source, name.as_deref()).ok_or_else(|| {
        EngineError::Invalid("the branch front matter cannot be edited".to_owned())
    })?;
    if after == source {
        return Ok(());
    }
    let change = Change {
        path,
        before: existed.then_some(before),
        after: Some(after.into_bytes()),
        permissions: None,
    };
    store.reorder(work, &[change]).map_err(refused)
}

/// Archives a branch that is not published, and the container of none that is: the file stays where it
/// is with `status: deprecated` and the day. Numbers follow from where the others stand, so nothing else
/// is written.
pub(crate) fn archive(
    store: &mut Store,
    work: &Directory,
    kit: &Kit,
    id: &str,
    day: &str,
    open: Option<(&str, &str)>,
) -> Result<(), EngineError> {
    let nodes = scan_open(work, kit);
    let at = find(&nodes, id)?;
    if published_inside(&nodes, at) {
        return Err(EngineError::Invalid(
            "a published part cannot be archived".to_owned(),
        ));
    }
    let node = &nodes[at];
    let path = PathBuf::from(&node.id);
    let (before, existed) = read_node(work, node)?;
    let source = checked_source(&before, node, open)?;
    let after = with_archived(source, Some(day)).ok_or_else(invalid_move)?;
    let changes = vec![Change {
        path,
        before: existed.then_some(before),
        after: Some(after.into_bytes()),
        permissions: None,
    }];
    store.reorder(work, &changes).map_err(refused)
}

/// How deep a folder of branches may go, and how many files it may hold, for the author to delete it whole.
const DEPTH_LIMIT: usize = 32;
const FILE_LIMIT: usize = 10_000;

/// What deleting a branch takes: the files of it and of whatever it holds, with the bytes they hold now,
/// and the folders that held them, the innermost first.
pub(crate) struct Removal {
    pub(crate) files: Vec<(PathBuf, Vec<u8>)>,
    pub(crate) folders: Vec<PathBuf>,
}

/// Reads what deleting the branch `id` takes. Nothing in it, or in what it holds, may be published, and
/// the branch in the editor must hold what is saved: a text typed and not yet saved is never deleted.
pub(crate) fn removal(
    work: &Directory,
    kit: &Kit,
    id: &str,
    open: Option<(&str, &str)>,
) -> Result<Removal, EngineError> {
    let nodes = scan_open(work, kit);
    let at = find(&nodes, id)?;
    if published_inside(&nodes, at) {
        return Err(EngineError::Invalid(
            "a published part cannot be deleted".to_owned(),
        ));
    }
    let mut taken = Removal {
        files: Vec::new(),
        folders: Vec::new(),
    };
    let node = &nodes[at];
    if node.dir.is_some() {
        let folder = Path::new(&node.id).parent().ok_or_else(invalid_move)?;
        gather(work, folder, 0, &mut taken)?;
        taken.folders.push(folder.to_path_buf());
    } else {
        taken
            .files
            .push((PathBuf::from(&node.id), work.read(Path::new(&node.id))?));
    }
    if let Some((open_id, base)) = open
        && taken
            .files
            .iter()
            .any(|(path, bytes)| path == Path::new(open_id) && hash(bytes) != base)
    {
        return Err(EngineError::ExternalEditConflict);
    }
    Ok(taken)
}

/// Every file below `folder`, and every folder in it, as the work's opened directory lists them.
fn gather(
    work: &Directory,
    folder: &Path,
    depth: usize,
    taken: &mut Removal,
) -> Result<(), EngineError> {
    if depth > DEPTH_LIMIT || taken.files.len() > FILE_LIMIT {
        return Err(EngineError::Invalid(
            "too much to delete at once".to_owned(),
        ));
    }
    let mut entries = work.entries(folder)?;
    entries.sort();
    for (name, is_folder) in entries {
        // The pictures a branch keeps beside it stay: what is brought back from «Borrados» finds them again.
        if is_folder && name.to_string_lossy().ends_with(".assets") {
            continue;
        }
        let path = folder.join(name);
        if is_folder {
            gather(work, &path, depth + 1, taken)?;
            taken.folders.push(path);
        } else {
            let bytes = work.read(&path)?;
            taken.files.push((path, bytes));
        }
    }
    Ok(())
}

/// Deletes a branch that is not published, and what it holds: its file, or its whole folder. The files
/// go in one checked change, each over the bytes that were read; the version history keeps them.
pub(crate) fn delete(
    store: &mut Store,
    work: &Directory,
    kit: &Kit,
    id: &str,
    open: Option<(&str, &str)>,
) -> Result<(), EngineError> {
    let taken = removal(work, kit, id, open)?;
    let changes: Vec<Change> = taken
        .files
        .into_iter()
        .map(|(path, bytes)| Change {
            path,
            before: Some(bytes),
            after: None,
            permissions: None,
        })
        .collect();
    store.reorder(work, &changes).map_err(refused)?;
    for folder in taken.folders {
        // A folder that still holds something the author put there stays.
        let _ = crate::store::remove_empty_dir(&work.path().join(folder));
    }
    Ok(())
}

/// Takes an archived branch back: a draft again, last among its siblings.
pub(crate) fn restore(
    store: &mut Store,
    work: &Directory,
    kit: &Kit,
    id: &str,
) -> Result<(), EngineError> {
    let path = PathBuf::from(id);
    if !super::valid_id(id) {
        return Err(EngineError::NotFound(id.to_owned()));
    }
    let before = work.read(&path)?;
    let source = std::str::from_utf8(&before).map_err(|_| invalid_move())?;
    read_branch_header(split(source).front)
        .filter(|info| info.archived)
        .ok_or_else(|| EngineError::NotFound(id.to_owned()))?;
    let nodes = scan_open(work, kit);
    let parent = holder(&nodes, &path);
    let parent = match parent {
        Some(found) => found,
        None => {
            return Err(EngineError::Invalid(
                "its container is not in the tree".to_owned(),
            ));
        }
    };
    let orders: Vec<Option<u32>> = siblings(&nodes, parent)
        .into_iter()
        .map(|i| nodes[i].order)
        .collect();
    let restored = with_archived(source, None)
        .and_then(|text| with_order(&text, next_order(&orders)))
        .ok_or_else(invalid_move)?;
    let change = Change {
        path,
        before: Some(before),
        after: Some(restored.into_bytes()),
        permissions: None,
    };
    store.reorder(work, &[change]).map_err(refused)
}

/// Whether the branch, or something it holds, is published.
fn published_inside(nodes: &[super::Node], at: usize) -> bool {
    nodes[at].published()
        || nodes
            .iter()
            .enumerate()
            .any(|(i, node)| node.parent == Some(at) && published_inside(nodes, i))
}

/// The branch whose folder holds the file: `Some(None)` at the top of the work, and `None` when the
/// folder belongs to no branch of the tree.
fn holder(nodes: &[super::Node], file: &Path) -> Option<Option<usize>> {
    let folder = if file.file_name().is_some_and(|name| name == "branch.md") {
        file.parent()?.parent()?
    } else {
        file.parent()?
    };
    if folder == Path::new("branches") {
        return Some(None);
    }
    nodes
        .iter()
        .position(|node| Path::new(&node.id).parent() == Some(folder))
        .map(Some)
}

/// Gives the branch another type, or none when `kind` is `None`. Only its `x-vivarium-level` line
/// changes. A published branch keeps its type: what was published stays what it was.
pub(crate) fn set_type(
    store: &mut Store,
    work: &Directory,
    kit: &Kit,
    id: &str,
    kind: Option<&str>,
    open: Option<(&str, &str)>,
) -> Result<(), EngineError> {
    if let Some(kind) = kind
        && kit.node_type(kind).is_none()
    {
        return Err(EngineError::Invalid(format!("unknown type {kind}")));
    }
    let nodes = scan_open(work, kit);
    let node = &nodes[find(&nodes, id)?];
    if node.published() {
        return Err(EngineError::Invalid(
            "a published branch keeps its type".to_owned(),
        ));
    }
    let path = PathBuf::from(&node.id);
    let (before, existed) = read_node(work, node)?;
    let source = checked_source(&before, node, open)?;
    let after = with_type(source, kind).ok_or_else(|| {
        EngineError::Invalid("the branch front matter cannot be edited".to_owned())
    })?;
    if after == source {
        return Ok(());
    }
    let change = Change {
        path,
        before: existed.then_some(before),
        after: Some(after.into_bytes()),
        permissions: None,
    };
    store.reorder(work, &[change]).map_err(refused)
}
