use crate::base::error::EngineError;
use crate::engine::Engine;
use crate::text::blocks::reading_minutes;
use crate::writing::comments::{self, CommentAction, CommentReceipt, Review};

impl Engine {
    /// Reads the review cards against the saved editor revision without writing review metadata.
    ///
    /// # Errors
    /// If this branch or revision is no longer current, or its review cannot be read.
    pub fn branch_comments(
        &self,
        work_id: &str,
        branch_id: &str,
        revision: &str,
    ) -> Result<Vec<comments::CommentCard>, EngineError> {
        let mut hold = self.hold(work_id)?;
        let (state, work) = hold.parts();
        let open = state.opened(work_id, branch_id).ok();
        let open = open
            .filter(|open| open.hash() == revision)
            .ok_or(EngineError::StaleComment)?;
        open.read_revision(revision)?;
        Ok(Review::read(work.path(), open.path(), revision)?.cards(open.document()))
    }

    /// Keeps a note or resolves an open review comment on the saved branch.
    ///
    /// # Errors
    /// If the branch changed, the comment is stale, or its files cannot be written.
    pub fn comment_action(
        &self,
        work_id: &str,
        branch_id: &str,
        revision: &str,
        action: CommentAction,
    ) -> Result<CommentReceipt, EngineError> {
        let mut hold = self.hold(work_id)?;
        let (state, work) = hold.parts();
        let (open, store) = state
            .editing(work_id, branch_id)
            .map_err(|_| EngineError::StaleComment)?;
        if open.hash() != revision {
            return Err(EngineError::StaleComment);
        }
        open.read_revision(revision)?;
        let mut review = Review::read(work.path(), open.path(), revision)?;
        review.recover(store, work.path(), branch_id, revision)?;
        let asked = self.card_asked(&action, &review);
        let (date, at) = (self.today(), (self.now)());
        let (blocks, recorded) =
            open.review_action(store, work.path(), &mut review, action, &date, &at)?;
        let receipt = CommentReceipt {
            revision: open.hash().to_owned(),
            reading_minutes: blocks.as_ref().map(|_| reading_minutes(open.document())),
            cards: review.cards(open.document()),
            blocks,
            recorded,
        };
        drop(hold);
        self.keep_card(asked, format!("{work_id}/{branch_id}"), &date, &review);
        Ok(receipt)
    }
}
