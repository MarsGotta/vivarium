use std::io;
use std::path::{Path, PathBuf};

use vivarium_core::{Kit, read_branch_header, split, with_order};

use super::{Locations, Node};
use crate::engine::refused;
use crate::error::EngineError;
use crate::payload::BranchMove;
use crate::store::assets::{self, AssetsMove};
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
    if !movable(&nodes, at) {
        return Err(invalid_move());
    }
    let Some(place) = destination(&nodes, at, action)? else {
        return Ok(id.to_owned());
    };
    if let Some(file) = file_dropped_into(&nodes, action, &place) {
        return move_into_file(store, work, kit, (id, file), open);
    }
    apply_move(store, work, &nodes, at, &place, open)
}

/// Makes the references to a branch by its old place, and the names dismissed in it, say the place its file is taken to.
pub(crate) fn follow_references(
    store: &mut Store,
    work: &Directory,
    from: &str,
    to: &str,
) -> Result<(), EngineError> {
    if !super::valid_id(from) || !super::valid_id(to) {
        return Ok(());
    }
    let moves = [(from.to_owned(), to.to_owned())];
    let mut changes = vec![Locations::read(work)?.moved_all(&moves)?];
    changes.extend(crate::index::move_dismissals(work, &moves)?);
    store.reorder(work, &changes).map_err(refused)
}

/// Where a branch would land if it moved as `action` says, without moving it: the branch it would go into (none at
/// the top) and its place among what that branch holds, counted without it, by the indices of `scan_open`. None when
/// it would stay where it is.
pub(crate) fn landing(
    work: &Directory,
    kit: &Kit,
    id: &str,
    action: &BranchMove,
) -> Result<Option<(Option<usize>, usize)>, EngineError> {
    let nodes = super::scan_open(work, kit);
    let at = find(&nodes, id)?;
    if !movable(&nodes, at) {
        return Err(invalid_move());
    }
    Ok(destination(&nodes, at, action)?.map(|place| (place.parent, place.position)))
}

/// The file a branch is dropped into, when the target is not a folder yet.
fn file_dropped_into<'a>(
    nodes: &'a [Node],
    action: &BranchMove,
    place: &Placement,
) -> Option<&'a Node> {
    let parent = place
        .parent
        .filter(|_| matches!(action, BranchMove::Into { .. }))?;
    nodes[parent].dir.is_none().then(|| &nodes[parent])
}

/// A move worked out and not yet written: the branch's identifier once it lands, the branches that change identifier
/// and the files it changes.
pub(crate) struct Planned {
    pub(crate) to: String,
    pub(crate) moves: Vec<(String, String)>,
    pub(crate) changes: Vec<Change>,
    pictures: Vec<AssetsMove>,
}

impl Planned {
    /// Writes the move, together with `more` changes to other files.
    pub(crate) fn apply(
        mut self,
        store: &mut Store,
        work: &Directory,
        more: Vec<Change>,
    ) -> Result<Vec<Change>, EngineError> {
        self.changes.extend(more);
        store.reorder(work, &self.changes).map_err(refused)?;
        assets::clear_emptied(work.path(), &self.pictures);
        Ok(self.changes)
    }
}

/// Writes a move whose place is known: the new orders, the files that change folders and what hangs from them.
fn apply_move(
    store: &mut Store,
    work: &Directory,
    nodes: &[Node],
    at: usize,
    place: &Placement,
    open: Option<(&str, &str)>,
) -> Result<String, EngineError> {
    let planned = plan(work, nodes, at, place, open)?;
    let to = planned.to.clone();
    planned.apply(store, work, Vec::new())?;
    Ok(to)
}

