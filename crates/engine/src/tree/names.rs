//! What a branch is called: its number, its title and the label each place writes.

use std::cmp::Ordering;

use vivarium_core::{
    BranchInfo, Kit, NodeType, NumberingInput, NumberingMode, Numerals, Status, numbers, order_cmp,
    recognize,
};

use crate::kit;
use crate::tree::Node;

/// Writes each number with the one of the branch it is counted inside, «3.2», and leaves a text nobody
/// has written yet with no state. A branch comes after the one that holds it, so that one is done.
pub(super) fn number_within(nodes: &mut [Node]) {
    for at in 0..nodes.len() {
        let afresh = counts_afresh(&nodes[at].level);
        nodes[at].within = nodes[at]
            .number
            .filter(|_| afresh)
            .and(nodes[at].parent)
            .and_then(|up| nodes[up].number_text());
        nodes[at].label = display_label(&nodes[at]);
        if nodes[at].blank
            && nodes[at].saved_status == Some(Status::Draft)
            && nodes[at].dir.is_none()
        {
            nodes[at].shown = None;
        }
    }
}

/// Whether a number of the type says the one of the branch it is counted inside: a chapter that runs through the whole work,
/// or a part written «(II)», is read by itself.
fn counts_afresh(level: &NodeType) -> bool {
    level.numbering.mode == NumberingMode::Siblings && level.numbering.numerals == Numerals::Arabic
}

/// The number a branch keeps wherever it stands: the one its file writes, which is the author's own and wins over the count,
/// or, for a published one that never had one, the order it was numbered by before numbers were written.
fn kept_number(written: Option<u32>, published: bool, order: Option<u32>) -> Option<u32> {
    written.or_else(|| {
        published
            .then(|| order.filter(|order| *order >= 1))
            .flatten()
    })
}

/// What numbering asks of a branch of the tree.
fn counting(node: &Node) -> NumberingInput<'_> {
    NumberingInput {
        parent: node.parent,
        kind: &node.level.id,
        mode: node.level.numbering.mode,
        frozen: kept_number(node.written.number, node.published(), node.order),
    }
}

/// Works out each branch's number, its title and its label, once the whole tree is known: a number
/// depends on what comes before.
pub(super) fn finish(nodes: &mut [Node]) {
    let counted = numbers(&nodes.iter().map(counting).collect::<Vec<_>>());
    for (node, number) in nodes.iter_mut().zip(counted) {
        node.number = number;
        node.title = free_title(node);
    }
    for node in nodes {
        node.label = display_label(node);
    }
}

/// The title the author gave a branch, by what outranks what: the name she gave it, a `title:` that is
/// not only the label its type generates, then a label of its own.
fn free_title(node: &Node) -> Option<String> {
    node.name
        .clone()
        .or_else(|| {
            node.written
                .title
                .clone()
                .map(|title| title.trim().to_owned())
                // Nothing generates a title for a branch with no type, so whatever it says is the author's.
                .filter(|title| {
                    !title.is_empty() && !(node.typed && node.level.is_generated(title))
                })
        })
        .or_else(|| node.written.label.clone())
}

/// What a branch is called: its number as a quiet prefix to its title, the label its type generates
/// when it has a number and no title, its title alone when its type does not number, and what its type
/// is called when it has neither.
fn display_label(node: &Node) -> String {
    match (node.number, &node.title) {
        (Some(_), Some(title)) => format!("{} · {title}", node.number_text().unwrap_or_default()),
        (Some(number), None) => node.numbered_label(number),
        (None, Some(title)) => title.clone(),
        (None, None) => node.level.label.clone(),
    }
}

/// The folder a branch stands in and its name there: a container is its folder, not its `branch.md`.
fn place_of(id: &str) -> (&str, &str) {
    let own = id.strip_suffix("/branch.md").unwrap_or(id);
    own.rsplit_once('/').unwrap_or(("", own))
}

/// The index after everything `parent` holds, or after every branch.
fn end_of(nodes: &[Node], parent: Option<usize>) -> usize {
    let after =
        parent.and_then(|up| (up + 1..nodes.len()).find(|&at| nodes[at].depth <= nodes[up].depth));
    after.unwrap_or(nodes.len())
}

