use std::io;
use std::path::{Path, PathBuf};

use vivarium_core::{Kit, Status, read_branch, split, with_order};

use super::{Locations, Node};
use crate::engine::refused;
use crate::error::EngineError;
use crate::payload::BranchMove;
use crate::store::{Change, Directory, Store, hash};

pub(crate) fn move_branch(
    store: &mut Store,
    work: &Directory,
    kit: &Kit,
    id: &str,
    action: &BranchMove,
    open: Option<(&str, &str)>,
) -> Result<String, EngineError> {
    let nodes = super::scan_open(work, kit);
    let at = find(&nodes, id)?;
    if !movable(&nodes[at], kit) {
        return Err(invalid_move());
    }
    let Some(place) = destination(&nodes, kit, at, action)? else {
        return Ok(id.to_owned());
    };
    let locations = Locations::read(work)?;
    let to = destination_id(work, &nodes, at, place.parent, &locations)?;
    let mut changes = ordered_changes(work, kit, &nodes, at, place, &to, open)?;
    move_metadata(work, id, &to, locations, &mut changes)?;
    store.reorder(work, &changes).map_err(refused)?;
    Ok(to)
}

fn destination_id(
    work: &Directory,
    nodes: &[Node],
    at: usize,
    parent: Option<usize>,
    locations: &Locations,
) -> Result<String, EngineError> {
    if parent == nodes[at].parent {
        Ok(nodes[at].id.clone())
    } else {
        unused_destination(work, nodes, at, parent, locations)
    }
}

pub(crate) fn movable(node: &Node, kit: &Kit) -> bool {
    node.dir.is_none()
        && node.saved_status != Some(Status::Stable)
        && kit
            .levels
            .last()
            .is_some_and(|level| level.id == node.level.id)
}

struct Placement {
    parent: Option<usize>,
    /// Position among same-level siblings, after taking the source out.
    position: usize,
}

fn destination(
    nodes: &[Node],
    kit: &Kit,
    at: usize,
    action: &BranchMove,
) -> Result<Option<Placement>, EngineError> {
    Ok(match action {
        BranchMove::Up | BranchMove::Down => step(nodes, at, matches!(action, BranchMove::Down))?,
        BranchMove::Into { target } => into(nodes, kit, at, find(nodes, target)?)?,
        BranchMove::Before { target } | BranchMove::After { target } => beside(
            nodes,
            at,
            find(nodes, target)?,
            matches!(action, BranchMove::After { .. }),
        ),
    })
}

fn into(
    nodes: &[Node],
    kit: &Kit,
    at: usize,
    parent: usize,
) -> Result<Option<Placement>, EngineError> {
    let source = &nodes[at];
    if Some(parent) == source.parent || nodes[parent].dir.is_none() {
        return Ok(None);
    }
    let above = kit
        .levels
        .iter()
        .position(|level| level.id == source.level.id)
        .and_then(|level| level.checked_sub(1))
        .map(|level| &kit.levels[level]);
    if above.is_some_and(|level| level.id == nodes[parent].level.id) {
        let group = siblings(nodes, Some(parent), &source.level.id);
        return Ok(Some(Placement {
            parent: Some(parent),
            position: after_published(nodes, &group),
        }));
    }
    Err(EngineError::Invalid(match above {
        Some(level) => format!("a {} can only go into a {}", source.level.noun, level.noun),
        None => format!("a {} cannot go into another branch", source.level.noun),
    }))
}

fn beside(nodes: &[Node], at: usize, other: usize, after: bool) -> Option<Placement> {
    let level = &nodes[at].level.id;
    if at == other || nodes[other].level.id != *level {
        return None;
    }
    let parent = nodes[other].parent;
    let position = siblings(nodes, parent, level)
        .into_iter()
        .filter(|&i| i != at)
        .position(|i| i == other)?;
    Some(Placement {
        parent,
        position: position + usize::from(after),
    })
}

fn after_published(nodes: &[Node], group: &[usize]) -> usize {
    group
        .iter()
        .rposition(|&i| nodes[i].saved_status == Some(Status::Stable))
        .map_or(0, |i| i + 1)
}

fn step(nodes: &[Node], at: usize, down: bool) -> Result<Option<Placement>, EngineError> {
    let node = &nodes[at];
    let group = siblings(nodes, node.parent, &node.level.id);
    let Some(position) = group.iter().position(|&i| i == at) else {
        return Ok(None);
    };
    let next = neighbour(position, group.len(), down);
    let blocked = next.is_some_and(|next| nodes[group[next]].saved_status == Some(Status::Stable));
    if let Some(next) = next.filter(|_| !blocked) {
        return Ok(Some(Placement {
            parent: node.parent,
            position: next,
        }));
    }
    let crossed = cross(nodes, at, down);
    if crossed.is_none() && blocked {
        return Err(EngineError::Invalid(format!(
            "a {} cannot go before a published one, and there is no earlier container to move it into",
            node.level.noun
        )));
    }
    Ok(crossed)
}

