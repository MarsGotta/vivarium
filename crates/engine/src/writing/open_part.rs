//! The text open in the editor: a part of the work, or one of its documents that open apart from the tree.
//!
//! Its text, the hash of its bytes, the way it is read (as prose or in lines) and the file it is kept in only make sense
//! together, so they change here and nowhere else, by one way in for each thing that can happen to an open text: the author
//! writes it (`save`, `write`), the lines above it change (`change_front`), a version of it is put back (`put_back`), a comment's
//! proposal is accepted (`review_action`), Vivarium wrote its file beside the editor (`follow`, `take_in`, `rewritten`) or a sync
//! took it to another place (`moved_to`).

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use vivarium_core::{Document, Status, read_branch_header, split};

use crate::base::error::EngineError;
use crate::base::trouble_log::Heeded;
use crate::base::who::CommentAuthor;
use crate::store::{self, Action, Change, Decision, Directory, Stamp, Store};
use crate::text::blocks::{blocks_of, edit};
use crate::text::payload::{Block, BlockEdit};
use crate::tree::taken_to;
use crate::writing::comments::{
    self, AcceptedSplice, CommentAction, CommentEditState, CommentPlacement, CommentStatus,
    Pending, Review,
};
use crate::writing::payload::OutsideChange;

/// The text in the editor, the file it is kept in and the token for its bytes.
pub(crate) struct Open {
    work_id: String,
    branch_id: String,
    path: PathBuf,
    document: Arc<Document>,
    hash: String,
    publishable: bool,
    /// Whether the author unlocked this branch's approved or published text for this opening.
    unlocked: bool,
    /// The published branch's source when the author unlocked it: what her changes are told against.
    redone_from: Option<String>,
    /// The approved branch's source when the author last unlocked it: while she only puts misspelt words right it stays approved.
    approved_from: Option<String>,
    /// Whether a phone's request opened it: no editor of the desktop shows it, and another request may open another.
    pub(crate) for_phone: bool,
    /// The text before and after each comment's proposal accepted, by its hash: what the editor's own undo goes back to.
    comment_undo: BTreeMap<String, Arc<Document>>,
    comment_checkpoint: Option<String>,
    /// The bytes another program left that the editor has been told about already.
    told: Option<String>,
}

/// A text as its file holds it when it is opened.
pub(crate) struct FileText {
    pub(crate) work_id: String,
    pub(crate) branch_id: String,
    pub(crate) path: PathBuf,
    pub(crate) source: String,
    /// Whether each of its lines is a block of its own.
    pub(crate) verse: bool,
    pub(crate) publishable: bool,
}

/// What happens to the comments on a text that is written.
pub(crate) enum CommentsGo {
    /// Each where the editor has it now.
    Placed(Vec<CommentPlacement>),
    /// Each after the words it is on.
    WithTheirWords,
    /// They are left for the next reading to place.
    Unasked,
}

/// Why a change is refused when its text is not the one in the editor.
pub(crate) fn not_open() -> EngineError {
    EngineError::Invalid("the branch is not the open one".to_owned())
}

/// What it is and what it says.
impl Open {
    /// Opens a text read from its file. When it is `previous` read again, what the editor has of it goes on: the ids of its blocks,
    /// what its undo goes back to and whether the author unlocked it.
    pub(crate) fn read(file: FileText, previous: Option<&Open>) -> Self {
        let hash = store::hash(file.source.as_bytes());
        let previous = previous.filter(|open| open.path == file.path);
        // A watcher reload of bytes the editor already has must keep the block ids from its saves, while they are read the same way.
        let same =
            previous.filter(|open| open.hash == hash && open.document.is_verse() == file.verse);
        let document = same.map_or_else(
            || Arc::new(Document::parse_as(file.source, file.verse)),
            |open| open.document.clone(),
        );
        let unlocked = previous.filter(|open| open.unlocked);
        Self {
            work_id: file.work_id,
            branch_id: file.branch_id,
            path: file.path,
            document,
            hash,
            publishable: file.publishable,
            unlocked: unlocked.is_some(),
            redone_from: unlocked.and_then(|open| open.redone_from.clone()),
            approved_from: previous.and_then(|open| open.approved_from.clone()),
            for_phone: false,
            comment_undo: same.map_or_else(BTreeMap::new, |open| open.comment_undo.clone()),
            comment_checkpoint: same.and_then(|open| open.comment_checkpoint.clone()),
            told: None,
        }
    }

