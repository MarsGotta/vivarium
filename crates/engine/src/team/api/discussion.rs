use std::path::Path;
use std::sync::Arc;

use vivarium_core::Document;

use crate::base::error::EngineError;
use crate::engine::{Engine, State, lock_state};
use crate::store;
use crate::team::api::room::Lane;
use crate::team::assistants::Task;
use crate::team::event::TeamEvent;
use crate::team::payload::DiscussionRequest;
use crate::team::review::{self, Discussion, ReviewTarget};
use crate::tree;
use crate::writing::comments::{Comment, Reply, Review};
use crate::writing::payload::CommentCreated;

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
        let mut server = self.room_for_a_run()?;
        let vivarium = server.tools(&work_id)?.clone();
        let directory = vivarium.directory().clone();
        let model = self.model_for_work(Task::Review, &directory)?;
        let mut state = self.state();
        let comment =
            state.begin_discussion(&directory, &work_id, &branch_id, request, &(self.now)())?;
        let audit = state.store.review_integrity(directory.clone());
        drop(state);
        let assistant = self.assistant_for(model, &directory);
        let journalled = directory.clone();
        self.discussion_changed(&work_id, &branch_id, comment.clone());
        let mut target = ReviewTarget {
            consistency: false,
            discussion: Some(Arc::new(
                self.discussion(directory, &work_id, &branch_id, comment),
            )),
            work_id,
            branch_id,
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
        server.runs.keep(
            Lane::Review,
            review::start(
                vivarium,
                self.team_tells(),
                vec![(assistant, target)],
                audit,
            )?,
        );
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
                let comment = lock_state(&state).finish_discussion(
                    &directory,
                    &branch_id,
                    sent,
                    answer,
                    &clock(),
                )?;
                let _ = events.send(
                    TeamEvent::CommentCreated(Box::new(CommentCreated {
                        work_id,
                        branch_id,
                        comment,
                    }))
                    .into(),
                );
                Ok(())
            }),
        )
    }

    fn discussion_changed(&self, work_id: &str, branch_id: &str, comment: Comment) {
        self.tell(TeamEvent::CommentCreated(Box::new(CommentCreated {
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
    ) -> Result<Comment, EngineError> {
        let DiscussionRequest { revision, id, text } = request;
        let _files = store::review::lock_at(directory)?;
        let (open, store) = self
            .editing(work_id, branch_id)
            .map_err(|_| EngineError::StaleComment)?;
        if open.hash() != revision {
            return Err(EngineError::StaleComment);
        }
        let source = directory.read(Path::new(branch_id))?;
        if !directory.is_current() || store::hash(&source) != revision {
            return Err(EngineError::ExternalEditConflict);
        }
        let mut review = Review::read_at(directory, open.path(), &revision)?;
        review.recover(store, directory.path(), branch_id, &revision)?;
        review.begin_discussion(store, open.document(), &id, text, at)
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
            &Document::parse_as(source, tree::is_verse(directory.path(), branch_id)),
            sent,
            answer,
            at,
        )
    }
}