/// The end of the neighbouring container's children, when there is one to cross into.
fn cross(nodes: &[Node], at: usize, down: bool) -> Option<Placement> {
    let node = &nodes[at];
    let parent = node.parent?;
    let container = &nodes[parent];
    let containers = siblings(nodes, container.parent, &container.level.id);
    let position = containers.iter().position(|&i| i == parent)?;
    let parent = *containers.get(neighbour(position, containers.len(), down)?)?;
    nodes[parent].dir.as_ref()?;
    let group = siblings(nodes, Some(parent), &node.level.id);
    let position = if down {
        after_published(nodes, &group)
    } else {
        group.len()
    };
    Some(Placement {
        parent: Some(parent),
        position,
    })
}

fn neighbour(at: usize, len: usize, down: bool) -> Option<usize> {
    if down {
        (at + 1 < len).then_some(at + 1)
    } else {
        at.checked_sub(1)
    }
}

pub(super) fn siblings(nodes: &[Node], parent: Option<usize>, level: &str) -> Vec<usize> {
    nodes
        .iter()
        .enumerate()
        .filter(|(_, row)| row.parent == parent && row.level.id == level)
        .map(|(i, _)| i)
        .collect()
}

pub(super) fn find(nodes: &[Node], id: &str) -> Result<usize, EngineError> {
    nodes
        .iter()
        .position(|node| node.id == id)
        .ok_or_else(|| EngineError::NotFound(id.to_owned()))
}

pub(super) fn invalid_move() -> EngineError {
    EngineError::Invalid("the branch cannot move to this position".to_owned())
}

fn unused_destination(
    work: &Directory,
    nodes: &[Node],
    at: usize,
    parent: Option<usize>,
    locations: &Locations,
) -> Result<String, EngineError> {
    let folder = parent.map_or_else(
        || Path::new("branches"),
        |i| {
            Path::new(&nodes[i].id)
                .parent()
                .unwrap_or(Path::new("branches"))
        },
    );
    let original = Path::new(&nodes[at].id);
    let name = original
        .file_stem()
        .and_then(|name| name.to_str())
        .ok_or_else(invalid_move)?;
    for suffix in 0..1000 {
        let file = if suffix == 0 {
            format!("{name}.md")
        } else {
            format!("{name}-{suffix}.md")
        };
        let path = folder.join(file);
        let id = path.to_str().ok_or_else(invalid_move)?;
        if !locations.available(id, Some(&nodes[at].id)) {
            continue;
        }
        match work.open_regular(&path) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                return path
                    .into_os_string()
                    .into_string()
                    .map_err(|_| invalid_move());
            }
            Ok(_) => {}
            Err(error) => return Err(error.into()),
        }
    }
    Err(invalid_move())
}

fn ordered_changes(
    work: &Directory,
    kit: &Kit,
    nodes: &[Node],
    at: usize,
    place: Placement,
    to: &str,
    open: Option<(&str, &str)>,
) -> Result<Vec<Change>, EngineError> {
    let node = &nodes[at];
    let mut target: Vec<_> = siblings(nodes, place.parent, &node.level.id)
        .into_iter()
        .filter(|&i| i != at)
        .collect();
    target.insert(place.position, at);
    let mut changes = Vec::new();
    if node.parent != place.parent {
        let old = siblings(nodes, node.parent, &node.level.id);
        for (position, i) in old.into_iter().filter(|&i| i != at).enumerate() {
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
    }
    for (position, i) in target.into_iter().enumerate() {
        let path = if i == at { to } else { &nodes[i].id };
        edit_order(work, kit, &nodes[i], path, position, open, &mut changes)?;
    }
    Ok(changes)
}

pub(super) fn edit_order(
    work: &Directory,
    kit: &Kit,
    node: &Node,
    to: &str,
    position: usize,
    open: Option<(&str, &str)>,
    changes: &mut Vec<Change>,
) -> Result<(), EngineError> {
    let order = u32::try_from(position + 1).map_err(|_| invalid_move())?;
    if node.saved_status == Some(Status::Stable) {
        return if order == node.number {
            Ok(())
        } else {
            Err(invalid_move())
        };
    }
    if node.order == Some(order) && node.id == to {
        return Ok(());
    }
    let path = PathBuf::from(&node.id);
    let before = work.read(&path)?;
    let source = checked_source(&before, node, kit, open)?;
    let after = order_bytes(source, node, order)?;
    push_change(work, changes, path, to.into(), before, after)?;
    Ok(())
}

fn order_bytes(source: &str, node: &Node, order: u32) -> Result<Vec<u8>, EngineError> {
    if node.order == Some(order) {
        return Ok(source.as_bytes().to_vec());
    }
    Ok(with_order(source, order)
        .ok_or_else(invalid_move)?
        .into_bytes())
}

pub(super) fn checked_source<'a>(
    before: &'a [u8],
    node: &Node,
    kit: &Kit,
    open: Option<(&str, &str)>,
) -> Result<&'a str, EngineError> {
    let source = std::str::from_utf8(before).map_err(|_| invalid_move())?;
    let info = read_branch(split(source).front, kit).ok_or_else(invalid_move)?;
    if info.status != node.saved_status || info.order != node.order || info.level != node.level.id {
        return Err(EngineError::ExternalEditConflict);
    }
    if let Some((id, base)) = open
        && id == node.id
        && hash(before) != base
    {
        return Err(EngineError::ExternalEditConflict);
    }
    Ok(source)
}

