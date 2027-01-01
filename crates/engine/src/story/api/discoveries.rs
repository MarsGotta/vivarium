//! «Descubrimientos» over the open work: reading the moments, and changing the «Quién lo sabe» of
//! one root. Each change is one version of the root and can be undone.

use std::path::{Path, PathBuf};

use crate::base::error::EngineError;
use crate::engine::Engine;
use crate::kit;
use crate::roots::api::additions::splice;
use crate::roots::api::convert::{Kept, turns};
use crate::roots::templates::give_templates;
use crate::roots::{self, OpenRoot};
use crate::store::{self, Directory};
use crate::story::discoveries::telling::{Telling, discoveries_of};
use crate::story::discoveries::{
    self, Discoveries, DiscoveryChange, DiscoveryReceipt, Request, Stands,
};
use crate::story::who_knows::{self, KnowsState};
use crate::tree;
use crate::tree::opened::OpenedWork;

/// A root in the old format is written in the new one only when a version can be kept first.
fn versioned_first(converts: bool, source: &str) -> Result<(), EngineError> {
    if converts || !roots::old_said(source) {
        return Ok(());
    }
    let why = "no version could be kept first".to_owned();
    Err(EngineError::SaveFailed(why))
}

/// Saying what someone holds leaves a root in the old format as it is: it has nothing planned to keep in step, so no version is
/// kept for it either.
fn keeps_its_format(change: &DiscoveryChange, root: &OpenRoot) -> bool {
    matches!(change, DiscoveryChange::Stand { .. }) && roots::old_said(root.source())
}

/// What someone holds, said in the entries of a root in the old format.
fn old_entry(
    root: &OpenRoot,
    (order, moves): (&[String], &tree::Locations),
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
        moves,
    })?;
    Ok(next.map(|text| discoveries::Applied {
        text,
        written: false,
        was_planned: None,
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
        let opened = OpenedWork::new(Directory::open(&path)?, &self.kit);
        discoveries_of(&opened, opened.root_types(), self.root_names(&path)?)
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
        let kept =
            self.keep_to_convert(work_id, root_id, |root| !keeps_its_format(change, root))?;
        let made = self.write_discovery(work_id, root_id, change, kept.as_ref())?;
        drop(kept);
        Ok(made.map(|(receipt, work)| {
            self.refresh_mentions(&work, work_id);
            receipt
        }))
    }

    /// The write itself, under the locks, with the folder of the work it was made in.
    fn write_discovery(
        &self,
        work_id: &str,
        root_id: &str,
        change: &DiscoveryChange,
        kept: Option<&Kept<'_>>,
    ) -> Result<Option<(DiscoveryReceipt, PathBuf)>, EngineError> {
        let mut held = self.state();
        let path = held.work(work_id)?;
        let files = store::review::lock(&path)?;
        let space = held.root()?.to_path_buf();
        let work = Directory::open(&path)?;
        let root = OpenRoot::read(&path, root_id)?;
        let converts = turns(kept, &root);
        let made = self.said(&path, &work, &root, (change, converts))?;
        let Some(applied) = made else {
            return Ok(None);
        };
        let undo = splice(&mut held, &work, root.id(), (root.source(), &applied.text))?;
        // The first root written in the new format brings the templates of the space with it.
        let brings = converts && !roots::old_said(&applied.text);
        brings.then(|| give_templates(&mut held.store, &space, &path));
        drop(files);
        drop(held);
        let receipt = DiscoveryReceipt {
            undo,
            written: applied.written,
            was_planned: applied.was_planned,
        };
        Ok(Some((receipt, path)))
    }

    /// The root with the change said in it, none when it already says it. `converts` says writing it turns the root into the new
    /// format.
    fn said(
        &self,
        path: &Path,
        work: &Directory,
        root: &OpenRoot,
        (change, converts): (&DiscoveryChange, bool),
    ) -> Result<Option<discoveries::Applied>, EngineError> {
        if let DiscoveryChange::Stand { who, state, part } = change
            && keeps_its_format(change, root)
        {
            let order = self.order(path, work);
            let moves = tree::Locations::read(work)?;
            return old_entry(root, (&order, &moves), (who, *state, part));
        }
        versioned_first(converts, root.source())?;
        let turned = roots::turned(root.source());
        let applied = self.applied(path, work, (root.id(), &turned), change)?;
        Ok((applied.text != *turned).then_some(applied))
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
        let opened = OpenedWork::with_kit(work.clone(), &kit);
        let telling = Telling::read(&opened)?;
        let draft_note = kit::additions(&kit).draft_note.clone();
        discoveries::apply(
            &Request {
                root,
                source,
                nodes: telling.nodes,
                parts: &telling.parts,
                locations: &telling.locations,
                here: telling.here,
                draft_note: &draft_note,
            },
            change,
        )
    }
}