    /// Whether it is the branch `branch_id` of the work `work_id`.
    pub(crate) fn is(&self, work_id: &str, branch_id: &str) -> bool {
        self.work_id == work_id && self.branch_id == branch_id
    }

    pub(crate) fn work_id(&self) -> &str {
        &self.work_id
    }

    pub(crate) fn branch_id(&self) -> &str {
        &self.branch_id
    }

    pub(crate) fn path(&self) -> &Path {
        &self.path
    }

    pub(crate) fn document(&self) -> &Arc<Document> {
        &self.document
    }

    /// The hash of the text's bytes: the revision the editor holds.
    pub(crate) fn hash(&self) -> &str {
        &self.hash
    }

    /// Which branch of the work it is and its revision: what a change of the tree must find in its file.
    pub(crate) fn base_in(&self, work_id: &str) -> Option<(&str, &str)> {
        (self.work_id == work_id).then_some((&self.branch_id, &self.hash))
    }

    pub(crate) fn publishable(&self) -> bool {
        self.publishable
    }

    /// Where the editor's undo stands among the proposals accepted.
    pub(crate) fn comment_checkpoint(&self) -> Option<&str> {
        self.comment_checkpoint.as_deref()
    }

    /// The state its file records.
    pub(crate) fn status(&self) -> Option<Status> {
        read_branch_header(split(self.document.source()).front).and_then(|info| info.status)
    }
}

/// The lock of what the author gave for good, and what she changes once she unlocked it.
impl Open {
    pub(crate) fn unlocked(&self) -> bool {
        self.unlocked
    }

    /// Whether the saved text is locked: approved, scheduled or published, and not unlocked.
    pub(crate) fn locked(&self) -> bool {
        !self.unlocked && self.status().is_some_and(Status::is_locked)
    }

    /// The published text when the author unlocked it, while it stays unlocked.
    pub(crate) fn redone_from(&self) -> Option<&str> {
        self.redone_from.as_deref()
    }

    /// The approved text when the author last unlocked it.
    pub(crate) fn approved_from(&self) -> Option<&str> {
        self.approved_from.as_deref()
    }

    /// Lets the author change the text she gave for good, which is kept to tell what she changes.
    pub(crate) fn unlock(&mut self, was: Status) {
        self.unlocked = true;
        let source = Some(self.document.source().to_owned());
        if was == Status::Stable {
            self.redone_from = source;
        } else {
            self.approved_from = source;
        }
    }

    /// Approved again after it changed: its text is locked like that of any approved part.
    pub(crate) fn approved_again(&mut self) {
        self.unlocked = false;
    }
}

/// What its file holds against what the editor has.
impl Open {
    pub(crate) fn read_revision(&self, revision: &str) -> Result<Vec<u8>, EngineError> {
        let bytes = fs::read(&self.path).map_err(|_| EngineError::ExternalEditConflict)?;
        if store::hash(&bytes) != revision {
            return Err(EngineError::ExternalEditConflict);
        }
        Ok(bytes)
    }

    /// Refuses a change made over `base` when the text held here, or its file, is another one.
    pub(crate) fn stands_at(&self, base: &str) -> Result<Vec<u8>, EngineError> {
        if self.hash != base {
            return Err(EngineError::ExternalEditConflict);
        }
        self.read_revision(base)
    }

    /// A change to its file that Vivarium did not write and has not told about yet.
    ///
    /// Its bytes are compared at every look: a program can leave other bytes with the size and the
    /// modification time the file had, so neither tells whether it changed.
    pub(crate) fn outside_change(&mut self) -> Option<OutsideChange> {
        let stamp = Stamp::of(&self.path).ok()?;
        let now = store::hash(&fs::read(&self.path).ok()?);
        if now == self.hash || self.told.as_deref() == Some(now.as_str()) {
            return None;
        }
        Some(self.told_of(now, stamp))
    }

