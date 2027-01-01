//! The branches of a work as the tree on the screen shows them.

use vivarium_core::{Kit, split};

use crate::kit::payload::TypeInfo;
use crate::store;
use crate::tree::payload::{ArchivedBranch, BranchNode, BranchStatus, NodeStatus};
use crate::tree::{self, Node};

/// The branches the author archived, as the navigator lists them under «Archivadas».
pub(crate) fn archived_branches(directory: &store::Directory, kit: &Kit) -> Vec<ArchivedBranch> {
    tree::scan_archived(directory, kit)
        .into_iter()
        .map(|found| ArchivedBranch {
            id: found.id,
            level: TypeInfo::from(&found.level),
            label: found.label,
            name: found.name,
            archived_on: found.archived_on,
            container: found.container,
        })
        .collect()
}

pub(crate) fn branch_node(nodes: &[Node], index: usize, kit: &Kit) -> BranchNode {
    let node = &nodes[index];
    BranchNode {
        name: node.name.clone(),
        title: node.title.clone(),
        number_text: node.number_text(),
        typed: node.typed,
        headless: node.headless,
        folder: node.dir.is_some(),
        publishable: kit.is_publishable(&node.level.id),
        id: node.id.clone(),
        parent_id: node.parent.map(|at| nodes[at].id.clone()),
        depth: node.depth,
        level: TypeInfo::from(&node.level),
        label: node.label.clone(),
        short: tree::short_label(nodes, index),
        code: tree::code_label(nodes, index),
        status: node.shown,
        firm: node.firm || node.shown == Some(NodeStatus::Published),
        // A row shows its arrow only while something is inside it right now: a folder whose branches
        // were all archived holds none, so it reads as a leaf until another is added. Nodes are in tree order: the first child follows its parent.
        container: nodes
            .get(index + 1)
            .is_some_and(|next| next.parent == Some(index)),
        movable: tree::movable(nodes, index),
        planned: node.planned.clone().filter(|_| {
            node.saved_status != Some(vivarium_core::Status::Stable)
                && kit.is_publishable(&node.level.id)
        }),
    }
}

/// The states that make a text's facts firm in a work released this way.
pub(crate) fn firm_statuses(installments: bool) -> Vec<BranchStatus> {
    use vivarium_core::Status;
    [
        Status::Draft,
        Status::Approved,
        Status::Scheduled,
        Status::Stable,
    ]
    .into_iter()
    .filter(|status| status.is_firm(installments))
    .map(branch_status)
    .collect()
}

/// The status a view shows for the publication state a file records.
pub(crate) fn branch_status(status: vivarium_core::Status) -> BranchStatus {
    match status {
        vivarium_core::Status::Draft => BranchStatus::Draft,
        vivarium_core::Status::Approved => BranchStatus::Approved,
        vivarium_core::Status::Scheduled => BranchStatus::Scheduled,
        vivarium_core::Status::Stable => BranchStatus::Published,
    }
}

/// The key that says an approval was undone because the text changed after it, with the day.
pub(crate) const REOPENED: &str = "x-vivarium-reopened";

pub(crate) fn reopened_on(source: &str) -> Option<String> {
    vivarium_core::RootHeader::read(split(source).front)?
        .text(REOPENED)
        .map(str::to_owned)
}
