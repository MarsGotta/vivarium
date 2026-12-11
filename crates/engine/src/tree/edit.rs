//! What the author does to a branch that is neither moving it nor writing in it: giving it a name,
//! archiving it and taking it back. Each is one checked change through the store, over the bytes
//! that were read, and none of them touches the prose.

use std::path::{Path, PathBuf};

use vivarium_core::{
    Kit, Status, next_order, read_branch_header, split, with_archived, with_name, with_order,
};

use super::reorder::{checked_source, edit_order, find, invalid_move, siblings};
use super::{Node, scan_open};
use crate::engine::refused;
use crate::error::EngineError;
use crate::store::{Change, Directory, Store};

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
    let before = work.read(&path)?;
    let source = checked_source(&before, node, kit, open)?;
    let after = with_name(source, name.as_deref()).ok_or_else(|| {
        EngineError::Invalid("the branch front matter cannot be edited".to_owned())
    })?;
    if after == source {
        return Ok(());
    }
    let change = Change {
        path,
        before: Some(before),
        after: Some(after.into_bytes()),
        permissions: None,
    };
    store.reorder(work, &[change]).map_err(refused)
}

/// Archives a branch that is not published, and the container of none that is: the file stays where it
/// is with `status: deprecated` and the day, and the siblings after it are numbered again.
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
    let before = work.read(&path)?;
    let source = checked_source(&before, node, kit, open)?;
    let after = with_archived(source, Some(day)).ok_or_else(invalid_move)?;
    let mut changes = vec![Change {
        path,
        before: Some(before),
        after: Some(after.into_bytes()),
        permissions: None,
    }];
    let later = siblings(&nodes, node.parent, &node.level.id)
        .into_iter()
        .filter(|&i| i != at)
        .enumerate();
    for (position, i) in later {
        if nodes[i].saved_status == Some(Status::Stable) {
            continue;
        }
        edit_order(
            work,
            kit,
            &nodes[i],
            &nodes[i].id,
            position,
            open,
            &mut changes,
        )?;
    }
    store.reorder(work, &changes).map_err(refused)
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
    let info = read_branch_header(split(source).front)
        .filter(|info| info.archived && kit.level(&info.level).is_some())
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
    let orders: Vec<Option<u32>> = siblings(&nodes, parent, &info.level)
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
fn published_inside(nodes: &[Node], at: usize) -> bool {
    nodes[at].saved_status == Some(Status::Stable)
        || nodes
            .iter()
            .enumerate()
            .any(|(i, node)| node.parent == Some(at) && published_inside(nodes, i))
}

/// The branch whose folder holds the file: `Some(None)` at the top of the work, and `None` when the
/// folder belongs to no branch of the tree.
fn holder(nodes: &[Node], file: &Path) -> Option<Option<usize>> {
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
