//! What the author does to a branch that is neither moving it nor writing in it: giving it a name,
//! archiving it and taking it back. Each is worked out as one change over the bytes that were read,
//! and none of them touches the prose.

use std::path::{Path, PathBuf};

use vivarium_core::{
    Kit, next_order, read_branch_header, split, with_archived, with_name, with_order, with_type,
};

use super::reorder::{self, Planned, checked_source, find, invalid_move, read_node, siblings};
use super::{Locations, folder, scan_open};
use crate::base::error::EngineError;
use crate::store::{Change, Directory, hash, layout};

/// The longest name a branch may be given.
const NAME_LIMIT: usize = 80;

/// The change that leaves `after` in the file of the branch `id`, which held `before` when it existed.
fn rewritten(id: &str, (before, existed): (Vec<u8>, bool), after: String) -> Planned {
    let mut planned = Planned {
        to: id.to_owned(),
        ..Planned::default()
    };
    if before != after.as_bytes() {
        planned.changes.push(Change {
            path: PathBuf::from(id),
            before: existed.then_some(before),
            after: Some(after.into_bytes()),
            permissions: None,
        });
    }
    planned
}

/// A branch's name as it is kept: its spaces collapsed, none when it is blank. Refused when it is too long.
pub(crate) fn branch_name(name: Option<&str>) -> Result<Option<String>, EngineError> {
    let name = name.map(|name| name.split_whitespace().collect::<Vec<_>>().join(" "));
    let name = name.filter(|name| !name.is_empty());
    let long = |name: &String| name.chars().count() > NAME_LIMIT;
    if name.as_ref().is_some_and(long) {
        let why = format!("the name is too long: it takes {NAME_LIMIT} letters at most");
        return Err(EngineError::Invalid(why));
    }
    Ok(name)
}

/// Gives the branch a name, or takes the name away when `name` is `None` or blank.
pub(crate) fn rename(
    work: &Directory,
    kit: &Kit,
    id: &str,
    name: Option<&str>,
    open: Option<(&str, &str)>,
) -> Result<Planned, EngineError> {
    let name = branch_name(name)?;
    let nodes = scan_open(work, kit);
    let node = &nodes[find(&nodes, id)?];
    let held = read_node(work, node)?;
    let source = checked_source(&held.0, node, open)?;
    let after = with_name(&source, name.as_deref()).ok_or_else(|| {
        EngineError::Invalid("the branch front matter cannot be edited".to_owned())
    })?;
    Ok(rewritten(id, held, after))
}

/// Archives a branch that is not published, and the container of none that is: the file stays where it
/// is with `status: deprecated` and the day. Numbers follow from where the others stand, so nothing else
/// is written.
pub(crate) fn archive(
    work: &Directory,
    kit: &Kit,
    id: &str,
    day: &str,
    open: Option<(&str, &str)>,
) -> Result<Planned, EngineError> {
    let nodes = scan_open(work, kit);
    let at = find(&nodes, id)?;
    if published_inside(&nodes, at) {
        return Err(EngineError::Invalid(
            "a published part cannot be archived".to_owned(),
        ));
    }
    let node = &nodes[at];
    let held = read_node(work, node)?;
    let source = checked_source(&held.0, node, open)?;
    let after = with_archived(&source, Some(day)).ok_or_else(invalid_move)?;
    Ok(rewritten(id, held, after))
}

