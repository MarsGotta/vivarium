//! A root's properties: reading them with their history and changing them one at a time.

use std::path::Path;

use vivarium_core::{Kit, Labelled};

use crate::base::error::EngineError;
use crate::roots;
use crate::roots::property_views::{LabelView, RootProperties, SinceBranch};
use crate::store::Directory;
use crate::tree::{self, Locations, Node};

/// Where the branches stand, to say it of each `since`.
pub(crate) struct Standing<'a> {
    root: &'a str,
    nodes: Vec<Node>,
    locations: Locations,
}

impl<'a> Standing<'a> {
    pub(crate) fn read(work: &Path, kit: &Kit, root: &'a str) -> Result<Self, EngineError> {
        let directory = Directory::open(work)?;
        Ok(Self {
            root,
            nodes: tree::scan_open(&directory, kit),
            locations: Locations::read(&directory)?,
        })
    }

    /// Whether something `told` says holds since a branch: only then is the tree worth a look.
    pub(crate) fn wanted(told: &RootProperties) -> bool {
        let values = told.properties.iter().flat_map(|one| &one.values);
        let connections = told.connections.iter().flat_map(|one| &one.labels);
        let mut labels = connections.chain(&told.label);
        let mut values = values;
        values.any(|value| value.since.is_some()) || labels.any(|label| label.since.is_some())
    }

    fn of(&self, since: Option<&str>) -> Option<SinceBranch> {
        let written = resolved(self.root, since?).ok()?;
        let now = self.locations.current(&written);
        let at = self.nodes.iter().position(|node| node.id == now);
        Some(SinceBranch {
            id: now.to_owned(),
            label: at.map_or_else(String::new, |at| tree::short_label(&self.nodes, at)),
            position: at.and_then(|at| u32::try_from(at).ok()),
            draft: at.is_some_and(|at| !self.nodes[at].firm),
            gone: at.is_none(),
        })
    }

    pub(crate) fn tell(&self, told: &mut RootProperties) {
        for value in told.properties.iter_mut().flat_map(|one| &mut one.values) {
            value.branch = self.of(value.since.as_deref());
        }
        let connections = told.connections.iter_mut().flat_map(|one| &mut one.labels);
        for label in connections.chain(&mut told.label) {
            label.branch = self.of(label.since.as_deref());
        }
    }
}

/// The id in the work of what a root writes as `reference`.
pub(crate) fn resolved(root: &str, reference: &str) -> Result<String, EngineError> {
    roots::reference_path(root, reference)
        .and_then(|path| path.to_str().map(str::to_owned))
        .ok_or_else(|| EngineError::NotFound(reference.to_owned()))
}

/// Labels as the relationship writes them: each `since` seen from where it is.
pub(crate) fn carried(from: &str, relation: &str, labels: &[LabelView]) -> Vec<Labelled> {
    let folder = Path::new(relation).parent().unwrap_or(Path::new(""));
    let since = |written: &str| {
        resolved(from, written).map_or_else(
            |_| written.to_owned(),
            |target| roots::relative(folder, &target),
        )
    };
    labels
        .iter()
        .map(|label| Labelled {
            value: label.value.clone(),
            since: label.since.as_deref().map(since),
        })
        .collect()
}

pub(crate) fn add_missing(labels: &mut Vec<Labelled>, more: Vec<Labelled>) {
    for label in more {
        if !labels.iter().any(|one| one.since == label.since) {
            labels.push(label);
        }
    }
}
