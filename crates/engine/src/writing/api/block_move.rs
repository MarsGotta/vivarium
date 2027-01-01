//! Blocks that go from one file of the work to another, in one step.
//!
//! The author drags a block of the open part onto another part or document. Both files change or neither
//! does: the store installs the two replacements together, each over the bytes its file was read with, so a
//! file that moved on since is never written over. The move can be undone while both files still hold
//! what the move wrote.

use std::path::{Component, Path};

use vivarium_core::{Document, Status, read_branch_header, split};

use crate::base::error::EngineError;
use crate::base::locks::lock;
use crate::engine::{Engine, State};
use crate::roots;
use crate::store::{self, Change, Directory};
use crate::tree;
use crate::writing::comments::Review;
use crate::writing::open_part::{CommentsGo, Open, advance_review};

/// The two files of a move as they were and as the move left them, kept so that it can be taken back.
pub(crate) struct MovedBlocks {
    work: String,
    from: Side,
    to: Side,
}

#[derive(Clone)]
struct Side {
    branch: String,
    before: Vec<u8>,
    after: Vec<u8>,
}

impl Side {
    fn undone(&self) -> Side {
        Side {
            branch: self.branch.clone(),
            before: self.after.clone(),
            after: self.before.clone(),
        }
    }
}

impl Engine {
    /// Moves the blocks `block_ids` of the open part `from` to the end of the part or document `to`. Each
    /// block keeps its bytes. The part must be saved: `base` is the revision the editor holds.
    ///
    /// # Errors
    /// If the part is not the open one, a file changed since it was read (`ExternalEditConflict`), either file
    /// is locked, a block is a scene's own structure or is not there, or the files cannot be written. Nothing
    /// is written then.
    pub fn move_blocks(
        &self,
        work_id: &str,
        from: &str,
        to: &str,
        block_ids: &[String],
        base: &str,
    ) -> Result<(), EngineError> {
        if from == to || block_ids.is_empty() {
            return Err(EngineError::Invalid(
                "a block moves to another file".to_owned(),
            ));
        }
        let mut hold = self.hold(work_id)?;
        let (state, directory) = hold.parts();
        known_file(directory.path(), from)?;
        known_file(directory.path(), to)?;
        let moved = planned(state, work_id, directory, (from, to), (block_ids, base))?;
        install(state, directory.path(), directory, &moved)?;
        let directory = directory.clone();
        drop(hold);
        lock(&self.server).moved_blocks = Some(moved);
        self.refresh_mentions(directory.path(), work_id);
        Ok(())
    }

    /// Takes back the move made last: both files go back to what they were, only while both still hold
    /// what the move wrote. The files are not touched otherwise.
    ///
    /// # Errors
    /// If there is no such move or a file changed since it (`ExternalEditConflict`); nothing is written then.
    pub fn undo_block_move(&self, work_id: &str, from: &str, to: &str) -> Result<(), EngineError> {
        let moved = self.last_move_undone(work_id, from, to)?;
        let mut hold = self.hold(work_id)?;
        let (state, directory) = hold.parts();
        for side in [&moved.from, &moved.to] {
            if locked(&text_of(&side.after, &side.branch)?) {
                return Err(EngineError::Locked);
            }
        }
        install(state, directory.path(), directory, &moved)?;
        let directory = directory.clone();
        drop(hold);
        drop(lock(&self.server).moved_blocks.take());
        self.refresh_mentions(directory.path(), work_id);
        Ok(())
    }

    /// The move made last when it is the one named, turned round: what it wrote is what the files must still hold.
    fn last_move_undone(
        &self,
        work_id: &str,
        from: &str,
        to: &str,
    ) -> Result<MovedBlocks, EngineError> {
        let server = lock(&self.server);
        let moved = server.moved_blocks.as_ref().filter(|moved| {
            moved.work == work_id && moved.from.branch == from && moved.to.branch == to
        });
        moved
            .map(|moved| MovedBlocks {
                work: moved.work.clone(),
                from: moved.from.undone(),
                to: moved.to.undone(),
            })
            .ok_or_else(|| EngineError::NotFound(to.to_owned()))
    }
}