fn plan(
    work: &Directory,
    nodes: &[Node],
    at: usize,
    place: &Placement,
    open: Option<(&str, &str)>,
) -> Result<Planned, EngineError> {
    let mut locations = Locations::read(work)?;
    let moves = destination_paths(work, nodes, at, place.parent, &locations)?;
    let to = moves
        .iter()
        .find_map(|(from, to)| (*from == nodes[at].id).then(|| to.clone()))
        .unwrap_or_else(|| nodes[at].id.clone());
    let mut changes = ordered_changes(work, nodes, at, place, &moves, open)?;
    let pictures = move_metadata(work, &moves, &mut locations, &mut changes)?;
    Ok(Planned {
        to,
        moves,
        changes,
        pictures,
    })
}

/// The move `action` asks of the branch `id`, worked out without writing it. None when it would stay where it is. The
/// target of a drop into a branch must already be a folder.
pub(crate) fn planned_move(
    work: &Directory,
    nodes: &[Node],
    id: &str,
    action: &BranchMove,
    open: Option<(&str, &str)>,
) -> Result<Option<Planned>, EngineError> {
    let at = find(nodes, id)?;
    if !movable(nodes, at) {
        return Err(invalid_move());
    }
    let Some(place) = destination(nodes, at, action)? else {
        return Ok(None);
    };
    plan(work, nodes, at, &place, open).map(Some)
}

/// A branch dropped into a file makes it a folder first, and then goes into it.
fn move_into_file(
    store: &mut Store,
    work: &Directory,
    kit: &Kit,
    (id, target): (&str, &Node),
    open: Option<(&str, &str)>,
) -> Result<String, EngineError> {
    let (now, _) = super::folder::make(store, work.path(), target)?;
    move_branch(
        store,
        work,
        kit,
        id,
        &BranchMove::Into { target: now },
        open,
    )
}

/// The paths a moved branch and what it holds take: none change when the branch stays in its folder.
fn destination_paths(
    work: &Directory,
    nodes: &[Node],
    at: usize,
    parent: Option<usize>,
    locations: &Locations,
) -> Result<Vec<(String, String)>, EngineError> {
    if parent == nodes[at].parent {
        return Ok(Vec::new());
    }
    let to = unused_destination(work, nodes, at, parent, locations)?;
    let Some(old_dir) = nodes[at].dir.as_ref().map(|_| directory_of(&nodes[at].id)) else {
        return Ok(vec![(nodes[at].id.clone(), to)]);
    };
    let new_dir = directory_of(&to);
    let mut moves = Vec::new();
    for (index, node) in nodes.iter().enumerate() {
        if index != at && !inside(nodes, at, index) {
            continue;
        }
        let relative = node
            .id
            .strip_prefix(&format!("{old_dir}/"))
            .ok_or_else(invalid_move)?;
        let target = format!("{new_dir}/{relative}");
        if !locations.available(&target, Some(&node.id)) {
            return Err(invalid_move());
        }
        moves.push((node.id.clone(), target));
    }
    Ok(moves)
}

/// The folder a branch's file is in: its own when it is a container's `branch.md`.
fn directory_of(id: &str) -> String {
    Path::new(id)
        .parent()
        .and_then(Path::to_str)
        .unwrap_or("branches")
        .to_owned()
}

/// Whether `node` is `ancestor` or sits anywhere inside it.
pub(super) fn inside(nodes: &[Node], ancestor: usize, node: usize) -> bool {
    let mut current = Some(node);
    while let Some(at) = current {
        if at == ancestor {
            return true;
        }
        current = nodes[at].parent;
    }
    false
}

/// Whether the branch can be moved: nothing in it, or in what it holds, is published.
pub(crate) fn movable(nodes: &[Node], at: usize) -> bool {
    !nodes[at].headless
        && !(0..nodes.len()).any(|index| inside(nodes, at, index) && nodes[index].published())
}

struct Placement {
    parent: Option<usize>,
    /// Position among all the siblings, after taking the source out.
    position: usize,
}