    /// Has a change that was told be told again: a test asks for it, whether it or the engine's watcher looked first.
    #[cfg(test)]
    pub(crate) fn tell_again(&mut self) {
        self.told = None;
    }

    /// The notice for the editor of the bytes whose hash is `now`, which are not told about again.
    pub(crate) fn told_of(&mut self, now: String, stamp: Stamp) -> OutsideChange {
        self.told = Some(now);
        OutsideChange {
            work_id: self.work_id.clone(),
            branch_id: self.branch_id.clone(),
            modified_at: stamp.seconds(),
        }
    }
}

/// The ways its text and its file change.
impl Open {
    /// Holds `document`, which is what its file has now.
    pub(crate) fn take(&mut self, document: Document) {
        self.hash = store::hash(document.source().as_bytes());
        self.document = Arc::new(document);
        self.told = None;
    }

    /// Holds a text that Vivarium has just written in its file from another place, keeping the ids the editor has.
    pub(crate) fn rewritten(&mut self, source: String) {
        if source == self.document.source() {
            return;
        }
        let draft = self.status() == Some(Status::Draft);
        self.take(self.document.resplice(source));
        if draft && self.status().is_some_and(Status::is_locked) {
            self.approved_again();
        }
    }

    /// Takes in what its file holds when Vivarium wrote it beside the editor, so that the next save is not taken for a change
    /// over somebody else's. Bytes that the store did not write are another program's, and stay to be told.
    pub(crate) fn take_in(&mut self, store: &Store) {
        let read = fs::read(&self.path).ok();
        let written = read.filter(|bytes| store.wrote_these(&self.path, bytes));
        if let Some(source) = written.and_then(|bytes| String::from_utf8(bytes).ok()) {
            self.rewritten(source);
        }
    }

    /// Goes along with `changes`, which Vivarium has just written in `work`: the text is where its file is now, with what it says
    /// there. False when its file is gone.
    pub(crate) fn follow(&mut self, work: &Directory, changes: &[Change]) -> bool {
        let own = |change: &&Change| work.path().join(&change.path) == self.path;
        let Some(own) = changes.iter().find(own) else {
            return true;
        };
        let now = match own.after {
            Some(_) => Some(own),
            None => taken_to(changes, &self.branch_id),
        };
        let Some(now) = now else {
            return false;
        };
        // What another program had left there stays hers to answer for: it is told as any change from outside.
        let was = own.before.as_deref().map(store::hash);
        let as_she_has_it = was.as_ref() == Some(&self.hash);
        if let Some(place) = now.path.to_str() {
            self.path = work.path().join(place);
            place.clone_into(&mut self.branch_id);
        }
        if as_she_has_it && let Some(Ok(source)) = now.after.clone().map(String::from_utf8) {
            self.rewritten(source);
        }
        true
    }

    /// Holds the text of an earlier version, which its file has now. What the editor could undo before it is not of this text.
    pub(crate) fn put_back(&mut self, document: Document, publishable: bool) {
        self.take(document);
        self.publishable = publishable;
        self.forget_comment_undo();
    }

    /// Another text took the place of the one the editor's undo goes back from.
    pub(crate) fn forget_comment_undo(&mut self) {
        self.comment_undo.clear();
        self.comment_checkpoint = None;
    }

    pub(crate) fn set_comment_checkpoint(&mut self, checkpoint: Option<String>) {
        self.comment_checkpoint = checkpoint;
    }

    /// Its file is at another place: what the author writes next goes there.
    pub(crate) fn moved_to(&mut self, work: &Path, work_id: &str, branch_id: &str) {
        self.path = work.join(branch_id);
        work_id.clone_into(&mut self.work_id);
        branch_id.clone_into(&mut self.branch_id);
    }