/// What a move of `ids` out of the open part `from` to `to` would write, checked against both files as they are.
fn planned(
    state: &State,
    work_id: &str,
    directory: &Directory,
    (from, to): (&str, &str),
    (ids, base): (&[String], &str),
) -> Result<MovedBlocks, EngineError> {
    let open = state.opened(work_id, from)?;
    let leaving = open.stands_at(base)?;
    if open.locked() {
        return Err(EngineError::Locked);
    }
    let (rest, texts) = open.document().without_blocks(ids)?;
    let arriving = directory
        .read(Path::new(to))
        .map_err(|_| EngineError::NotFound(to.to_owned()))?;
    let target = text_of(&arriving, to)?;
    if locked(&target) {
        return Err(EngineError::Locked);
    }
    let texts: Vec<String> = texts
        .iter()
        .map(|text| roots::text_carried(text, from, to))
        .collect();
    let grown = Document::parse(target).with_blocks_appended(&texts);
    Ok(MovedBlocks {
        work: work_id.to_owned(),
        from: Side {
            branch: from.to_owned(),
            before: leaving,
            after: rest.into_bytes(),
        },
        to: Side {
            branch: to.to_owned(),
            before: arriving,
            after: grown.into_bytes(),
        },
    })
}

fn text_of(bytes: &[u8], branch: &str) -> Result<String, EngineError> {
    String::from_utf8(bytes.to_vec())
        .map_err(|_| EngineError::Invalid(format!("{branch} is not UTF-8 text")))
}

/// Whether the file's own header locks its text: approved, scheduled or published.
fn locked(source: &str) -> bool {
    read_branch_header(split(source).front)
        .and_then(|info| info.status)
        .is_some_and(Status::is_locked)
}

/// Installs both replacements together. The open part, when it is one of them, is brought up to date as one
/// more change of its own text, with its comments kept by the review as for any save.
fn install(
    state: &mut State,
    work: &Path,
    directory: &Directory,
    moved: &MovedBlocks,
) -> Result<(), EngineError> {
    let State { open, store, .. } = state;
    let mut staged = None;
    if let Some(open) = open {
        for side in [&moved.from, &moved.to] {
            if open.is(&moved.work, &side.branch) {
                staged = Some(stage(store, open, work, side)?);
            }
        }
    }
    let changes: Vec<Change> = [&moved.from, &moved.to]
        .into_iter()
        .map(|side| Change {
            path: side.branch.clone().into(),
            before: Some(side.before.clone()),
            after: Some(side.after.clone()),
            permissions: None,
        })
        .collect();
    store
        .reorder(directory, &changes)
        .map_err(EngineError::from)?;
    if let (Some(open), Some((review, document, revision))) = (open.as_mut(), staged) {
        advance_review(review, store, &revision);
        open.take(document);
        open.forget_comment_undo();
    }
    Ok(())
}

type Staged = (Option<Review>, Document, String);

/// What the open part's review needs before its file is replaced: the revision it goes to.
fn stage(
    store: &mut store::Store,
    open: &Open,
    work: &Path,
    side: &Side,
) -> Result<Staged, EngineError> {
    open.read_revision(&store::hash(&side.before))?;
    let document = open.document().reread(text_of(&side.after, &side.branch)?);
    let revision = store::hash(&side.after);
    let staged = (&document, revision.as_str());
    let review = open.stage_review(store, work, staged, CommentsGo::WithTheirWords)?;
    Ok((review, document, revision))
}

/// A file the move may name: a part of the tree or a document of the work, by its place in the work.
fn known_file(work: &Path, id: &str) -> Result<(), EngineError> {
    let plain = Path::new(id)
        .components()
        .all(|part| matches!(part, Component::Normal(_)));
    if plain && tree::resolve(work, id).is_some() {
        Ok(())
    } else {
        Err(EngineError::NotFound(id.to_owned()))
    }
}