/// The number of a branch put back at `at` among these, counted with them.
fn number_at(nodes: &[Node], at: usize, back: NumberingInput<'_>) -> Option<u32> {
    let mut inputs: Vec<_> = nodes.iter().map(counting).collect();
    // Those from there on move one place, and so does what says that one of them holds another.
    for input in &mut inputs {
        input.parent = input.parent.map(|up| up + usize::from(up >= at));
    }
    inputs.insert(at, back);
    numbers(&inputs)[at]
}

/// What the tree would call a branch it does not hold, were it back at `id` among these: by the number of the place its order
/// and its file name give it, counted as its type is, or by the word of its type alone when what held it is gone too, for
/// then no place says a number. `None` for one of no type.
pub(crate) fn label_if_back(
    nodes: &[Node],
    kit: &Kit,
    id: &str,
    mut info: BranchInfo,
) -> Option<String> {
    let (folder, name) = place_of(id);
    recognize(&mut info, name.strip_suffix(".md").unwrap_or(name), kit);
    if info.level.is_empty() {
        return None;
    }
    let level = kit.type_or_generic(&info.level);
    let parent = nodes
        .iter()
        .position(|node| node.id.strip_suffix("/branch.md") == Some(folder));
    let published = info.status == Some(Status::Stable);
    let own = kept_number(info.number, published, info.order);
    let orphaned = parent.is_none() && folder != "branches";
    if !level.numbered() || (orphaned && own.is_none()) {
        return Some(level.label);
    }
    // Before the first of those beside it that the tree lists after it, or else after all that holds it.
    let listed_after = |node: &Node| {
        let other = (node.order, place_of(&node.id).1);
        node.parent == parent && order_cmp((info.order, name), other) == Ordering::Less
    };
    let after = nodes.iter().position(listed_after);
    let back = NumberingInput {
        parent,
        kind: &level.id,
        mode: level.numbering.mode,
        frozen: own,
    };
    let number = number_at(nodes, after.unwrap_or_else(|| end_of(nodes, parent)), back)?;
    let within = parent
        .filter(|_| kit::traits(&kit.id).own_levels && counts_afresh(&level))
        .and_then(|up| nodes[up].number_text());
    Some(match within {
        Some(up) => format!("{} {up}.{}", level.label, level.number_text(number)),
        None => level.label_for(number),
    })
}

/// How a short place names the branch at `index`, on one line: a branch its type numbers with the bare
/// number and that has no title of its own goes with the label of the branch it sits in, «8 · Aida (IV)»;
/// any other keeps its own label, «Víspera · Kelly», «Un largo invierno».
pub(crate) fn short_label(nodes: &[Node], index: usize) -> String {
    let node = &nodes[index];
    let bare = node.level.compact_label.as_deref() == Some("");
    match (node.number, &node.title, node.parent) {
        (Some(_), None, Some(parent)) if bare => {
            format!("{} {}", nodes[parent].label, node.compact_label())
        }
        _ => node.label.clone(),
    }
}

/// How the page of a root names the branch at `index` where it has little room: «8 (III)» for a
/// part written in roman numerals inside a numbered branch, «3.2» for a number that carries its
/// holder's, and its short name otherwise.
pub(crate) fn code_label(nodes: &[Node], index: usize) -> String {
    let node = &nodes[index];
    if let Some(dotted) = node.dotted_number() {
        return dotted;
    }
    let group = node.parent.and_then(|parent| nodes[parent].number_text());
    let (Some(group), Some(number)) = (group, node.number) else {
        return short_label(nodes, index);
    };
    place_label(&group, &node.level, number).unwrap_or_else(|| short_label(nodes, index))
}

/// «8 (III)»: the place of `number` of a type written in roman numerals inside the branch numbered `group`.
pub(crate) fn place_label(group: &str, level: &NodeType, number: u32) -> Option<String> {
    match level.numbering.numerals {
        Numerals::RomanParenthesized => Some(format!("{group} ({})", level.number_text(number))),
        Numerals::Arabic => None,
    }
}

/// The labels from the outermost branch down to `index`.
pub(crate) fn trail(nodes: &[Node], index: usize) -> Vec<String> {
    let mut labels = Vec::new();
    let mut current = Some(index);
    while let Some(at) = current {
        labels.push(nodes[at].label.clone());
        current = nodes[at].parent;
    }
    labels.reverse();
    labels
}