fn destination(
    nodes: &[Node],
    at: usize,
    action: &BranchMove,
) -> Result<Option<Placement>, EngineError> {
    Ok(match action {
        BranchMove::Up | BranchMove::Down => step(nodes, at, matches!(action, BranchMove::Down))?,
        BranchMove::Into { target } => into(nodes, at, find(nodes, target)?)?,
        BranchMove::Before { target } | BranchMove::After { target } => beside(
            nodes,
            at,
            find(nodes, target)?,
            matches!(action, BranchMove::After { .. }),
        )?,
    })
}

fn into(nodes: &[Node], at: usize, parent: usize) -> Result<Option<Placement>, EngineError> {
    if inside(nodes, at, parent) {
        return Err(EngineError::Invalid(
            "a branch cannot go into itself or into what it holds".to_owned(),
        ));
    }
    if Some(parent) == nodes[at].parent {
        return Ok(None);
    }
    let group = siblings(nodes, Some(parent));
    Ok(Some(Placement {
        parent: Some(parent),
        position: group.len(),
    }))
}

fn beside(
    nodes: &[Node],
    at: usize,
    other: usize,
    after: bool,
) -> Result<Option<Placement>, EngineError> {
    if at == other {
        return Ok(None);
    }
    if inside(nodes, at, other) {
        return Err(EngineError::Invalid(
            "a branch cannot go next to what it holds".to_owned(),
        ));
    }
    let parent = nodes[other].parent;
    let position = siblings(nodes, parent)
        .into_iter()
        .filter(|&i| i != at)
        .position(|i| i == other);
    Ok(position.map(|position| Placement {
        parent,
        position: position + usize::from(after),
    }))
}

fn after_fixed(nodes: &[Node], group: &[usize]) -> usize {
    group
        .iter()
        .rposition(|&i| nodes[i].fixed())
        .map_or(0, |i| i + 1)
}

