use std::borrow::Cow;
use std::collections::BTreeSet;
use std::io;
use std::path::{Path, PathBuf};

use serde_json::Value;
use vivarium_core::{Kit, read_branch_header, split, with_order, with_type};

use super::place::{Going, free_place};
use super::{Locations, Node};
use crate::base::error::EngineError;
use crate::base::trouble_log::Heeded;
use crate::store::assets::{self, AssetsMove};
use crate::store::branch_records::{self, BranchRecord};
use crate::store::{Change, Directory, Store, hash, layout, remove_empty_dir};
use crate::tree::payload::BranchMove;

/// Makes the references to a branch by its old place, and the records that name it, say the place its file is taken to. Says
/// which files it wrote.
pub(crate) fn follow_references(
    store: &mut Store,
    work: &Directory,
    from: &str,
    to: &str,
) -> Result<Vec<PathBuf>, EngineError> {
    if !layout::valid_id(from) || !layout::valid_id(to) {
        return Ok(Vec::new());
    }
    let moves = [(from.to_owned(), to.to_owned())];
    let mut changes = vec![Locations::read(work)?.moved_all(&moves)?];
    changes.extend(renamed_records(work, &moves)?);
    store.reorder(work, &changes)?;
    Ok(changes.into_iter().map(|change| change.path).collect())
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

/// A change of the tree worked out and not yet written: the identifier its branch has once it is, the branches that change
/// identifier and the files it changes. It changes no file when the tree is already as it asks.
#[derive(Default)]
pub(crate) struct Planned {
    pub(crate) to: String,
    pub(crate) moves: Vec<(String, String)>,
    pub(crate) changes: Vec<Change>,
    pub(super) pictures: Vec<AssetsMove>,
    /// The folders whose files it takes, the innermost first.
    pub(super) folders: Vec<PathBuf>,
}

impl Planned {
    /// Takes away the folders it left empty, once it is written. One that still holds something the author put there stays.
    pub(crate) fn tidy(&self, work: &Directory) {
        assets::clear_emptied(work.path(), &self.pictures);
        for folder in &self.folders {
            let _ = remove_empty_dir(&work.path().join(folder));
        }
    }
}

/// Works out a move whose place is known: the new orders, the files that change folders and what hangs from them. A branch that
/// is one file becomes a folder in the same step as another goes into it.
fn plan(
    work: &Directory,
    nodes: &[Node],
    at: usize,
    place: &Placement,
    open: Option<(&str, &str)>,
) -> Result<Planned, EngineError> {
    let mut locations = Locations::read(work)?;
    let leaf = place.parent.filter(|&parent| nodes[parent].dir.is_none());
    let taken = leaf.map(|leaf| super::folder::taken(work, &nodes[leaf], &locations));
    let taken = taken.transpose()?;
    let Relocation { mut moves, folders } = if place.parent == nodes[at].parent {
        Relocation::default()
    } else {
        let into = super::folder::holding(nodes, place.parent, taken.as_ref());
        destination_paths(work, nodes, at, &into, &locations)?
    };
    moves.extend(taken);
    let to = moves
        .iter()
        .find_map(|(from, to)| (*from == nodes[at].id).then(|| to.clone()))
        .unwrap_or_else(|| nodes[at].id.clone());
    let mut changes = ordered_changes(work, nodes, at, place, &moves, open)?;
    let pictures = move_metadata(work, &moves, &mut locations, &mut changes)?;
    Ok(Planned {
        to,
        folders,
        moves,
        changes,
        pictures,
    })
}

/// Where an archived branch whose container is gone comes back: into the folder that container went to, when the tree still has
/// it, else at the top of the work. With it goes what its folder holds when it is a container. Says which branch it goes into.
pub(super) fn rehomed(
    work: &Directory,
    nodes: &[Node],
    id: &str,
) -> Result<(Planned, Option<usize>), EngineError> {
    let mut locations = Locations::read(work)?;
    let own = if Path::new(id).ends_with("branch.md") {
        directory_of(id)
    } else {
        id.to_owned()
    };
    let above = format!("{}/branch.md", directory_of(&own));
    let went = locations.current(&above);
    let parent = nodes.iter().position(|node| node.id == went);
    let into = super::folder::holding(nodes, parent, None);
    let Relocation { moves, folders } = brought_back(work, &into, id, &locations)?;
    let planned = carried(work, &[], moves, &mut locations)?;
    let to = planned.moves.iter().find(|(from, _)| from == id);
    Ok((
        Planned {
            to: to.ok_or_else(invalid_move)?.1.clone(),
            folders,
            ..planned
        },
        parent,
    ))
}

/// What brings the archived branch `id` into the folder `into`: its own file, or the folder it is the plan of with all it holds.
fn brought_back(
    work: &Directory,
    into: &Path,
    id: &str,
    locations: &Locations,
) -> Result<Relocation, EngineError> {
    if !Path::new(id).ends_with("branch.md") {
        return Ok(Relocation {
            moves: free_place(work, into, &Going::file(id, false)?, locations)?,
            folders: vec![directory_of(id).into()],
        });
    }
    let own = directory_of(id);
    let held = super::folder::contents(work, Path::new(&own))?;
    let ids = held.files.iter().filter_map(|(path, _)| path.to_str());
    let going = Going::folder(own, ids.map(str::to_owned).collect())?;
    Ok(Relocation {
        moves: free_place(work, into, &going, locations)?,
        folders: held.folders,
    })
}

/// What takes the files of `moves` to their new places as they are, with what hangs from them.
pub(super) fn carried(
    work: &Directory,
    nodes: &[Node],
    moves: Vec<(String, String)>,
    locations: &mut Locations,
) -> Result<Planned, EngineError> {
    let mut changes = rewrite(work, nodes, &[], &moves, None)?;
    let pictures = move_metadata(work, &moves, locations, &mut changes)?;
    Ok(Planned {
        moves,
        changes,
        pictures,
        ..Planned::default()
    })
}

/// The move `action` asks of the branch `id`.
pub(crate) fn move_branch(
    work: &Directory,
    nodes: &[Node],
    id: &str,
    action: &BranchMove,
    open: Option<(&str, &str)>,
) -> Result<Planned, EngineError> {
    let at = find(nodes, id)?;
    if !movable(nodes, at) {
        return Err(invalid_move());
    }
    match destination(nodes, at, action)? {
        Some(place) => plan(work, nodes, at, &place, open),
        None => Ok(Planned {
            to: id.to_owned(),
            ..Planned::default()
        }),
    }
}

/// The files that take another place when a branch moves, and the folders that leaves behind, the innermost first.
#[derive(Default)]
struct Relocation {
    moves: Vec<(String, String)>,
    folders: Vec<PathBuf>,
}

/// The paths a branch moved into the folder `into`, and what goes with it, take.
fn destination_paths(
    work: &Directory,
    nodes: &[Node],
    at: usize,
    into: &Path,
    locations: &Locations,
) -> Result<Relocation, EngineError> {
    let id = &nodes[at].id;
    if nodes[at].dir.is_none() {
        return Ok(Relocation {
            moves: free_place(work, into, &Going::file(id, false)?, locations)?,
            folders: Vec::new(),
        });
    }
    let old_dir = directory_of(id);
    let held = super::folder::contents(work, Path::new(&old_dir))?;
    // A group with no file of its own has a place too, which only the tree's branches say.
    let branches = (0..nodes.len()).filter(|&index| inside(nodes, at, index));
    let mut ids: BTreeSet<&str> = branches.map(|index| nodes[index].id.as_str()).collect();
    ids.extend(held.files.iter().filter_map(|(path, _)| path.to_str()));
    let going = Going::folder(old_dir, ids.into_iter().map(str::to_owned).collect())?;
    Ok(Relocation {
        moves: free_place(work, into, &going, locations)?,
        folders: held.folders,
    })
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
    // In tree order what a branch holds follows it, until one whose parent comes before it: nothing else needs a look.
    let mut held = nodes[at + 1..]
        .iter()
        .take_while(|node| node.parent.is_some_and(|parent| parent >= at));
    !nodes[at].headless && !nodes[at].published() && !held.any(|node| node.published())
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
        let after = with_order(&source, *order)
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
    let before = match nodes.iter().find(|candidate| candidate.id == from) {
        Some(node) => {
            let (before, existed) = read_node(work, node)?;
            // A group with no file of its own is wherever what it holds is.
            if !existed {
                return Ok(());
            }
            checked_source(&before, node, open)?;
            before
        }
        // A text set aside, or the notes beside a plan: no branch of the tree, and hers all the same.
        None => unlisted(work, from, open)?,
    };
    push_change(
        work,
        changes,
        from.into(),
        to.into(),
        Some(before.clone()),
        before,
    )
}

/// What a file of a moved folder holds that the tree does not list, when the editor holds nothing older of it.
fn unlisted(
    work: &Directory,
    id: &str,
    open: Option<(&str, &str)>,
) -> Result<Vec<u8>, EngineError> {
    let bytes = work.read(Path::new(id))?;
    if open.is_some_and(|(open_id, base)| open_id == id && hash(&bytes) != base) {
        return Err(EngineError::ExternalEditConflict);
    }
    Ok(bytes)
}

/// What the file of `node` holds, when it still says what the tree read.
pub(super) fn checked_source<'a>(
    before: &'a [u8],
    node: &Node,
    open: Option<(&str, &str)>,
) -> Result<Cow<'a, str>, EngineError> {
    let source = std::str::from_utf8(before).map_err(|_| invalid_move())?;
    let source = with_its_type(source, node).ok_or_else(invalid_move)?;
    let info = read_branch_header(split(&source).front).ok_or_else(invalid_move)?;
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

