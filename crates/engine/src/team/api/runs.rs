use vivarium_core::Document;

use crate::base::assistants::Model;
use crate::base::error::EngineError;
use crate::engine::Engine;
use crate::kit::ReviewCriterion;
use crate::library::api::settings::run_model;
use crate::team::api::room::Lane;
use crate::team::assistants::{self, Task};
use crate::team::event::TeamEvent;
use crate::team::payload::{ReviewProgress, ReviewSelection, ReviewStage};
use crate::team::review::{self, select_review_lenses};
use crate::team::tools;
use crate::writing::api::part::shape_target;
use crate::writing::comments;
use crate::writing::open_part::Open;

/// What starts a run of the review runner: the lenses, and what makes it a consistency check, a
/// copy-editing pass, a carried-on review or a review of a selection.
#[derive(Default)]
pub(crate) struct RunRequest {
    pub(crate) lenses: Vec<String>,
    pub(crate) selection: Option<ReviewSelection>,
    pub(crate) revision: Option<String>,
    pub(crate) model: Option<Model>,
    /// It carries on from a run that stopped.
    pub(crate) resumed: bool,
    pub(crate) kind: RunKind,
    pub(crate) reading: Option<String>,
    pub(crate) second_reading: Option<review::SecondReading>,
    pub(crate) watch: Option<review::RunWatch>,
}

/// What a run of the review runner is, which decides its prompt and the task whose model does it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum RunKind {
    #[default]
    Review,
    /// The part against the rest of the work.
    Consistency,
    /// Fine punctuation and style.
    Copyedit,
}

impl RunKind {
    /// The task it belongs to in Settings: the copy-editing pass is a review.
    const fn task(self) -> Task {
        match self {
            Self::Consistency => Task::Consistency,
            Self::Review | Self::Copyedit => Task::Review,
        }
    }
}

impl Engine {
    /// Stops and reaps the current review process, if any.
    pub fn cancel_review(&self) {
        self.stop_run(|server| server.runs.of(&Lane::Review));
    }

    pub(crate) fn start_agent(
        &self,
        work_id: String,
        branch_id: String,
        requests: Vec<RunRequest>,
    ) -> Result<(), EngineError> {
        let mut server = self.room_for_a_run()?;
        let mut state = self.state();
        let models = requests
            .iter()
            .map(|request| run_model(&state, &server, request.kind.task(), request.model))
            .collect::<Result<Vec<_>, _>>()?;
        let open = state
            .opened(&work_id, &branch_id)
            .map_err(|_| EngineError::NotFound(branch_id.clone()))?;
        if server.work_id.as_deref() != Some(&*work_id) {
            return Err(EngineError::NotFound(work_id));
        }
        check_asked(&requests, open.hash())?;
        let Some(vivarium) = server.vivarium.clone() else {
            // What follows a second reading that could not start takes the state for itself.
            drop(state);
            self.review_unavailable(work_id, branch_id, &requests);
            return Ok(());
        };
        let runs = models.into_iter().zip(requests);
        let runs = runs
            .map(|(model, request)| self.one_run(open, &vivarium, (model, request)))
            .collect::<Result<Vec<_>, _>>()?;
        let audit = state.store.review_integrity(vivarium.directory().clone());
        drop(state);
        let review = review::start(vivarium, self.team_tells(), runs, audit)?;
        server.runs.keep(Lane::Review, review);
        Ok(())
    }

    /// Who makes one run, and what it reads and how.
    fn one_run(
        &self,
        open: &Open,
        vivarium: &tools::Vivarium,
        (model, request): (Model, RunRequest),
    ) -> Result<(assistants::Assistant, review::ReviewTarget), EngineError> {
        // With another model the second reading would not be the pair of eyes she was told of.
        let by_name = request.second_reading.is_some();
        let assistant = self
            .assistant_for(model, vivarium.directory())
            .by_name(by_name);
        Ok((assistant, self.run_target(open, vivarium, request)?))
    }