    /// Writes the lines above the text as `change` makes them of its source, only over the bytes of `base`. The text stays as it
    /// is, with the ids the editor has.
    pub(crate) fn change_front(
        &mut self,
        store: &mut Store,
        base: &str,
        change: impl FnOnce(&str) -> Option<String>,
    ) -> Result<(), EngineError> {
        self.stands_at(base)?;
        let marked = change(self.document.source()).ok_or_else(|| {
            EngineError::Invalid("the branch front matter cannot be edited".to_owned())
        })?;
        if marked != self.document.source() {
            let document = self.document.resplice(marked);
            self.write_from(store, document.source(), base)?;
            self.take(document);
        }
        Ok(())
    }

    /// Writes `document` over the bytes of `base`, with the comments on it, and holds it. Nothing is written when the file holds
    /// anything else, or when the text is locked and changes.
    pub(crate) fn write(
        &mut self,
        store: &mut Store,
        work: &Path,
        document: Document,
        base: &str,
        comments: CommentsGo,
    ) -> Result<(), EngineError> {
        let target = store::hash(document.source().as_bytes());
        let review = self.stage_review(store, work, (&document, &target), comments)?;
        if target != base {
            self.write_prose_from(store, document.source(), base)?;
        }
        advance_review(review, store, &target);
        self.take(document);
        Ok(())
    }

    /// Writes what the editor holds: its `edits` over the text of `base`, and where it has the comments when it says so.
    pub(crate) fn save(
        &mut self,
        store: &mut Store,
        work: &Path,
        edits: Vec<BlockEdit>,
        base: &str,
        review: Option<CommentEditState>,
    ) -> Result<(), EngineError> {
        self.read_revision(base)?;
        let (comments, checkpoint) = self.comments_said(review);
        let document = self.compose(edits, checkpoint.as_deref())?;
        self.write(store, work, document, base, comments)?;
        self.comment_checkpoint = checkpoint;
        Ok(())
    }

    /// Where the editor has the comments, and where its undo stands among the proposals accepted.
    pub(crate) fn comments_said(
        &self,
        review: Option<CommentEditState>,
    ) -> (CommentsGo, Option<String>) {
        review.map_or_else(
            || (CommentsGo::Unasked, self.comment_checkpoint.clone()),
            |review| (CommentsGo::Placed(review.placements), review.checkpoint),
        )
    }

    pub(crate) fn compose(
        &self,
        edits: Vec<BlockEdit>,
        checkpoint: Option<&str>,
    ) -> Result<Document, EngineError> {
        let Some(previous) = checkpoint
            .filter(|&saved| self.comment_checkpoint.as_deref() != Some(saved))
            .and_then(|saved| self.comment_undo.get(saved))
        else {
            return compose_edits(&self.document, edits);
        };
        // History only changes the editor's body. Keep any later publication metadata.
        let current = split(self.document.source());
        let body = split(previous.source()).body;
        let previous = previous.resplice(format!("{}{}{body}", current.bom, current.front));
        if editor_edits(&previous) == edits {
            return Ok(previous);
        }
        compose_edits(&previous, edits)
    }

    /// What a save writes of the author's text: all of it when she chose it over another program's and that one is the text open here,
    /// for the file was read again while she typed.
    pub(crate) fn hers(
        &self,
        edits: Vec<BlockEdit>,
        base: &str,
        keep_mine: bool,
    ) -> Vec<BlockEdit> {
        if keep_mine && self.hash == base {
            self.whole(edits)
        } else {
            edits
        }
    }

    /// The author's text whole, whichever it came from. Her blocks may be those of the text before this one: when they do not fit here,
    /// each is written as a new one and nothing of this text stays.
    pub(crate) fn whole(&self, edits: Vec<BlockEdit>) -> Vec<BlockEdit> {
        let checkpoint = self.comment_checkpoint.as_deref();
        if self.compose(edits.clone(), checkpoint).is_ok() {
            return edits;
        }
        let gone = self
            .document
            .blocks()
            .iter()
            .map(|block| BlockEdit::Removed {
                id: block.id.clone(),
            });
        let hers = edits.into_iter().filter_map(|edit| match edit {
            BlockEdit::Removed { .. } => None,
            BlockEdit::Fixed { id, text } => Some(BlockEdit::NewFixed { id, text }),
            edit => Some(edit),
        });
        gone.chain(hers).collect()
    }

