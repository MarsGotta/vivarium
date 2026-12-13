//! The point of view of a chapter or a part: the character who tells it, kept in the branch's own front
//! matter as a root reference. A part takes its chapter's when it has none of its own, and the narrator
//! is present in every scene of it (see `index::together`).

use std::path::Path;

use serde::Serialize;
use ts_rs::TS;
use vivarium_core::{point_of_view, with_point_of_view};

use crate::engine::Open;
use crate::error::EngineError;
use crate::roots::{live_id, reference_path};
use crate::store::{self, Directory, Stamp, Store};
use crate::tree::Node;

/// A character who tells a chapter or a part.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct PointOfViewRoot {
    /// The root.
    pub id: String,
    /// Its name.
    pub name: String,
    /// It is the chapter's, not the branch's own.
    pub inherited: bool,
}

/// What a branch says about its point of view.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct PointOfView {
    /// The root the branch's own front matter names, when it names one.
    pub own: Option<String>,
    /// Who tells the branch: its own, or the one it takes from its chapter.
    pub tells: Option<PointOfViewRoot>,
}

/// What setting or clearing the point of view of the open branch returns.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct PointOfViewReceipt {
    /// A token for the bytes now on disk.
    pub revision: String,
    /// The root the branch names now.
    pub own: Option<String>,
}

pub(crate) fn declarations(config: &ts_rs::Config) -> [String; 3] {
    [
        PointOfViewRoot::decl(config),
        PointOfView::decl(config),
        PointOfViewReceipt::decl(config),
    ]
}

/// The point of view each branch of a work names, as a live root id, read once.
#[derive(Debug, Default)]
pub(crate) struct Narrators {
    own: Vec<Option<String>>,
    parent: Vec<Option<usize>>,
}

impl Narrators {
    pub(crate) fn read(work: &Directory, nodes: &[Node]) -> Self {
        let own = nodes
            .iter()
            .map(|node| {
                let source = String::from_utf8(work.read(Path::new(&node.id)).ok()?).ok()?;
                let written = point_of_view(&source)?;
                let path = reference_path(&node.id, &written)?;
                live_id(work, path.to_str()?)
            })
            .collect();
        Self {
            own,
            parent: nodes.iter().map(|node| node.parent).collect(),
        }
    }

    /// The root that tells the branch at `index`, and whether the branch names it itself (and does not
    /// take it from its chapter).
    pub(crate) fn of(&self, index: usize) -> Option<(&str, bool)> {
        let mut at = Some(index);
        while let Some(current) = at {
            if let Some(Some(root)) = self.own.get(current) {
                return Some((root, current == index));
            }
            at = self.parent.get(current).copied().flatten();
        }
        None
    }

    /// The root the branch's own front matter names.
    pub(crate) fn own(&self, index: usize) -> Option<&str> {
        self.own.get(index)?.as_deref()
    }
}

/// Sets the point of view of the open branch to the root `written` (as the path the file keeps), or
/// clears it when it is `None`.
///
/// # Errors
/// When the file changed outside since it was read (nothing is written), when it has no front matter
/// to hold the field, or when the folder does not let the file be written.
pub(crate) fn set(
    store: &mut Store,
    open: &mut Open,
    written: Option<&str>,
    base: &str,
) -> Result<PointOfViewReceipt, EngineError> {
    if open.hash != base {
        return Err(EngineError::ExternalEditConflict);
    }
    open.read_revision(base)?;
    let receipt = |revision: &str| PointOfViewReceipt {
        revision: revision.to_owned(),
        own: written.map(str::to_owned),
    };
    let marked = with_point_of_view(open.document.source(), written).ok_or_else(|| {
        EngineError::Invalid("the branch front matter cannot be edited".to_owned())
    })?;
    if marked == open.document.source() {
        return Ok(receipt(&open.hash));
    }
    let document = open.document.resplice(marked);
    let revision = store::hash(document.source().as_bytes());
    open.write_from(store, document.source(), base)?;
    open.document = document.into();
    open.hash.clone_from(&revision);
    open.stamp = Stamp::of(&open.path)?;
    Ok(receipt(&revision))
}