    /// What one run reads and how, on the open part as it is now.
    fn run_target(
        &self,
        open: &Open,
        vivarium: &tools::Vivarium,
        request: RunRequest,
    ) -> Result<review::ReviewTarget, EngineError> {
        let resumed = request.resumed;
        let chosen = select_review_lenses(vivarium.directory().path(), &request.lenses)?;
        let whole = request.selection.is_none();
        let (work, branch) = (open.work_id().to_owned(), open.branch_id().to_owned());
        let mut target = open.review_target(work, branch, chosen, request.selection)?;
        shape_target(&mut target, (request.kind, resumed), open.document());
        target.reading = request.reading;
        target.second_reading = request.second_reading;
        target.watch = request.watch;
        target.journal = Some(self.run_journal(&target, vivarium, open.document(), whole));
        Ok(target)
    }

    /// Tells the window a review cannot reach Vivarium's tools, so that the author can retry.
    fn review_unavailable(&self, work_id: String, branch_id: String, requests: &[RunRequest]) {
        let Some(request) = requests.first() else {
            return;
        };
        if let Some(reading) = &request.second_reading {
            (reading.done)(review::ReadingEnd {
                stage: ReviewStage::McpUnavailable,
                found: Vec::new(),
                reset_at: None,
            });
        }
        let progress = ReviewProgress {
            work_id,
            branch_id,
            stage: ReviewStage::McpUnavailable,
            comment_id: None,
            lens: request.lenses.first().cloned(),
            comments_by_lens: Vec::new(),
            reading: request.reading.clone(),
            provider: None,
            fallback: false,
            second_reading: request.second_reading.is_some(),
            same_model_reason: None,
            reset_at: None,
        };
        if let Some(watch) = &request.watch {
            watch(&progress);
        }
        self.tell(TeamEvent::ReviewProgress(progress));
    }

    /// What writes a run's entry in the journal when it ends and, for a reading of a whole part, in the
    /// part's history.
    fn run_journal(
        &self,
        target: &review::ReviewTarget,
        vivarium: &tools::Vivarium,
        document: &Document,
        whole: bool,
    ) -> review::RunJournal {
        let journal = self.review_journal(target, vivarium.directory());
        match target.reading.clone().filter(|_| whole) {
            Some(reading) => self.reading_note(
                (vivarium.directory(), &target.branch_id),
                reading,
                review::marks_of(document),
                journal,
            ),
            None => journal,
        }
    }
}

/// Each request says what to look for, on the text that is open.
fn check_asked(requests: &[RunRequest], open: &str) -> Result<(), EngineError> {
    let mut bases = requests.iter().filter_map(|one| one.revision.as_deref());
    let refused = if requests.is_empty() || requests.iter().any(|one| one.lenses.is_empty()) {
        "nothing was asked for"
    } else if bases.any(|base| base != open) {
        "the checked revision is no longer open"
    } else {
        return Ok(());
    };
    Err(EngineError::Invalid(refused.to_owned()))
}

impl Open {
    fn review_target(
        &self,
        work_id: String,
        branch_id: String,
        lenses: Vec<ReviewCriterion>,
        selection: Option<ReviewSelection>,
    ) -> Result<review::ReviewTarget, EngineError> {
        let selection = selection
            .map(|selection| {
                self.selected(&selection).ok_or_else(|| {
                    EngineError::Invalid("the selected passage is no longer available".to_owned())
                })
            })
            .transpose()?;
        Ok(review::ReviewTarget {
            work_id,
            branch_id,
            lenses,
            selection,
            consistency: false,
            copyedit: false,
            reading: None,
            avoid: Vec::new(),
            discussion: None,
            skip_commented: false,
            second_reading: None,
            journal: None,
            watch: None,
        })
    }

    /// The passage the author chose, as the run and the comments it leaves find it: they read the saved file, whose paragraphs do not
    /// carry the editor's names.
    fn selected(&self, selection: &ReviewSelection) -> Option<review::Selected> {
        let spans = selection
            .ranges
            .iter()
            .cloned()
            .map(vivarium_core::CommentSpan::from)
            .collect::<Vec<_>>();
        let prose = vivarium_core::CommentProse::new(self.document());
        let range = prose
            .range(&spans)
            .filter(|_| selection.revision == self.hash())?;
        Some(review::Selected {
            place: comments::Place::of(&prose, range, self.document().body())?,
            ranges: prose
                .reopened(&spans)?
                .into_iter()
                .map(comments::CommentRange::from)
                .collect(),
        })
    }
}