fn push_change(
    work: &Directory,
    changes: &mut Vec<Change>,
    from: PathBuf,
    to: PathBuf,
    before: Vec<u8>,
    after: Vec<u8>,
) -> Result<(), EngineError> {
    if from == to {
        changes.push(Change {
            path: from,
            before: Some(before),
            after: Some(after),
            permissions: None,
        });
    } else {
        let permissions = work.open_regular(&from)?.metadata()?.permissions();
        changes.push(Change {
            path: from,
            before: Some(before),
            after: None,
            permissions: None,
        });
        changes.push(Change {
            path: to,
            before: None,
            after: Some(after),
            permissions: Some(permissions),
        });
    }
    Ok(())
}

fn move_metadata(
    work: &Directory,
    from: &str,
    to: &str,
    locations: Locations,
    changes: &mut Vec<Change>,
) -> Result<(), EngineError> {
    if to == from {
        return Ok(());
    }
    changes.push(locations.moved(from, to)?);
    for folder in ["leaves", "comment-anchors", "comment-decisions"] {
        let source = PathBuf::from(format!(".vivarium/{folder}/{from}.json"));
        match work.read(&source) {
            Ok(bytes) => push_change(
                work,
                changes,
                source,
                format!(".vivarium/{folder}/{to}.json").into(),
                bytes.clone(),
                bytes,
            )?,
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => return Err(error.into()),
        }
    }
    if let Some(change) = crate::index::move_dismissals(work, from, to)? {
        changes.push(change);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kit::default_kit;

    fn node(kit: &Kit, level: usize, id: &str, parent: Option<usize>, status: Status) -> Node {
        Node {
            id: id.to_owned(),
            parent,
            depth: 0,
            level: kit.levels[level].clone(),
            order: Some(1),
            number: 1,
            label: id.to_owned(),
            saved_status: Some(status),
            shown: None,
            planned: None,
            published_on: None,
            dir: (level + 1 < kit.levels.len()).then(|| PathBuf::from(id)),
            name: None,
        }
    }

    fn tree(kit: &Kit, earlier_chapter: bool) -> Vec<Node> {
        let last = kit.levels.len() - 1;
        let mut nodes = vec![node(kit, last - 2, "e", None, Status::Draft)];
        if earlier_chapter {
            nodes.push(node(kit, last - 1, "e/c1", Some(0), Status::Draft));
        }
        let chapter = nodes.len();
        nodes.push(node(kit, last - 1, "e/c2", Some(0), Status::Draft));
        nodes.push(node(kit, last, "e/c2/p1", Some(chapter), Status::Stable));
        nodes.push(node(kit, last, "e/c2/p2", Some(chapter), Status::Draft));
        nodes
    }

    #[test]
    fn a_part_dropped_on_an_episode_is_refused_with_a_message() -> Result<(), EngineError> {
        let kit = default_kit()?.kit;
        let nodes = tree(&kit, true);
        let refused = into(&nodes, &kit, 4, 0)
            .err()
            .map(|error| error.to_string());
        assert!(refused.is_some_and(|message| message.contains("can only go into")));
        assert!(into(&nodes, &kit, 4, 1)?.is_some());
        Ok(())
    }

    #[test]
    fn up_past_a_published_part_crosses_to_the_previous_chapter() -> Result<(), EngineError> {
        let kit = default_kit()?.kit;
        let nodes = tree(&kit, true);
        let place = step(&nodes, 4, false)?;
        assert_eq!(place.as_ref().map(|place| place.parent), Some(Some(1)));
        assert_eq!(place.map(|place| place.position), Some(0));
        Ok(())
    }

    #[test]
    fn up_past_a_published_part_with_nowhere_to_go_says_so() -> Result<(), EngineError> {
        let kit = default_kit()?.kit;
        let nodes = tree(&kit, false);
        assert!(matches!(
            step(&nodes, 3, false),
            Err(EngineError::Invalid(_))
        ));
        Ok(())
    }
}
