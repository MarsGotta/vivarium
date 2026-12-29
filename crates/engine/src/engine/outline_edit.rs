//! The changes the Escaleta's views make (P19): each is written through the store, over the bytes that were read, in
//! the outline's file and, where the tree itself changes, in the branches the tree's own paths write. A move can be
//! undone while no file it wrote changed since.

mod book;
mod stations;
mod units;

use std::path::Path;

use vivarium_core::{Kit, ViewWords};

use super::{Engine, lock};
use crate::error::EngineError;
use crate::kit::{self, OutlineConfig};
use crate::outline_view::{OutlineChange, OutlineReceipt};
use crate::store::{self, Change, Directory, Store};

/// The last change that can be taken back: the files it wrote, with what each held before and after.
pub(super) struct OutlineUndo {
    token: String,
    work_id: String,
    changes: Vec<Change>,
}

/// What every change is made with.
pub(super) struct Desk<'a> {
    pub(super) store: &'a mut Store,
    pub(super) work: &'a Path,
    pub(super) dir: &'a Directory,
    pub(super) kit: &'a Kit,
    pub(super) config: &'a OutlineConfig,
    pub(super) words: &'a ViewWords,
    pub(super) catalogue: &'a crate::payload::RootCatalogue,
    /// The open document and its revision, which the tree's changes check.
    pub(super) open: Option<(String, String)>,
}

/// What a change wrote.
#[derive(Default)]
pub(super) struct Done {
    pub(super) receipt: OutlineReceipt,
    /// The changes «Deshacer» takes back.
    pub(super) undoable: Vec<Change>,
    /// The files written, so that the open one is read again.
    pub(super) wrote: Vec<String>,
}

impl Engine {
    /// Makes one change the Escaleta's views ask for.
    ///
    /// # Errors
    /// When the work, a branch or the change is not allowed, when a file changed outside since it was read (nothing
    /// is written for that file), or when the folder does not let it be written.
    pub fn outline_change(
        &self,
        work_id: &str,
        change: &OutlineChange,
    ) -> Result<OutlineReceipt, EngineError> {
        match change {
            OutlineChange::Remove { station } => self.outline_remove(work_id, station),
            OutlineChange::Thread { name, marks } => self.outline_thread(work_id, name, marks),
            _ => self.at_desk(work_id, |desk| apply(desk, change)),
        }
    }

    /// Takes back the move `token` names, putting back exactly the bytes there were.
    ///
    /// # Errors
    /// When it is not the last move, or one of its files changed since (nothing is written then).
    pub fn outline_undo(&self, work_id: &str, token: &str) -> Result<(), EngineError> {
        let mut state = lock(&self.state);
        let work = state.work(work_id)?;
        let directory = Directory::open(&work)?;
        let _files = store::review::lock_at(&directory)?;
        let undo = state
            .outline_undo
            .take_if(|undo| undo.token == token && undo.work_id == work_id)
            .ok_or_else(|| EngineError::Invalid("there is nothing to undo".to_owned()))?;
        let back: Vec<Change> = undo.changes.iter().rev().map(reversed).collect();
        state
            .store
            .reorder(&directory, &back)
            .map_err(super::refused)?;
        state.open = None;
        state.reported = None;
        drop(_files);
        drop(state);
        self.refresh_mentions(&work, work_id);
        Ok(())
    }

    /// Runs one change with the work locked, keeps what can be taken back and lets the open document be read again.
    pub(super) fn at_desk(
        &self,
        work_id: &str,
        run: impl FnOnce(&mut Desk<'_>) -> Result<Done, EngineError>,
    ) -> Result<OutlineReceipt, EngineError> {
        let mut state = lock(&self.state);
        let work = state.work(work_id)?;
        let directory = Directory::open(&work)?;
        let files = store::review::lock_at(&directory)?;
        let kit = self.work_kit(&work).into_owned();
        let config = kit::outline(&kit, kit::work_form(&work).as_deref())
            .ok_or_else(|| EngineError::Invalid("the work's kit has no outline".to_owned()))?;
        let words = kit::view_words(&kit);
        let catalogue = crate::roots::catalogue(&work, &self.root_types_for(&work))?;
        let open = state
            .open
            .as_ref()
            .filter(|open| open.work_id == work_id)
            .map(|open| (open.branch_id.clone(), open.hash.clone()));
        let done = run(&mut Desk {
            store: &mut state.store,
            work: &work,
            dir: &directory,
            kit: &kit,
            config: &config,
            words: &words,
            catalogue: &catalogue,
            open,
        })?;
        let mut receipt = done.receipt;
        if !done.undoable.is_empty() {
            let token = keep(&mut state.outline_undo, work_id, &receipt, done.undoable)?;
            receipt.undo = Some(token);
        }
        let opened = state.open.as_ref().map(|open| open.branch_id.clone());
        if opened.is_some_and(|id| done.wrote.contains(&id)) {
            state.open = None;
            state.reported = None;
        }
        drop(files);
        drop(state);
        self.refresh_mentions(&work, work_id);
        Ok(receipt)
    }
}

/// Keeps the changes for «Deshacer»: added to the move they belong to, or a new one.
fn keep(
    slot: &mut Option<OutlineUndo>,
    work_id: &str,
    receipt: &OutlineReceipt,
    changes: Vec<Change>,
) -> Result<String, EngineError> {
    if let Some(undo) = slot
        .as_mut()
        .filter(|undo| receipt.undo.as_deref() == Some(undo.token.as_str()))
    {
        undo.changes.extend(changes);
        return Ok(undo.token.clone());
    }
    let token = crate::random::token()?;
    *slot = Some(OutlineUndo {
        token: token.clone(),
        work_id: work_id.to_owned(),
        changes,
    });
    Ok(token)
}

/// The change that puts a file back.
fn reversed(change: &Change) -> Change {
    Change {
        path: change.path.clone(),
        before: change.after.clone(),
        after: change.before.clone(),
        permissions: change.permissions.clone(),
    }
}

fn apply(desk: &mut Desk<'_>, change: &OutlineChange) -> Result<Done, EngineError> {
    match change {
        OutlineChange::Summary { branch, text } => units::summary(desk, branch, text),
        OutlineChange::Narrator { branch, name } => units::narrator(desk, branch, name),
        OutlineChange::Move { branch, action } => units::move_to(desk, branch, action),
        OutlineChange::Day { branch, day, after } => units::day(desk, branch, day, after.clone()),
        OutlineChange::AddUnit { parent, before } => units::add(desk, parent, before.as_deref()),
        OutlineChange::AddStation => stations::add(desk),
        OutlineChange::Station {
            station,
            name,
            summary,
            day,
        } => stations::edit(
            desk,
            station,
            (name.as_deref(), summary.as_deref()),
            day.as_deref(),
        ),
        OutlineChange::Duplicate { station } => stations::duplicate(desk, station),
        OutlineChange::Scheme { stations } => stations::scheme(desk, stations),
        OutlineChange::Remove { .. } | OutlineChange::Thread { .. } => Err(EngineError::Invalid(
            "that change is made on its own".to_owned(),
        )),
    }
}