/// The text of `node` saying the type it is read as, which one written before that type existed does not: what it was recognized by, its
/// place among it, may be what changes.
fn with_its_type<'a>(source: &'a str, node: &Node) -> Option<Cow<'a, str>> {
    let says = read_branch_header(split(source).front)?.level;
    match &node.level.legacy {
        Some(older) if older.from == says => {
            with_type(source, Some(&node.stored_level)).map(Cow::Owned)
        }
        _ => Some(source.into()),
    }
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

/// Carries one record of a branch over to its new identifier.
fn move_sidecar(
    work: &Directory,
    changes: &mut Vec<Change>,
    record: BranchRecord,
    from: &str,
    to: &str,
) -> Result<(), EngineError> {
    let source = record.of(from);
    match work.read(&source) {
        Ok(bytes) => push_change(
            work,
            changes,
            source,
            record.of(to),
            Some(bytes.clone()),
            bytes,
        ),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error.into()),
    }
}

/// Keeps what hangs from a branch's identifier (its place in the locations, its records, what
/// other records say of it and its pictures) attached to the branch where it now is.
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
        for &record in BranchRecord::ALL {
            move_sidecar(work, changes, record, from, to)?;
        }
    }
    changes.extend(renamed_records(work, moves)?);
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

/// The records that name branches inside them, with the moved ones called by where they are now.
fn renamed_records(work: &Directory, moves: &[(String, String)]) -> io::Result<Vec<Change>> {
    let mut changes = Vec::new();
    for path in branch_records::naming_branches() {
        let before = match work.read(&path) {
            Ok(bytes) => bytes,
            Err(error) if error.kind() == io::ErrorKind::NotFound => continue,
            Err(error) => return Err(error),
        };
        // One that cannot be read stays as it is: it is never written over, and it does not keep a branch where it is.
        let read = serde_json::from_slice::<Value>(&before).noted("work", "record-unreadable");
        let Some(mut record) = read else { continue };
        if !renamed(&mut record, moves) {
            continue;
        }
        let mut after = serde_json::to_vec_pretty(&record)?;
        after.push(b'\n');
        changes.push(Change {
            path,
            before: Some(before),
            after: Some(after),
            permissions: None,
        });
    }
    Ok(changes)
}

/// Says the new identifier wherever a value or a key is an old one. Whether it said any.
fn renamed(value: &mut Value, moves: &[(String, String)]) -> bool {
    let new = |old: &str| moves.iter().find(|(from, _)| from == old).map(|(_, to)| to);
    match value {
        Value::String(said) => new(said).is_some_and(|to| {
            said.clone_from(to);
            true
        }),
        Value::Array(values) => values
            .iter_mut()
            .fold(false, |found, value| renamed(value, moves) | found),
        Value::Object(fields) => {
            let mut found = false;
            for (from, to) in moves {
                if let Some(held) = fields.remove(from) {
                    fields.insert(to.clone(), held);
                    found = true;
                }
            }
            fields
                .values_mut()
                .fold(found, |found, value| renamed(value, moves) | found)
        }
        _ => false,
    }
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
