use std::path::Path;
use std::sync::Arc;

use vivarium_core::Document;

use super::{Engine, EngineEvent, State, lock};
use crate::ai::review::{self, Discussion, ReviewTarget};
use crate::comments::{Comment, Reply, Review, prose_revision};
use crate::error::EngineError;
use crate::payload::{CommentCreated, DiscussionRequest};
use crate::settings::Task;
use crate::store;

impl Engine {
    /// Starts a Claude Code run for one open comment. A missing message sends a new
    /// author's note or retries a message the store has already kept.
    ///
    /// # Errors
    /// If another run is active, the comment or branch changed, or the worker cannot start.
    pub fn discuss_comment(
        &self,
        work_id: String,
        branch_id: String,
        request: DiscussionRequest,
    ) -> Result<(), EngineError> {
        let mut server = lock(&self.server);
        // What she starts comes first: a preference run in progress steps aside and waits for it.
        server.yield_lessons();
        if self.claude.stopping() || !server.can_start_run(&work_id) {
            return Err(EngineError::Invalid(
                "a discussion cannot start on this branch".to_owned(),
            ));
        }
        let vivarium = server.vivarium.clone().ok_or(EngineError::StaleComment)?;
        let directory = vivarium.directory().clone();
        let model = self.model_for_work(Task::Review, &directory)?;
        let mut state = lock(&self.state);
        let (comment, body_revision) =
            state.begin_discussion(&directory, &work_id, &branch_id, request, &(self.now)())?;
        let audit = state.store.review_integrity(directory.clone());
        drop(state);
        let agent = self.agent_for(model, &directory);
        let journalled = directory.clone();
        self.discussion_changed(&work_id, &branch_id, comment.clone());
        let mut target = ReviewTarget {
            consistency: false,
            discussion: Some(Arc::new(
                self.discussion(directory, &work_id, &branch_id, comment),
            )),
            work_id,
            branch_id,
            body_revision,
            lenses: Vec::new(),
            selection: None,
            skip_commented: false,
            copyedit: false,
            reading: None,
            avoid: Vec::new(),
            second_reading: None,
            journal: None,
            watch: None,
        };
        target.journal = Some(self.review_journal(&target, &journalled));
        server.review = Some(review::start(
            vivarium,
            self.events.clone(),
            vec![(agent, target)],
            audit,
        )?);
        Ok(())
    }

    fn discussion(
        &self,
        directory: store::Directory,
        work_id: &str,
        branch_id: &str,
        sent: Comment,
    ) -> Discussion {
        let state = Arc::downgrade(&self.state);
        let events = self.events.clone();
        let clock = self.now.clone();
        let work_id = work_id.to_owned();
        let branch_id = branch_id.to_owned();
        Discussion::new(
            sent,
            Box::new(move |sent, answer| {
                let state = state.upgrade().ok_or(EngineError::StaleComment)?;
                let comment = lock(&state).finish_discussion(
                    &directory,
                    &branch_id,
                    sent,
                    answer,
                    &clock(),
                )?;
                let _ = events.send(EngineEvent::CommentCreated(Box::new(CommentCreated {
                    work_id,
                    branch_id,
                    comment,
                })));
                Ok(())
            }),
        )
    }

    fn discussion_changed(&self, work_id: &str, branch_id: &str, comment: Comment) {
        let _ = self
            .events
            .send(EngineEvent::CommentCreated(Box::new(CommentCreated {
                work_id: work_id.to_owned(),
                branch_id: branch_id.to_owned(),
                comment,
            })));
    }
}

impl State {
    fn begin_discussion(
        &mut self,
        directory: &store::Directory,
        work_id: &str,
        branch_id: &str,
        request: DiscussionRequest,
        at: &str,
    ) -> Result<(Comment, String), EngineError> {
        let DiscussionRequest { revision, id, text } = request;
        let _files = store::review::lock_at(directory)?;
        let open = self
            .open
            .as_ref()
            .filter(|open| {
                open.work_id == work_id && open.branch_id == branch_id && open.hash == revision
            })
            .ok_or(EngineError::StaleComment)?;
        let source = directory.read(Path::new(branch_id))?;
        if !directory.is_current() || store::hash(&source) != revision {
            return Err(EngineError::ExternalEditConflict);
        }
        let mut review = Review::read_at(directory, &open.path, &revision)?;
        review.recover(&mut self.store, directory.path(), branch_id, &revision)?;
        let body_revision = prose_revision(open.document.body());
        review
            .begin_discussion(&mut self.store, &open.document, &id, text, at)
            .map(|comment| (comment, body_revision))
    }

    fn finish_discussion(
        &mut self,
        directory: &store::Directory,
        branch_id: &str,
        sent: &Comment,
        answer: Reply,
        at: &str,
    ) -> Result<Comment, EngineError> {
        let _files = store::review::lock_at(directory)?;
        let source = String::from_utf8(directory.read(Path::new(branch_id))?)
            .map_err(std::io::Error::other)?;
        if !directory.is_current() {
            return Err(EngineError::StaleComment);
        }
        let revision = store::hash(source.as_bytes());
        let mut review = Review::read_at(directory, &directory.path().join(branch_id), &revision)?;
        review.recover(&mut self.store, directory.path(), branch_id, &revision)?;
        review.finish_discussion(
            &mut self.store,
            &Document::parse_as(source, crate::tree::is_verse(directory.path(), branch_id)),
            sent,
            answer,
            at,
        )
    }
}
