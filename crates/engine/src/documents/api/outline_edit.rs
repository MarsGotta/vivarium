//! The changes the Escaleta's views make (P19): each is written through the store, over the bytes that were read, in
//! the outline's file and, where the tree itself changes, in the branches the tree's own paths write. A move can be
//! undone while no file it wrote changed since.

mod book;
mod stations;
mod units;

use std::path::Path;

use vivarium_core::{Kit, ViewWords};

use crate::base::error::EngineError;
use crate::base::random;
use crate::documents::outline::{OutlineChange, OutlineReceipt};
use crate::engine::{Engine, State};
use crate::kit::templates::root_types_of;
use crate::kit::{self, OutlineConfig};
use crate::roots;
use crate::roots::payload::RootCatalogue;
use crate::store::{self, Change, Directory};
use crate::tree::{self, Planned};

/// The last change that can be taken back: the files it wrote, with what each held before and after.
pub(crate) struct OutlineUndo {
    token: String,
    work_id: String,
    changes: Vec<Change>,
    /// Where the move took each file, so that taking it back can say where each one returns.
    moved: Moves,
}

/// Files that changed place inside a work, each as `(from, to)`.
type Moves = Vec<(String, String)>;

impl State {
    /// What the move `token` names wrote, while it is the one that can be taken back.
    pub(crate) fn outline_written(
        &self,
        work_id: &str,
        token: &str,
    ) -> Result<&[Change], EngineError> {
        self.outline_undo
            .as_ref()
            .filter(|undo| undo.token == token && undo.work_id == work_id)
            .map(|undo| undo.changes.as_slice())
            .ok_or_else(|| EngineError::Invalid("there is nothing to undo".to_owned()))
    }
}

/// What every change is made with.
pub(crate) struct Desk<'a> {
    state: &'a mut State,
    work_id: &'a str,
    pub(crate) work: &'a Path,
    pub(crate) dir: &'a Directory,
    pub(crate) kit: &'a Kit,
    pub(crate) config: &'a OutlineConfig,
    pub(crate) words: &'a ViewWords,
    pub(crate) catalogue: &'a RootCatalogue,
    /// What the change has written so far.
    written: Vec<Change>,
    moved: Moves,
}

impl Desk<'_> {
    /// The open document and its revision, which the tree's changes check.
    fn open(&self) -> Option<(&str, &str)> {
        let open = self.state.open.as_ref();
        open.and_then(|open| open.base_in(self.work_id))
    }

    fn write(&mut self, changes: &[Change]) -> Result<(), EngineError> {
        self.state.write_step(self.dir, changes, &mut self.written)
    }

    fn change_tree(&mut self, planned: &Planned) -> Result<(), EngineError> {
        self.write(&planned.changes)?;
        planned.tidy(self.dir);
        self.moved.extend_from_slice(&planned.moves);
        Ok(())
    }

    /// Runs a change made of several writes: one that fails takes back the ones before it.
    fn whole(
        mut self,
        run: impl FnOnce(&mut Self) -> Result<Done, EngineError>,
    ) -> Result<(Done, Moves), EngineError> {
        match run(&mut self) {
            Ok(done) => Ok((done, self.moved)),
            Err(error) => {
                self.state.take_back_steps(self.dir, &self.written);
                Err(error)
            }
        }
    }
}

/// What a change wrote.
#[derive(Default)]
pub(crate) struct Done {
    pub(crate) receipt: OutlineReceipt,
    /// The changes «Deshacer» takes back.
    pub(crate) undoable: Vec<Change>,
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
        let mut hold = self.hold(work_id)?;
        let (state, directory) = hold.parts();
        let written = state.outline_written(work_id, token)?;
        let back: Vec<Change> = written.iter().rev().map(Change::reversed).collect();
        state.write_files(directory, &back)?;
        // Forgotten only once written: a refused write can be asked for again.
        let moved = state.outline_undo.take().map_or_else(Vec::new, |undo| {
            let back = undo.moved.into_iter().rev();
            back.map(|(from, to)| (to, from)).collect()
        });
        tree::clear_left(directory.path(), &back);
        let directory = directory.clone();
        drop(hold);
        self.follow_her_moves(work_id, &moved);
        self.refresh_mentions(directory.path(), work_id);
        Ok(())
    }

    /// Runs one change with the work locked and keeps what can be taken back.
    pub(crate) fn at_desk(
        &self,
        work_id: &str,
        run: impl FnOnce(&mut Desk<'_>) -> Result<Done, EngineError>,
    ) -> Result<OutlineReceipt, EngineError> {
        let mut hold = self.hold(work_id)?;
        let (state, directory) = hold.parts();
        let kit = self.work_kit(directory.path()).into_owned();
        let config = kit::outline(&kit, kit::work_form(directory.path()).as_deref())
            .ok_or_else(|| EngineError::Invalid("the work's kit has no outline".to_owned()))?;
        let words = kit::view_words(&kit);
        let catalogue = roots::catalogue(directory.path(), &root_types_of(directory.path()))?;
        let desk = Desk {
            state,
            work_id,
            work: directory.path(),
            dir: directory,
            kit: &kit,
            config: &config,
            words: &words,
            catalogue: &catalogue,
            written: Vec::new(),
            moved: Vec::new(),
        };
        let (done, moved) = desk.whole(run)?;
        let mut receipt = done.receipt;
        if !done.undoable.is_empty() {
            let wrote = (done.undoable, moved.clone());
            let token = keep(&mut state.outline_undo, work_id, &receipt, wrote)?;
            receipt.undo = Some(token);
        }
        let directory = directory.clone();
        drop(hold);
        self.follow_her_moves(work_id, &moved);
        self.refresh_mentions(directory.path(), work_id);
        Ok(receipt)
    }
}

/// Keeps the changes for «Deshacer»: added to the move they belong to, or a new one.
fn keep(
    slot: &mut Option<OutlineUndo>,
    work_id: &str,
    receipt: &OutlineReceipt,
    (changes, moved): (Vec<Change>, Moves),
) -> Result<String, EngineError> {
    if let Some(undo) = slot
        .as_mut()
        .filter(|undo| receipt.undo.as_deref() == Some(undo.token.as_str()))
    {
        store::follow_on(&mut undo.changes, &changes);
        undo.moved.extend(moved);
        return Ok(undo.token.clone());
    }
    let token = random::token()?;
    *slot = Some(OutlineUndo {
        token: token.clone(),
        work_id: work_id.to_owned(),
        changes,
        moved,
    });
    Ok(token)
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