    /// Writes a change to the prose: refused while the text is locked, so the author's approved or
    /// published words change only after she unlocks them. Nothing is written then.
    fn write_prose_from(
        &self,
        store: &mut Store,
        source: &str,
        base: &str,
    ) -> Result<(), EngineError> {
        if self.locked() && split(source).body != split(self.document.source()).body {
            return Err(EngineError::Locked);
        }
        self.write_from(store, source, base)
    }

    pub(crate) fn write_from(
        &self,
        store: &mut Store,
        source: &str,
        base: &str,
    ) -> Result<(), EngineError> {
        store
            .write(&self.path, source.as_bytes(), base)
            .map_err(EngineError::from)
    }
}

/// The comments on it.
impl Open {
    pub(crate) fn review_cards(
        &self,
        store: &mut Store,
        work: &Path,
    ) -> Result<Vec<comments::CommentCard>, EngineError> {
        let mut review = Review::read(work, &self.path, &self.hash)?;
        review
            .recover(store, work, &self.branch_id, &self.hash)
            .noted("review", "not-recovered");
        review.track_open(store, &self.document)?;
        Ok(review.cards(&self.document))
    }

    /// Prepares the comments for the text `composed`, whose hash is `target`, before its file is written.
    pub(crate) fn stage_review(
        &self,
        store: &mut Store,
        work: &Path,
        (composed, target): (&Document, &str),
        comments: CommentsGo,
    ) -> Result<Option<Review>, EngineError> {
        if matches!(comments, CommentsGo::Unasked) {
            return Ok(None);
        }
        let Ok(mut review) = Review::read(work, &self.path, &self.hash) else {
            return Ok(None);
        };
        // A log that cannot be repaired yet must never stop the author from saving prose.
        review
            .recover(store, work, &self.branch_id, &self.hash)
            .noted("review", "not-recovered");
        match comments {
            CommentsGo::Placed(places) => review.stage_edits(store, composed, target, places)?,
            _ => review.stage_revision(store, composed, target)?,
        }
        Ok(Some(review))
    }

    /// Finishes a decision that waits before the text is replaced. A decision the journal holds as
    /// applied is recorded later if its log cannot be written now: only one whose proof would be lost
    /// keeps the text from being replaced.
    pub(crate) fn recover_review(&self, store: &mut Store, work: &Path) -> Result<(), EngineError> {
        if let Ok(mut review) = Review::read(work, &self.path, &self.hash) {
            let recovered = review.recover(store, work, &self.branch_id, &self.hash);
            if recovered.is_err() && review.unsettled() {
                return recovered;
            }
        }
        Ok(())
    }

    /// A note, or the removal of a comment: the comments change and the prose does not.
    fn edit_records(
        &self,
        store: &mut Store,
        work: &Path,
        review: &mut Review,
        action: CommentAction,
        (date, at): (&str, &str),
    ) -> Result<(), EngineError> {
        match action {
            CommentAction::Note { id, ranges, text } => {
                review.note(store, &self.document, id, ranges, text, at)
            }
            CommentAction::Delete { id } => self.delete_comment(store, work, review, &id, date),
            _ => Ok(()),
        }
    }

    /// Removes a comment's record and logs it. The prose is never touched.
    fn delete_comment(
        &self,
        store: &mut Store,
        work: &Path,
        review: &mut Review,
        id: &str,
        date: &str,
    ) -> Result<(), EngineError> {
        let quote = review.delete(store, id)?;
        // The removal matters more than its log line, as a copy does.
        store
            .append_decision(
                work,
                &Decision {
                    date,
                    branch: &self.branch_id,
                    action: Action::DeleteComment {
                        comment_id: id,
                        quote: &quote,
                        decided_by: CommentAuthor::Author,
                    },
                },
            )
            .noted("decisions", "not-written");
        Ok(())
    }

