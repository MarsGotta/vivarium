//! What hangs from what: the branch that holds a plan, the groups and whom each branch belongs to.

use vivarium_core::NodeType;

use crate::tree::Node;

/// What the outline's reader needs of each branch to recognise it in words.
pub(crate) fn outline_known(nodes: &[Node]) -> Vec<vivarium_core::OutlineNode> {
    nodes
        .iter()
        .map(|node| vivarium_core::OutlineNode {
            noun: node.level.noun.clone(),
            number: node.number,
            by_siblings: node.level.numbering.mode == vivarium_core::NumberingMode::Siblings,
            title: node.title.clone(),
            parent: node.parent,
        })
        .collect()
}

/// The plan of the branch at `index`: itself or the nearest branch around it whose type holds a plan.
pub(crate) fn plan_of(nodes: &[Node], index: usize) -> Option<usize> {
    std::iter::successors(Some(index), |&at| nodes[at].parent)
        .find(|&at| nodes[at].level.holds_plan)
}

/// The plan around the branch at `index`, not counting the branch itself.
pub(crate) fn plan_around(nodes: &[Node], index: usize) -> Option<usize> {
    plan_of(nodes, nodes[index].parent?)
}

/// Which branches are the groups that metrics, mentions and relation counts are columns of: those whose
/// type groups, or, when none does, the branch that holds each text leaf.
pub(crate) fn groups_of(nodes: &[Node]) -> Vec<bool> {
    if nodes.iter().any(|node| node.level.groups) {
        return nodes.iter().map(|node| node.level.groups).collect();
    }
    let mut groups = vec![false; nodes.len()];
    for node in nodes.iter().filter(|node| node.dir.is_none()) {
        if let Some(parent) = node.parent {
            groups[parent] = true;
        }
    }
    groups
}

/// The group each branch belongs to: itself when it is one, else the nearest one around it.
pub(crate) fn group_owners(nodes: &[Node]) -> Vec<Option<usize>> {
    let groups = groups_of(nodes);
    let mut owners: Vec<Option<usize>> = Vec::with_capacity(nodes.len());
    for (index, node) in nodes.iter().enumerate() {
        owners.push(if groups[index] {
            Some(index)
        } else {
            node.parent.and_then(|parent| owners[parent])
        });
    }
    owners
}

/// The type of the first group, which names the columns: «capítulos».
pub(crate) fn grouping_type(nodes: &[Node]) -> Option<&NodeType> {
    let groups = groups_of(nodes);
    nodes
        .iter()
        .zip(groups)
        .find_map(|(node, is_group)| is_group.then_some(&node.level))
}

/// The author's working notes on what a plan holds, in a file beside it.
pub(crate) const NOTES: &str = "notes.md";
