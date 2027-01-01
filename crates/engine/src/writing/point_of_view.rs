//! The point of view of a chapter or a part: the character who tells it, kept in the branch's own front
//! matter as a root reference. A part takes its chapter's when it has none of its own, and the narrator
//! is present in every scene of it (see `index::together`).

use std::borrow::Cow;
use std::collections::BTreeMap;
use std::path::Path;

use serde::Serialize;
use ts_rs::TS;
use vivarium_core::{point_of_view, with_point_of_view};

use crate::base::error::EngineError;
use crate::kit::templates::root_types_of;
use crate::roots::{catalogue, live_id, reference_path};
use crate::store::{Directory, Store};
use crate::tree::Node;
use crate::tree::opened::OpenedWork;
use crate::writing::open_part::Open;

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
        Self::from_texts(work, nodes, |node| {
            String::from_utf8(work.read(Path::new(&node.id)).ok()?)
                .ok()
                .map(Cow::Owned)
        })
    }

    /// [`Self::read`] from the texts a command has read already.
    pub(crate) fn opened(work: &OpenedWork<'_>) -> Self {
        Self::from_texts(work.directory(), work.nodes(), |node| {
            work.text(&node.id).map(Cow::Borrowed)
        })
    }

    fn from_texts<'t>(
        work: &Directory,
        nodes: &[Node],
        text: impl Fn(&Node) -> Option<Cow<'t, str>>,
    ) -> Self {
        // A root tells many branches: whether it was replaced is asked of its file once.
        let mut asked = BTreeMap::<String, Option<String>>::new();
        let own = nodes
            .iter()
            .map(|node| {
                let written = point_of_view(&text(node)?)?;
                let path = reference_path(&node.id, &written)?;
                let path = path.to_str()?;
                asked
                    .entry(path.to_owned())
                    .or_insert_with(|| live_id(work, path))
                    .clone()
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

/// The name of each root in `tellers`, its id when no root of the work has it. The roots are read only when there is one.
pub(crate) fn names_of<'a>(
    work: &Path,
    tellers: impl Iterator<Item = Option<&'a str>>,
) -> Vec<Option<String>> {
    let tellers: Vec<_> = tellers.collect();
    if tellers.iter().all(Option::is_none) {
        return vec![None; tellers.len()];
    }
    let found = catalogue(work, &root_types_of(work)).ok();
    let name = |id: &str| {
        let roots = found.iter().flat_map(|found| &found.roots);
        roots
            .filter(|root| root.id == id)
            .map(|root| root.name.clone())
            .next()
            .unwrap_or_else(|| id.to_owned())
    };
    tellers.into_iter().map(|id| id.map(name)).collect()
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
    open.change_front(store, base, |source| with_point_of_view(source, written))?;
    Ok(PointOfViewReceipt {
        revision: open.hash().to_owned(),
        own: written.map(str::to_owned),
    })
}

/// The path a branch keeps for the root of whoever tells it: one of the work that can be a member of a relation.
pub(crate) fn teller_path(work: &Path, root: &str) -> Result<String, EngineError> {
    let directory = Directory::open(work)?;
    let types = &root_types_of(work);
    let catalogue = catalogue(work, types)?;
    live_id(&directory, root)
        .filter(|id| {
            catalogue.roots.iter().any(|candidate| {
                candidate.id == *id
                    && types
                        .iter()
                        .any(|kind| kind.id == candidate.type_id && kind.relation_member)
            })
        })
        .map(|id| format!("/{id}"))
        .ok_or_else(|| {
            EngineError::Invalid("the point of view is not a root that can tell".to_owned())
        })
}
