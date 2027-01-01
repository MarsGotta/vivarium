//! What the author does to the scenes of the open part, and what the work's navigator lists. Every
//! change is one write of the part's file through the store, over the bytes the editor was based on.

use crate::base::error::EngineError;
use crate::engine::Engine;
use crate::store::{self, Store};
use crate::text::scenes::{self, SceneAction, SceneList, SceneReceipt};
use crate::writing::open_part::{CommentsGo, Open};

impl Engine {
    /// The scenes of every part of the work, and the kinds of scene its kit names. Nothing is written.
    ///
    /// # Errors
    /// When the work is not there or cannot be read.
    pub fn work_scenes(&self, work_id: &str) -> Result<SceneList, EngineError> {
        let work = self.work(work_id)?;
        let directory = store::Directory::open(&work)?;
        let kit = self.work_kit(&work);
        Ok(scenes::list(&directory, &kit))
    }

    /// Changes the scenes of the open branch: gives them ids, starts a scene, joins two, or writes
    /// what the author says about one. The change is written to the branch's file only over the bytes
    /// the editor was based on, and the editor opens the branch again from what was saved.
    ///
    /// # Errors
    /// When the branch is not the open one, when its file changed outside since it was read (nothing
    /// is written), when the action does not fit the part, or when the folder does not let the file be
    /// written (nothing is written).
    pub fn scene_action(
        &self,
        work_id: &str,
        branch_id: &str,
        base: &str,
        action: SceneAction,
    ) -> Result<SceneReceipt, EngineError> {
        let mut hold = self.hold(work_id)?;
        let (state, work) = hold.parts();
        let kit = self.work_kit(work.path());
        let (open, store) = state.editing(work_id, branch_id)?;
        apply(store, open, work.path(), &kit, base, action)
    }
}

pub(crate) fn apply(
    store: &mut Store,
    open: &mut Open,
    work: &std::path::Path,
    kit: &vivarium_core::Kit,
    base: &str,
    action: SceneAction,
) -> Result<SceneReceipt, EngineError> {
    open.stands_at(base)?;
    let (source, started) = scenes::change(open.document(), kit, action)?;
    commit(store, open, work, base, source, started)
}

/// Writes the new text of the open part through the store, over the bytes the editor was based on.
pub(crate) fn commit(
    store: &mut Store,
    open: &mut Open,
    work: &std::path::Path,
    base: &str,
    source: String,
    started: Option<String>,
) -> Result<SceneReceipt, EngineError> {
    if source != open.document().source() {
        if open.locked() {
            return Err(EngineError::Locked);
        }
        let document = open.document().reread(source);
        open.write(store, work, document, base, CommentsGo::WithTheirWords)?;
    }
    Ok(SceneReceipt {
        revision: open.hash().to_owned(),
        started,
    })
}
