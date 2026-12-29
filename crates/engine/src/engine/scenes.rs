//! What the author does to the scenes of the open part, and what the work's navigator lists. Every
//! change is one write of the part's file through the store, over the bytes the editor was based on.

use super::{Open, State, advance_review, block_view, lock};
use crate::Engine;
use crate::error::EngineError;
use crate::payload::VersionText;
use crate::scenes::{self, SceneAction, SceneList, SceneReceipt};
use crate::store::{self, Stamp, Store};
use vivarium_core::Document;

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
        let mut state = lock(&self.state);
        let work = state.work(work_id)?;
        let _files = store::review::lock(&work)?;
        let kit = self.work_kit(&work);
        let State {
            open,
            reported,
            store,
            ..
        } = &mut *state;
        let open = open
            .as_mut()
            .filter(|open| open.work_id == work_id && open.branch_id == branch_id)
            .ok_or_else(|| EngineError::Invalid("the branch is not the open one".to_owned()))?;
        let receipt = apply(store, open, &work, &kit, base, action)?;
        *reported = None;
        Ok(receipt)
    }

    /// The text of one scene as an earlier version of the branch had it, found by the scene's id:
    /// what the Versions tab shows when the author asks about a scene.
    ///
    /// # Errors
    /// When the branch or the version is not there, or the version had no scene with that id.
    pub fn scene_version_text(
        &self,
        work_id: &str,
        branch_id: &str,
        version_id: &str,
        scene_id: &str,
    ) -> Result<VersionText, EngineError> {
        let file = self.branch_file(work_id, branch_id)?;
        let root = self.root()?;
        let bytes = store::bytes_of(&root, version_id, &file)
            .ok_or_else(|| EngineError::NotFound(version_id.to_owned()))?;
        let source = String::from_utf8(bytes)
            .map_err(|_| EngineError::Invalid("the version is not UTF-8 text".to_owned()))?;
        let document = Document::parse(source);
        let scene = document
            .scenes()
            .into_iter()
            .find(|scene| scene.id.as_deref() == Some(scene_id))
            .ok_or_else(|| EngineError::NotFound(scene_id.to_owned()))?;
        let blocks = document.blocks();
        let from = scene
            .first_block
            .as_ref()
            .and_then(|id| blocks.iter().position(|b| &b.id == id));
        let to = scene
            .last_block
            .as_ref()
            .and_then(|id| blocks.iter().position(|b| &b.id == id));
        let shown = match (from, to) {
            (Some(from), Some(to)) => blocks[from..=to]
                .iter()
                .map(|block| block_view(&document, block))
                .collect(),
            _ => Vec::new(),
        };
        Ok(VersionText {
            id: version_id.to_owned(),
            blocks: shown,
        })
    }
}

pub(super) fn apply(
    store: &mut Store,
    open: &mut Open,
    work: &std::path::Path,
    kit: &vivarium_core::Kit,
    base: &str,
    action: SceneAction,
) -> Result<SceneReceipt, EngineError> {
    if open.hash != base {
        return Err(EngineError::ExternalEditConflict);
    }
    open.read_revision(base)?;
    let (source, started) = scenes::change(&open.document, kit, action)?;
    commit(store, open, work, base, source, started)
}

/// Writes the new text of the open part through the store, over the bytes the editor was based on.
pub(super) fn commit(
    store: &mut Store,
    open: &mut Open,
    work: &std::path::Path,
    base: &str,
    source: String,
    started: Option<String>,
) -> Result<SceneReceipt, EngineError> {
    if source == open.document.source() {
        return Ok(SceneReceipt {
            revision: open.hash.clone(),
            started,
        });
    }
    let document = Document::parse(source);
    if open.locked() {
        return Err(EngineError::Locked);
    }
    let revision = store::hash(document.source().as_bytes());
    let review = open.stage_review_edits(store, work, &document, &revision, None)?;
    open.write_prose_from(store, document.source(), base)?;
    advance_review(review, store, &revision);
    open.document = document.into();
    open.hash.clone_from(&revision);
    open.stamp = Stamp::of(&open.path)?;
    Ok(SceneReceipt { revision, started })
}
