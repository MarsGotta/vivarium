//! Adding a branch: what the menu offers around one, and the empty file a new one starts as.

use std::io;
use std::path::Path;

use vivarium_core::{Kit, NodeType, new_branch_file, next_order};

use crate::base::error::EngineError;
use crate::kit::payload::TypeInfo;
use crate::store;
use crate::store::branch_records::BranchRecord;
use crate::tree::payload::{AddOption, AddParent};
use crate::tree::{Locations, Node, Planned, folder, reorder};

/// What the «Añadir» menu offers around `around`: inside it and next to it. In each place the types the
/// kit suggests there come first, then the work's other types, then a node with no type.
pub(crate) fn add_options(nodes: &[Node], around: Option<&str>, kit: &Kit) -> Vec<AddOption> {
    let at = around
        .and_then(|id| nodes.iter().position(|node| node.id == id))
        .or(nodes.len().checked_sub(1));
    let mut places: Vec<Option<usize>> = Vec::new();
    if let Some(at) = at {
        // Next to a text first, inside a branch that holds others first.
        if nodes[at].dir.is_some() {
            places.extend([Some(at), nodes[at].parent]);
        } else {
            places.extend([nodes[at].parent, Some(at)]);
        }
    } else {
        places.push(None);
    }
    places.dedup();
    places
        .into_iter()
        .flat_map(|place| options_at(nodes, place, kit))
        .collect()
}

/// What the menu offers in one place: the types the kit suggests there, the work's other types, and a branch
/// with no type.
fn options_at(nodes: &[Node], place: Option<usize>, kit: &Kit) -> Vec<AddOption> {
    let parent = place.map(|index| {
        let node = &nodes[index];
        AddParent {
            id: node.id.clone(),
            label: node.label.clone(),
            number: node.number_text().unwrap_or_default(),
            level: TypeInfo::from(&node.level),
            folder: node.dir.is_some(),
        }
    });
    let suggested: Vec<&NodeType> = match place {
        Some(index) => kit.suggested_inside(&nodes[index].level.id),
        None => kit.suggested_top(),
    };
    let others = kit
        .types
        .iter()
        .filter(|kind| !suggested.iter().any(|known| known.id == kind.id));
    let typed = suggested
        .iter()
        .copied()
        .map(|kind| (kind, true))
        .chain(others.map(|kind| (kind, false)))
        .map(|(kind, is_suggested)| AddOption {
            parent: parent.clone(),
            level: Some(TypeInfo::from(kind)),
            suggested: is_suggested,
        });
    typed
        .chain(std::iter::once(AddOption {
            parent: parent.clone(),
            level: None,
            suggested: false,
        }))
        .collect()
}

/// An empty branch of type `type_id` (or of none) inside `parent_id`, or at the top of the work when
/// there is none, and the identifier its parent has once it is made.
///
/// A parent that is a single file becomes a folder with its text in `branch.md` in the same step: it
/// keeps its identifier as an alias, and nothing of its text changes.
pub(crate) fn add_branch(
    work: &store::Directory,
    nodes: &[Node],
    parent_id: Option<&str>,
    type_id: Option<&str>,
    kit: &Kit,
) -> Result<(Planned, Option<String>), EngineError> {
    let kind = type_id
        .map(|id| {
            kit.node_type(id)
                .ok_or_else(|| EngineError::Invalid(format!("unknown type {id}")))
        })
        .transpose()?;
    let parent = parent_id.map(|id| reorder::find(nodes, id)).transpose()?;
    let siblings: Vec<Option<u32>> = nodes
        .iter()
        .filter(|node| node.parent == parent)
        .map(|node| node.order)
        .collect();
    let mut locations = Locations::read(work)?;
    let leaf = parent.filter(|&at| nodes[at].dir.is_none());
    let taken = leaf.map(|at| folder::taken(work, &nodes[at], &locations));
    let taken = taken.transpose()?;
    let dir = folder::holding(nodes, parent, taken.as_ref());
    let (id, file) = new_file(work, &dir, kind, next_order(&siblings), &locations)?;
    let moves: Vec<_> = taken.into_iter().collect();
    let mut planned = reorder::carried(work, nodes, moves, &mut locations)?;
    planned.changes.push(file);
    planned.to = id;
    let taken = planned.moves.first().map(|(_, to)| to.clone());
    Ok((planned, taken.or_else(|| parent_id.map(str::to_owned))))
}

/// Creates a top-level branch of a given type in a work, for checks of what a type's id may do.
#[cfg(test)]
pub(crate) fn add_branch_of(
    store: &mut store::Store,
    work: &Path,
    kind: &NodeType,
) -> Result<String, EngineError> {
    let work = store::Directory::open(work)?;
    let locations = Locations::read(&work)?;
    let (id, file) = new_file(&work, Path::new("branches"), Some(kind), 1, &locations)?;
    store.reorder(&work, &[file])?;
    Ok(id)
}

/// The file of a new branch in the folder `dir`, with a name nothing has or had there.
fn new_file(
    work: &store::Directory,
    dir: &Path,
    kind: Option<&NodeType>,
    order: u32,
    locations: &Locations,
) -> Result<(String, store::Change), EngineError> {
    if !kind.is_none_or(|kind| vivarium_core::valid_type_id(&kind.id)) {
        return Err(EngineError::Invalid(
            "the type's identifier is not valid".to_owned(),
        ));
    }
    let stem = kind.map_or("node", |kind| kind.id.as_str());
    for n in order..order.saturating_add(1000) {
        let path = dir.join(format!("{stem}-{n}.md"));
        let id = path
            .to_str()
            .map(str::to_owned)
            .ok_or_else(|| EngineError::Invalid("branch path is not inside the work".to_owned()))?;
        if locations.available(&id, None) && !work.has_name(&path)? && !kept_of(work, &id)? {
            let file = store::Change {
                path,
                before: None,
                after: Some(new_branch_file(kind, order).into_bytes()),
                permissions: None,
            };
            return Ok((id, file));
        }
    }
    Err(EngineError::Invalid(
        "no free name for the new branch".to_owned(),
    ))
}

/// Whether something is still kept of a branch that had this name: a new one would open with it.
pub(super) fn kept_of(work: &store::Directory, id: &str) -> io::Result<bool> {
    for &record in BranchRecord::ALL {
        if work.has_name(&record.of(id))? {
            return Ok(true);
        }
    }
    Ok(false)
}