fn step(nodes: &[Node], at: usize, down: bool) -> Result<Option<Placement>, EngineError> {
    let node = &nodes[at];
    let group = siblings(nodes, node.parent);
    let Some(position) = group.iter().position(|&i| i == at) else {
        return Ok(None);
    };
    let next = neighbour(position, group.len(), down);
    let blocked = next.is_some_and(|next| nodes[group[next]].fixed());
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

/// The neighbouring container's children, at the start or the end, when there is one to cross into: the
/// next container of the same type as the one that holds the branch.
fn cross(nodes: &[Node], at: usize, down: bool) -> Option<Placement> {
    let parent = nodes[at].parent?;
    let container = &nodes[parent];
    let containers: Vec<usize> = siblings(nodes, container.parent)
        .into_iter()
        .filter(|&i| nodes[i].level.id == container.level.id)
        .collect();
    let position = containers.iter().position(|&i| i == parent)?;
    let parent = *containers.get(neighbour(position, containers.len(), down)?)?;
    nodes[parent].dir.as_ref()?;
    let group = siblings(nodes, Some(parent));
    let position = if down {
        after_fixed(nodes, &group)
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

/// The branches that sit directly inside `parent` (or at the top of the work), whatever their type.
pub(super) fn siblings(nodes: &[Node], parent: Option<usize>) -> Vec<usize> {
    nodes
        .iter()
        .enumerate()
        .filter(|(_, row)| row.parent == parent)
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
    let container = nodes[at].dir.is_some();
    let name = if container {
        original.parent().and_then(Path::file_name)
    } else {
        original.file_stem()
    }
    .and_then(|name| name.to_str())
    .ok_or_else(invalid_move)?;
    for suffix in 0..1000 {
        let stem = if suffix == 0 {
            name.to_owned()
        } else {
            format!("{name}-{suffix}")
        };
        let path = if container {
            folder.join(&stem).join("branch.md")
        } else {
            folder.join(format!("{stem}.md"))
        };
        let id = path.to_str().ok_or_else(invalid_move)?;
        if locations.available(id, Some(&nodes[at].id))
            && !is_taken(work, folder, &stem, container)?
        {
            return path
                .into_os_string()
                .into_string()
                .map_err(|_| invalid_move());
        }
    }
    Err(invalid_move())
}

/// Whether the folder (or the file) a moved branch would take is already there.
fn is_taken(
    work: &Directory,
    folder: &Path,
    stem: &str,
    container: bool,
) -> Result<bool, EngineError> {
    let name = if container {
        folder.join(stem)
    } else {
        folder.join(format!("{stem}.md"))
    };
    Ok(work.has_name(&name)?)
}

/// The order a branch that is not fixed takes after `previous` and before `ceiling`: the one it has while
/// it still falls in place, else the next one.
fn next_order_of(
    node: &Node,
    moved: bool,
    previous: Option<u32>,
    ceiling: Option<u32>,
) -> Result<u32, EngineError> {
    let fits = |order: u32| {
        previous.is_none_or(|before| order > before) && ceiling.is_none_or(|top| order < top)
    };
    let order = match node.order {
        Some(order) if !moved && fits(order) => order,
        _ => previous.map_or(1, |before| before.saturating_add(1)),
    };
    if ceiling.is_some_and(|top| order >= top) {
        return Err(invalid_move());
    }
    Ok(order)
}

/// The orders the branches of a group of siblings need so that reading them by order gives `sequence`,
/// touching as few as it can: a branch keeps its order while it still falls in place, and one that is
/// published and numbered never changes. Only the ones that change come back.
fn plan_orders(
    nodes: &[Node],
    sequence: &[usize],
    moved: Option<usize>,
) -> Result<Vec<(usize, u32)>, EngineError> {
    let mut out = Vec::new();
    let mut previous: Option<u32> = None;
    for (position, &index) in sequence.iter().enumerate() {
        let node = &nodes[index];
        let ceiling = sequence[position + 1..]
            .iter()
            .find(|&&later| nodes[later].fixed())
            .and_then(|&later| nodes[later].order);
        if node.fixed() {
            let order = node.order.ok_or_else(invalid_move)?;
            if previous.is_some_and(|before| order <= before) {
                return Err(invalid_move());
            }
            previous = Some(order);
            continue;
        }
        let order = next_order_of(node, Some(index) == moved, previous, ceiling)?;
        if node.order != Some(order) {
            out.push((index, order));
        }
        previous = Some(order);
    }
    Ok(out)
}

fn ordered_changes(
    work: &Directory,
    nodes: &[Node],
    at: usize,
    place: &Placement,
    moves: &[(String, String)],
    open: Option<(&str, &str)>,
) -> Result<Vec<Change>, EngineError> {
    let node = &nodes[at];
    let mut target: Vec<_> = siblings(nodes, place.parent)
        .into_iter()
        .filter(|&i| i != at)
        .collect();
    target.insert(place.position, at);
    let mut orders = plan_orders(nodes, &target, Some(at))?;
    if node.parent != place.parent {
        let old: Vec<_> = siblings(nodes, node.parent)
            .into_iter()
            .filter(|&i| i != at)
            .collect();
        orders.extend(plan_orders(nodes, &old, None)?);
    }
    rewrite(work, nodes, &orders, moves, open)
}

/// The changes that write the new orders, and the ones that only carry a moved branch's files over.
fn rewrite(
    work: &Directory,
    nodes: &[Node],
    orders: &[(usize, u32)],
    moves: &[(String, String)],
    open: Option<(&str, &str)>,
) -> Result<Vec<Change>, EngineError> {
    let mut changes = Vec::new();
    for (index, order) in orders {
        let moved = &nodes[*index];
        let path = PathBuf::from(&moved.id);
        let (before, existed) = read_node(work, moved)?;
        let source = checked_source(&before, moved, open)?;
        let after = with_order(source, *order)
            .ok_or_else(invalid_move)?
            .into_bytes();
        let to = moves
            .iter()
            .find_map(|(from, to)| (*from == moved.id).then(|| PathBuf::from(to)))
            .unwrap_or_else(|| path.clone());
        push_change(
            work,
            &mut changes,
            path,
            to,
            existed.then_some(before),
            after,
        )?;
    }
    for (from, to) in moves {
        if !orders.iter().any(|(index, _)| nodes[*index].id == *from) {
            carry(work, nodes, &mut changes, (from, to), open)?;
        }
    }
    Ok(changes)
}

/// A file of a moved branch whose bytes stay as they are.
fn carry(
    work: &Directory,
    nodes: &[Node],
    changes: &mut Vec<Change>,
    (from, to): (&str, &str),
    open: Option<(&str, &str)>,
) -> Result<(), EngineError> {
    let path = PathBuf::from(from);
    let before = work.read(&path)?;
    if let Some(found) = nodes.iter().find(|candidate| candidate.id == from) {
        checked_source(&before, found, open)?;
    }
    push_change(work, changes, path, to.into(), Some(before.clone()), before)
}

pub(super) fn checked_source<'a>(
    before: &'a [u8],
    node: &Node,
    open: Option<(&str, &str)>,
) -> Result<&'a str, EngineError> {
    let source = std::str::from_utf8(before).map_err(|_| invalid_move())?;
    let info = read_branch_header(split(source).front).ok_or_else(invalid_move)?;
    if info.status != node.saved_status
        || info.order != node.order
        || info.level != node.stored_level
    {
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

/// A branch's file as it is on disk, and whether it is there: a group with no `branch.md` reads as the
/// bare file that is made the first time something is written in it.
pub(super) fn read_node(work: &Directory, node: &Node) -> Result<(Vec<u8>, bool), EngineError> {
    match work.read(Path::new(&node.id)) {
        Ok(bytes) => Ok((bytes, true)),
        Err(error) if node.headless && error.kind() == io::ErrorKind::NotFound => {
            Ok((super::HEADLESS_FILE.as_bytes().to_vec(), false))
        }
        Err(error) => Err(error.into()),
    }
}

pub(super) fn push_change(
    work: &Directory,
    changes: &mut Vec<Change>,
    from: PathBuf,
    to: PathBuf,
    before: Option<Vec<u8>>,
    after: Vec<u8>,
) -> Result<(), EngineError> {
    if from == to {
        changes.push(Change {
            path: from,
            before,
            after: Some(after),
            permissions: None,
        });
    } else {
        let permissions = work.open_regular(&from)?.metadata()?.permissions();
        changes.push(Change {
            path: from,
            before,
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

/// Carries one of the files kept under `.vivarium/<folder>/` for a branch over to its new identifier.
fn move_sidecar(
    work: &Directory,
    changes: &mut Vec<Change>,
    folder: &str,
    from: &str,
    to: &str,
) -> Result<(), EngineError> {
    let source = PathBuf::from(format!(".vivarium/{folder}/{from}.json"));
    match work.read(&source) {
        Ok(bytes) => push_change(
            work,
            changes,
            source,
            format!(".vivarium/{folder}/{to}.json").into(),
            Some(bytes.clone()),
            bytes,
        ),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error.into()),
    }
}

/// Keeps what hangs from a branch's identifier (its place in the locations, its comments, its
/// dismissed mentions) attached to the branch where it now is.
pub(super) fn move_metadata(
    work: &Directory,
    moves: &[(String, String)],
    locations: &mut Locations,
    changes: &mut Vec<Change>,
) -> Result<Vec<AssetsMove>, EngineError> {
    if moves.is_empty() {
        return Ok(Vec::new());
    }
    changes.push(locations.moved_all(moves)?);
    for (from, to) in moves {
        for folder in ["leaves", "comment-anchors", "comment-decisions"] {
            move_sidecar(work, changes, folder, from, to)?;
        }
    }
    if let Some(change) = crate::index::move_dismissals(work, moves)? {
        changes.push(change);
    }
    carry_pictures(work, moves, changes)
}

/// The folder of pictures of each moved file goes with it, and the header image and the links of its text say the folder's new name when
/// it changed.
fn carry_pictures(
    work: &Directory,
    moves: &[(String, String)],
    changes: &mut Vec<Change>,
) -> Result<Vec<AssetsMove>, EngineError> {
    let mut moved = Vec::new();
    for (from, to) in moves {
        let Some(one) = assets::carry(work, (from, to), changes)? else {
            continue;
        };
        if let Some((old, new)) = one.names().filter(|(old, new)| old != new) {
            let written = changes
                .iter_mut()
                .find(|change| change.path == Path::new(to));
            if let Some(bytes) = written.and_then(|change| change.after.as_mut()) {
                let source = String::from_utf8_lossy(bytes).into_owned();
                let kept = vivarium_core::with_part_cover_folder(&source, old, new)
                    .ok_or_else(invalid_move)?;
                *bytes = vivarium_core::with_folder_renamed(&kept, old, new).into_bytes();
            }
        }
        moved.push(one);
    }
    Ok(moved)
}

#[cfg(test)]
mod tests {
    use super::*;
    use vivarium_core::{NodeType, Status};

    fn node(kind: NodeType, id: &str, parent: Option<usize>, order: u32, published: bool) -> Node {
        Node {
            id: id.to_owned(),
            parent,
            depth: 0,
            stored_level: kind.id.clone(),
            typed: true,
            level: kind,
            order: Some(order),
            within: None,
            blank: false,
            number: None,
            title: None,
            label: id.to_owned(),
            saved_status: Some(if published {
                Status::Stable
            } else {
                Status::Draft
            }),
            firm: published,
            shown: None,
            planned: None,
            published_on: None,
            dir: None,
            name: None,
            written: super::super::Written::default(),
            headless: false,
        }
    }

    fn numbered(id: &str) -> NodeType {
        let mut kind = NodeType::generic(id);
        kind.numbering.mode = vivarium_core::NumberingMode::Siblings;
        kind
    }

    #[test]
    fn a_published_unnumbered_node_does_not_stop_the_others_from_changing_places()
    -> Result<(), EngineError> {
        let eve = node(NodeType::generic("eve"), "eve", None, 0, true);
        let first = node(numbered("part"), "p1", None, 1, false);
        let second = node(numbered("part"), "p2", None, 2, false);
        let nodes = vec![eve, first, second];
        // p2 goes before p1, after the published eve.
        let orders = plan_orders(&nodes, &[0, 2, 1], Some(2))?;
        assert_eq!(orders, vec![(2, 1), (1, 2)]);
        Ok(())
    }

    #[test]
    fn a_node_cannot_go_before_a_published_numbered_one() {
        let published = node(numbered("part"), "p1", None, 1, true);
        let draft = node(numbered("part"), "p2", None, 2, false);
        let nodes = vec![published, draft];
        assert!(plan_orders(&nodes, &[1, 0], Some(1)).is_err());
    }

    #[test]
    fn what_holds_a_published_node_cannot_move_and_a_branch_cannot_enter_what_it_holds() {
        let mut chapter = node(numbered("chapter"), "c", None, 1, false);
        chapter.dir = Some(PathBuf::from("c"));
        let child = node(numbered("part"), "c/p", Some(0), 1, true);
        let other = node(numbered("part"), "o", None, 2, false);
        let nodes = vec![chapter, child, other];
        assert!(!movable(&nodes, 0));
        assert!(movable(&nodes, 2));
        assert!(into(&nodes, 0, 1).is_err());
        assert!(beside(&nodes, 0, 1, true).is_err());
    }

    #[test]
    fn up_past_a_published_numbered_sibling_with_nowhere_to_go_says_so() {
        let published = node(numbered("part"), "p1", None, 1, true);
        let draft = node(numbered("part"), "p2", None, 2, false);
        let nodes = vec![published, draft];
        assert!(matches!(
            step(&nodes, 1, false),
            Err(EngineError::Invalid(_))
        ));
    }
}
