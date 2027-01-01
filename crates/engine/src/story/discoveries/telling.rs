//! The moments of a work, worked out from its folder.

use std::path::Path;
use std::sync::Arc;

use vivarium_core::Kit;

use crate::base::error::EngineError;
use crate::kit;
use crate::kit::payload::RootType;
use crate::roots::additions::Log;
use crate::roots::{self, RootNames};
use crate::store::Directory;
use crate::story::discoveries::{self, Discoveries, DiscoveryChange, Request, Study};
use crate::story::index::Mentions;
use crate::story::metrics_aside;
use crate::tree::opened::OpenedWork;
use crate::tree::{self, Locations, Node};

/// The branches as the views see them.
pub(crate) struct Telling<'w> {
    pub(crate) nodes: &'w [Node],
    pub(crate) parts: Vec<usize>,
    pub(crate) locations: Locations,
    /// The branch she is writing, when it is not published.
    pub(crate) here: Option<usize>,
    level: String,
}

impl<'w> Telling<'w> {
    pub(crate) fn read(work: &'w OpenedWork<'_>) -> Result<Self, EngineError> {
        let (nodes, kit) = (work.nodes(), work.kit());
        let parts = discoveries::parts_of(nodes, |node| kit.is_publishable(&node.level.id));
        let here = tree::last_changed(work.directory().path(), nodes, kit)
            .map(|(at, _)| at)
            .filter(|at| !nodes[*at].firm);
        let level =
            tree::grouping_type(nodes).map_or_else(String::new, |level| level.label.clone());
        Ok(Self {
            here,
            parts,
            level,
            locations: Locations::read(work.directory())?,
            nodes,
        })
    }
}

/// The root as a view's change would leave it, without writing it: what a proposal is checked with.
pub(crate) fn tried(
    work: &Directory,
    kit: &Kit,
    (root, source): (&str, &str),
    change: &DiscoveryChange,
) -> Result<String, EngineError> {
    let opened = OpenedWork::with_kit(work.clone(), kit);
    let telling = Telling::read(&opened)?;
    let draft_note = kit::additions(kit).draft_note.clone();
    let request = Request {
        root,
        source,
        nodes: telling.nodes,
        parts: &telling.parts,
        locations: &telling.locations,
        here: telling.here,
        draft_note: &draft_note,
    };
    discoveries::apply(&request, change).map(|applied| applied.text)
}

/// Whether the work speaks only of who reads: its species is one the author divides as she says.
pub(crate) fn reader_only(path: &Path) -> bool {
    kit::species_word(path, "x-vivarium-species").is_some_and(|id| kit::traits(&id).own_levels)
}

/// The moments of a work, worked out from its folder.
pub(crate) fn discoveries_of(
    opened: &OpenedWork<'_>,
    types: &[RootType],
    names: Arc<RootNames>,
) -> Result<Discoveries, EngineError> {
    let work = opened.directory();
    let path = work.path();
    let telling = Telling::read(opened)?;
    let listed: Vec<_> = roots::catalogue(path, types)?
        .roots
        .into_iter()
        .filter(|root| !root.malformed && !root.deprecated)
        .collect();
    let mentions = Mentions::read_at(work.clone(), names)?;
    let log = Log::read(work)?;
    let aside = metrics_aside::read(work);
    Ok(discoveries::read(&Study {
        work: opened,
        nodes: telling.nodes,
        parts: &telling.parts,
        locations: &telling.locations,
        roots: &listed,
        mentions: &mentions,
        log: &log.entries,
        aside: &aside,
        here: telling.here,
        reader_only: reader_only(path),
        level: telling.level,
    }))
}
