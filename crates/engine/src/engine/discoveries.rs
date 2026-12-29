//! «Descubrimientos» over the open work: reading the moments, and changing the «Quién lo sabe» of
//! one root. Each change is one version of the root and can be undone.

use std::path::{Path, PathBuf};

use std::sync::Arc;

use vivarium_core::Kit;

use super::additions::splice;
use super::{Engine, lock};
use crate::additions::Log;
use crate::discoveries::{
    self, Discoveries, DiscoveryChange, DiscoveryReceipt, Request, Stands, Study,
};
use crate::error::EngineError;
use crate::index::Mentions;
use crate::payload::RootType;
use crate::roots::{self, OpenRoot, RootNames};
use crate::store::{self, Directory};
use crate::tree::{self, Locations, Node};
use crate::who_knows::{self, KnowsState};

/// The branches as the views see them.
struct Telling {
    nodes: Vec<Node>,
    parts: Vec<usize>,
    locations: Locations,
    /// The branch she is writing, when it is not published.
    here: Option<usize>,
    level: String,
}

impl Telling {
    fn read(path: &Path, work: &Directory, kit: &Kit) -> Result<Self, EngineError> {
        let nodes = tree::scan_open(work, kit);
        let parts = discoveries::parts_of(&nodes, |node| kit.is_publishable(&node.level.id));
        let here = tree::last_changed(path, &nodes, kit)
            .map(|(at, _)| at)
            .filter(|at| !nodes[*at].firm);
        let level =
            tree::grouping_type(&nodes).map_or_else(String::new, |level| level.label.clone());
        Ok(Self {
            here,
            parts,
            level,
            locations: Locations::read(work)?,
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
    let telling = Telling::read(work.path(), work, kit)?;
    let draft_note = crate::kit::additions(kit).draft_note.clone();
    let request = Request {
        root,
        source,
        nodes: &telling.nodes,
        parts: &telling.parts,
        locations: &telling.locations,
        here: telling.here,
        draft_note: &draft_note,
    };
    discoveries::apply(&request, change).map(|applied| applied.text)
}

/// A root in the old format is written in the new one only when a version can be kept first.
fn versioned_first(converts: bool, source: &str) -> Result<(), EngineError> {
    if converts || !roots::old_said(source) {
        return Ok(());
    }
    let why = "no version could be kept first".to_owned();
    Err(EngineError::SaveFailed(why))
}

/// What someone holds, said in the entries of a root in the old format.
fn old_entry(
    root: &OpenRoot,
    order: &[String],
    (who, state, part): (&str, Option<Stands>, &str),
) -> Result<Option<discoveries::Applied>, EngineError> {
    let state = match state {
        None => KnowsState::Unaware,
        Some(Stands::Suspects) => KnowsState::Suspects,
        Some(Stands::Knows) => KnowsState::Knows,
    };
    let next = who_knows::changed(&who_knows::Change {
        secret: root.id(),
        file: root.source(),
        who,
        moment: part,
        state,
        order,
    })?;
    Ok(next.map(|text| discoveries::Applied {
        text,
        written: false,
        was_planned: None,
    }))
}

/// Whether the work speaks only of who reads: its species is the free one.
fn reader_only(path: &Path) -> bool {
    crate::kit::species_word(path, "x-vivarium-species").as_deref() == Some("free")
}

/// The moments of a work, worked out from its folder.
pub(crate) fn discoveries_of(
    work: &Directory,
    kit: &Kit,
    types: &[RootType],
    names: Arc<RootNames>,
) -> Result<Discoveries, EngineError> {
    let path = work.path().to_path_buf();
    let telling = Telling::read(&path, work, kit)?;
    let listed: Vec<_> = roots::catalogue(&path, types)?
        .roots
        .into_iter()
        .filter(|root| !root.malformed && !root.deprecated)
        .collect();
    let mentions = Mentions::read_at(work.clone(), names)?;
    let log = Log::read(work)?;
    let aside = crate::metrics_aside::read(work);
    Ok(discoveries::read(&Study {
        work,
        nodes: &telling.nodes,
        parts: &telling.parts,
        locations: &telling.locations,
        roots: &listed,
        mentions: &mentions,
        log: &log.entries,
        aside: &aside,
        here: telling.here,
        reader_only: reader_only(&path),
        level: telling.level,
    }))
}

impl Engine {
    /// The moments of the work, worked out from its roots.
    ///
    /// # Errors
    /// When the work is not there or cannot be read.
    pub fn discoveries(&self, work_id: &str) -> Result<Discoveries, EngineError> {
        let read = || self.read_discoveries(work_id);
        let Ok(open) = self.index_work(work_id) else {
            return read();
        };
        let sources = || self.work_sources(&open, Vec::new());
        open.kept.discoveries.get(sources, read)
    }

    fn read_discoveries(&self, work_id: &str) -> Result<Discoveries, EngineError> {
        let path = self.work(work_id)?;
        let work = Directory::open(&path)?;
        let kit = self.work_kit(&path);
        let types = self.root_types_for(&path);
        discoveries_of(&work, &kit, &types, self.root_names(&path)?)
    }

    /// Makes one change of a view to a root's «Quién lo sabe». The receipt's undo takes it back
    /// with `undo_addition`.
    ///
    /// # Errors
    /// When the root or the part is not there, the root changed meanwhile or its header cannot take it.
    pub fn change_discovery(
        &self,
        work_id: &str,
        root_id: &str,
        change: &DiscoveryChange,
    ) -> Result<DiscoveryReceipt, EngineError> {
        let made = self.written_discovery(work_id, root_id, change)?;
        made.ok_or_else(|| EngineError::Invalid("the root already says that".to_owned()))
    }

    /// The only writer of who knows what: the change and its receipt. None when the root already
    /// says it.
    fn written_discovery(
        &self,
        work_id: &str,
        root_id: &str,
        change: &DiscoveryChange,
    ) -> Result<Option<DiscoveryReceipt>, EngineError> {
        let _recording = lock(&self.recording);
        let mut held = lock(&self.state);
        let path = held.work(work_id)?;
        let files = store::review::lock(&path)?;
        let space = held.root()?.to_path_buf();
        let work = Directory::open(&path)?;
        let root = OpenRoot::read(&path, root_id)?;
        let (made, converts) = self.said((&space, &path), &work, &root, change)?;
        let Some(applied) = made else {
            return Ok(None);
        };
        let undo = splice(&mut held, &work, root.id(), (root.source(), &applied.text))?;
        // The first root written in the new format brings the templates of the space with it.
        let brings = converts && !roots::old_said(&applied.text);
        brings.then(|| self.give_templates(&mut held.store, &space, &path));
        held.open_root = None;
        drop(files);
        drop(held);
        self.refresh_mentions(&path, work_id);
        let receipt = DiscoveryReceipt {
            undo,
            written: applied.written,
            was_planned: applied.was_planned,
        };
        Ok(Some(receipt))
    }

    /// The root with the change said in it, none when it already says it, and whether writing it
    /// turns the root into the new format.
    fn said(
        &self,
        (space, path): (&Path, &Path),
        work: &Directory,
        root: &OpenRoot,
        change: &DiscoveryChange,
    ) -> Result<(Option<discoveries::Applied>, bool), EngineError> {
        // A root still in the old format keeps it: it has nothing planned to keep in step, so no
        // version is kept for it either.
        if let DiscoveryChange::Stand { who, state, part } = change
            && roots::old_said(root.source())
        {
            let made = old_entry(root, &self.order(path, work), (who, *state, part))?;
            return Ok((made, false));
        }
        let converts = self.may_convert(space, path, root);
        versioned_first(converts, root.source())?;
        let turned = roots::turned(root.source());
        let applied = self.applied(path, work, (root.id(), &turned), change)?;
        Ok(((applied.text != *turned).then_some(applied), converts))
    }

    fn order(&self, path: &Path, work: &Directory) -> Vec<String> {
        let nodes = tree::scan_open(work, &self.work_kit(path));
        nodes.into_iter().map(|node| node.id).collect()
    }

    fn applied(
        &self,
        path: &Path,
        work: &Directory,
        (root, source): (&str, &str),
        change: &DiscoveryChange,
    ) -> Result<discoveries::Applied, EngineError> {
        let kit = self.work_kit(path);
        let telling = Telling::read(path, work, &kit)?;
        let draft_note = crate::kit::additions(&kit).draft_note.clone();
        discoveries::apply(
            &Request {
                root,
                source,
                nodes: &telling.nodes,
                parts: &telling.parts,
                locations: &telling.locations,
                here: telling.here,
                draft_note: &draft_note,
            },
            change,
        )
    }

    /// After branches went, what each root said happens or happened there is undecided again.
    pub(super) fn forget_branches(
        &self,
        work_id: &str,
        gone: &[(String, String)],
    ) -> Result<(), EngineError> {
        let mut state = lock(&self.state);
        let path = state.work(work_id)?;
        let _files = store::review::lock(&path)?;
        let work = Directory::open(&path)?;
        let locations = Locations::read(&work)?;
        for source in roots::root_sources(&work) {
            let Some(next) = discoveries::forgotten(&source.id, &source.source, &locations, gone)
            else {
                continue;
            };
            let base = store::hash(source.source.as_bytes());
            state
                .store
                .write_inside(&work, Path::new(&source.id), next.as_bytes(), &base)
                .map_err(super::refused)?;
            state.open_root = None;
        }
        Ok(())
    }

    /// The branches a deletion takes, with how each is called while they are there.
    pub(super) fn called(
        &self,
        work_id: &str,
        files: &[PathBuf],
    ) -> Result<Vec<(String, String)>, EngineError> {
        let path = self.work(work_id)?;
        let work = Directory::open(&path)?;
        let nodes = tree::scan_open(&work, &self.work_kit(&path));
        Ok(nodes
            .iter()
            .enumerate()
            .filter(|(_, node)| files.iter().any(|file| file == Path::new(&node.id)))
            .map(|(at, node)| (node.id.clone(), discoveries::label(&nodes, at)))
            .collect())
    }
}