    pub(crate) fn review_action(
        &mut self,
        store: &mut Store,
        work: &Path,
        review: &mut Review,
        action: CommentAction,
        date: &str,
        at: &str,
    ) -> Result<(Option<Vec<Block>>, bool), EngineError> {
        let (updated, next, proposed) = match action {
            CommentAction::Note { .. } | CommentAction::Delete { .. } => {
                self.edit_records(store, work, review, action, (date, at))?;
                return Ok((None, true));
            }
            CommentAction::Resolve { .. } | CommentAction::Reject { .. } => {
                (review.plan_close(&action)?, None, None)
            }
            CommentAction::Accept {
                id,
                ranges,
                quote,
                proposal,
                replacement,
            } => {
                let text = replacement.as_deref().unwrap_or(&proposal);
                let next =
                    review.plan_accept(&self.document, &id, ranges, &quote, &proposal, text)?;
                let mut updated = review.decide(&id, CommentStatus::Accepted, None)?;
                let proposed = replacement.filter(|text| text != &proposal).map(|text| {
                    updated.proposal = Some(text);
                    proposal
                });
                (updated, Some(next), proposed)
            }
        };
        self.write_review_decision(store, work, review, updated, (next, proposed), date)
    }

    fn write_review_decision(
        &mut self,
        store: &mut Store,
        work: &Path,
        review: &mut Review,
        updated: comments::Comment,
        (next, proposed): (Option<AcceptedSplice>, Option<String>),
        date: &str,
    ) -> Result<(Option<Vec<Block>>, bool), EngineError> {
        let target = next.as_ref().map_or_else(
            || self.hash.clone(),
            |splice| store::hash(splice.document.source().as_bytes()),
        );
        if let Some(splice) = &next
            && self.hash != target
        {
            review.stage_splice(store, &self.document, splice, &target, &updated.id)?;
        }
        let mut pending = Pending::new(target.clone(), date, updated, proposed);
        review.prepare(store, &pending)?;
        let changed = self.hash != target;
        let blocks = self.write_review_prose(store, review, next, target)?;
        if changed {
            review
                .mark_applied(store, &mut pending)
                .noted("review", "applied-not-marked");
            review
                .advance(store, &self.hash)
                .noted("review", "not-advanced");
        }
        let recorded = review.finish(store, work, &self.branch_id, pending).is_ok();
        Ok((blocks, recorded))
    }

    fn write_review_prose(
        &mut self,
        store: &mut Store,
        review: &mut Review,
        next: Option<AcceptedSplice>,
        target: String,
    ) -> Result<Option<Vec<Block>>, EngineError> {
        let Some(splice) = next else { return Ok(None) };
        if self.hash != target {
            if let Err(error) = self.write_prose_from(store, splice.document.source(), &self.hash) {
                review.cancel(store).noted("review", "not-cancelled");
                review
                    .advance(store, &self.hash)
                    .noted("review", "not-advanced");
                return Err(error);
            }
            self.comment_undo
                .insert(self.hash.clone(), self.document.clone());
            self.take(splice.document);
            self.comment_undo
                .insert(target.clone(), self.document.clone());
            self.comment_checkpoint = Some(target);
        }
        Ok(Some(blocks_of(&self.document)))
    }
}

pub(crate) fn advance_review(review: Option<Review>, store: &mut Store, target: &str) {
    if let Some(mut review) = review {
        review
            .advance(store, target)
            .noted("review", "not-advanced");
    }
}

fn compose_edits(document: &Document, edits: Vec<BlockEdit>) -> Result<Document, EngineError> {
    Ok(document.compose(&edits.into_iter().map(edit).collect::<Vec<_>>())?)
}

/// The edits of an editor that shows `document` and changed nothing.
pub(crate) fn editor_edits(document: &Document) -> Vec<BlockEdit> {
    blocks_of(document)
        .into_iter()
        .map(Block::unchanged_edit)
        .collect()
}