/// Reads what deleting the branch `id` takes. Nothing in it, or in what it holds, may be published, and
/// the branch in the editor must hold what is saved: a text typed and not yet saved is never deleted.
pub(crate) fn removal(
    work: &Directory,
    kit: &Kit,
    id: &str,
    open: Option<(&str, &str)>,
) -> Result<folder::Contents, EngineError> {
    let nodes = scan_open(work, kit);
    let at = find(&nodes, id)?;
    if published_inside(&nodes, at) {
        return Err(EngineError::Invalid(
            "a published part cannot be deleted".to_owned(),
        ));
    }
    let node = &nodes[at];
    let taken = if node.dir.is_some() {
        folder::contents(work, Path::new(&node.id).parent().ok_or_else(invalid_move)?)?
    } else {
        folder::Contents {
            files: vec![(PathBuf::from(&node.id), work.read(Path::new(&node.id))?)],
            folders: Vec::new(),
        }
    };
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

/// Takes away a branch that is not published, and what it holds: its file, or its whole folder. The
/// version history keeps them.
pub(crate) fn delete(
    work: &Directory,
    kit: &Kit,
    id: &str,
    open: Option<(&str, &str)>,
) -> Result<Planned, EngineError> {
    let taken = removal(work, kit, id, open)?;
    let named = taken.files.iter().filter_map(|(path, _)| path.to_str());
    // A name that goes stays taken: what was kept of the branch, and its versions, are not a new one's.
    let spent: Vec<_> = named.map(|id| (id.to_owned(), id.to_owned())).collect();
    let spent = Locations::read(work)?.moved_all(&spent)?;
    let gone = taken.files.into_iter().map(|(path, bytes)| Change {
        path,
        before: Some(bytes),
        after: None,
        permissions: None,
    });
    Ok(Planned {
        to: id.to_owned(),
        changes: gone.chain([spent]).collect(),
        folders: taken.folders,
        ..Planned::default()
    })
}

/// Takes an archived branch back: a draft again, last among its siblings. One whose container is gone comes back where that
/// container went, or at the top of the work.
pub(crate) fn restore(work: &Directory, kit: &Kit, id: &str) -> Result<Planned, EngineError> {
    let path = Path::new(id);
    if !layout::valid_id(id) {
        return Err(EngineError::NotFound(id.to_owned()));
    }
    let before = work.read(path)?;
    let source = std::str::from_utf8(&before).map_err(|_| invalid_move())?;
    read_branch_header(split(source).front)
        .filter(|info| info.archived)
        .ok_or_else(|| EngineError::NotFound(id.to_owned()))?;
    let nodes = scan_open(work, kit);
    if let Some(parent) = holder(&nodes, path) {
        let restored = unarchived(source, &nodes, parent)?;
        return Ok(rewritten(id, (before, true), restored));
    }
    let (mut planned, parent) = reorder::rehomed(work, &nodes, id)?;
    unarchive_moved(&mut planned, &nodes, parent)?;
    Ok(planned)
}

/// Brings back the text a move takes home, from what the move writes: that calls the folder of its
/// pictures what it is called there.
fn unarchive_moved(
    planned: &mut Planned,
    nodes: &[super::Node],
    parent: Option<usize>,
) -> Result<(), EngineError> {
    let taken = planned
        .changes
        .iter_mut()
        .find(|change| change.path == Path::new(&planned.to))
        .ok_or_else(invalid_move)?;
    let moved = taken.after.as_deref().map(std::str::from_utf8);
    let restored = unarchived(
        moved.and_then(Result::ok).ok_or_else(invalid_move)?,
        nodes,
        parent,
    )?;
    taken.after = Some(restored.into_bytes());
    Ok(())
}

/// The text of an archived branch as a draft again, after what `parent` holds.
fn unarchived(
    source: &str,
    nodes: &[super::Node],
    parent: Option<usize>,
) -> Result<String, EngineError> {
    let orders: Vec<Option<u32>> = siblings(nodes, parent)
        .into_iter()
        .map(|i| nodes[i].order)
        .collect();
    with_archived(source, None)
        .and_then(|text| with_order(&text, next_order(&orders)))
        .ok_or_else(invalid_move)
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
    work: &Directory,
    kit: &Kit,
    id: &str,
    kind: Option<&str>,
    open: Option<(&str, &str)>,
) -> Result<Planned, EngineError> {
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
    let held = read_node(work, node)?;
    let source = checked_source(&held.0, node, open)?;
    let after = with_type(&source, kind).ok_or_else(|| {
        EngineError::Invalid("the branch front matter cannot be edited".to_owned())
    })?;
    Ok(rewritten(id, held, after))
}
