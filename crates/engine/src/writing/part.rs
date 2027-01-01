//! What the domain knows of its part.

use vivarium_core::split;

use crate::base::error::EngineError;
use crate::kit::payload::TypeInfo;
use crate::store::{Stamp, layout};
use crate::text::blocks::{blocks_of, reading_minutes};
use crate::text::scenes;
use crate::tree::nodes::{self, branch_status};
use crate::tree::payload::BranchStatus;
use crate::tree::{self, Node};
use crate::writing::open_part::Open;
use crate::writing::payload::{BranchView, SaveReceipt};

/// The text a save writes over, refused when it is not the one the editor was on and she did not choose to keep hers.
pub(crate) fn held_under(open: &Open, base: &str, keep_mine: bool) -> Result<String, EngineError> {
    if !keep_mine && open.hash() != base {
        return Err(EngineError::ExternalEditConflict);
    }
    Ok(open.document().source().to_owned())
}

/// What a save answers with, read from the open branch after what followed it.
pub(crate) fn saved(open: &Open) -> SaveReceipt {
    SaveReceipt {
        revision: open.hash().to_owned(),
        reading_minutes: reading_minutes(open.document()),
        status: None,
    }
}

/// A root document of the work as the editor shows it: prose to edit, with none of a branch's
/// level, status or planned day.
pub(crate) fn document_view(open: &Open, stamp: Stamp) -> BranchView {
    let (id, document) = (open.branch_id(), open.document());
    BranchView {
        id: id.to_owned(),
        level: TypeInfo::from(&vivarium_core::NodeType {
            label: "Documento".to_owned(),
            noun: "documento".to_owned(),
            plural: "documentos".to_owned(),
            gender: vivarium_core::Gender::Masculine,
            ..vivarium_core::NodeType::generic("document")
        }),
        label: id.to_owned(),
        reference: id.to_owned(),
        trail: vec![id.to_owned()],
        status: None,
        planned: None,
        published_on: None,
        locked: false,
        reopened: false,
        publishable: false,
        blocks: blocks_of(document),
        cover: None,
        reading_minutes: reading_minutes(document),
        revision: open.hash().to_owned(),
        modified_at: stamp.seconds(),
        comments: None,
        scenes: Vec::new(),
    }
}

/// What the editor shows of a file that is no part of the tree: one of the work's root documents, or the notes beside
/// its branches.
pub(crate) fn other_view(nodes: &[Node], open: &Open, stamp: Stamp) -> BranchView {
    if layout::document_kind(open.branch_id()).is_some() {
        document_view(open, stamp)
    } else {
        notes_view(nodes, open, stamp)
    }
}

/// The notes kept beside the branches of an episode, as the editor shows them: a document named after the branch whose
/// folder holds them, never by its path.
pub(crate) fn notes_view(nodes: &[Node], open: &Open, stamp: Stamp) -> BranchView {
    let folder = open.branch_id().rsplit_once('/');
    let folder = folder.map_or("", |(folder, _)| folder);
    let holder = nodes
        .iter()
        .find(|node| node.id == format!("{folder}/branch.md"));
    let label = holder.map_or_else(
        || "Notas".to_owned(),
        |node| format!("Notas de {}", node.label),
    );
    let mut view = document_view(open, stamp);
    view.trail = vec![label.clone()];
    view.reference = label.clone();
    view.label = label;
    view
}

pub(crate) fn branch_view(nodes: &[Node], index: usize, open: &Open, stamp: Stamp) -> BranchView {
    let (node, document) = (&nodes[index], open.document());
    let info = vivarium_core::read_branch_header(split(document.source()).front);
    let status = info
        .as_ref()
        .and_then(|info| info.status)
        .map(branch_status);
    let published_on = info.and_then(|info| info.published_on);
    let locked = status.is_some_and(|status| status != BranchStatus::Draft);
    BranchView {
        id: node.id.clone(),
        level: TypeInfo::from(&node.level),
        label: node.label.clone(),
        reference: node.spoken(),
        trail: tree::trail(nodes, index),
        status,
        planned: node.planned.clone(),
        published_on,
        locked,
        reopened: status == Some(BranchStatus::Draft)
            && nodes::reopened_on(document.source()).is_some(),
        publishable: open.publishable(),
        blocks: blocks_of(document),
        cover: vivarium_core::part_cover(document.source()).map(Into::into),
        reading_minutes: reading_minutes(document),
        revision: open.hash().to_owned(),
        modified_at: stamp.seconds(),
        comments: None,
        scenes: scenes::infos(document),
    }
}
