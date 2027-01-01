//! Draft requests, version history and the explicit insertion into a saved branch.

mod run;

use vivarium_core::Document;

use crate::base::assistants::Model;
use crate::base::error::EngineError;
use crate::base::locks::lock;
use crate::base::random;
use crate::engine::{Engine, State};
use crate::store::review::Sidecar;
use crate::store::{self, Directory, Moment};
use crate::team::api::room::Lane;
use crate::team::api::service::WorkServer;
use crate::team::chat::{self, ChatStage};
use crate::team::drafts::{self, DraftAction, DraftState, Entry, History, Pending};
use crate::team::runs::MonitoredRun;
use crate::tree;
use crate::writing::comments::CommentRange;
use crate::writing::open_part::{CommentsGo, Open};

/// The model that wrote the draft the author last accepted into `branch`, when an AI did: a draft kept
/// before the author could choose a model was Claude's.
pub(crate) fn accepted_writer(work: &Directory, branch: &str) -> Option<Model> {
    accepted(work, branch).map(|entry| entry.model.unwrap_or(Model::Claude))
}

/// The paragraphs of the draft the author last accepted into `branch`, where the part holds them one after another; none when it
/// does not hold them like that any more.
pub(crate) fn accepted_passage(
    work: &Directory,
    branch: &str,
    document: &Document,
) -> Option<Vec<CommentRange>> {
    let accepted: Vec<String> = accepted(work, branch)?
        .paragraphs
        .iter()
        .filter(|runs| !runs.is_empty())
        .map(|runs| drafts::joined(runs))
        .collect();
    if accepted.is_empty() {
        return None;
    }
    let texts: Vec<String> = document
        .blocks()
        .iter()
        .map(|block| {
            let runs = document.runs_of(block);
            runs.iter().map(|run| run.text.as_str()).collect()
        })
        .collect();
    let at = texts
        .windows(accepted.len())
        .position(|run| run == accepted.as_slice())?;
    let blocks = document.blocks().iter().zip(&texts);
    blocks
        .skip(at)
        .take(accepted.len())
        .map(|(block, text)| {
            Some(CommentRange {
                block_id: block.id.clone(),
                start: 0,
                end: u32::try_from(text.encode_utf16().count()).ok()?,
            })
        })
        .collect()
}

/// The draft the author last accepted into `branch`: the decision log names it and the draft history holds it.
fn accepted(work: &Directory, branch: &str) -> Option<Entry> {
    let draft = tree::decision_journal(work)
        .lines()
        .rev()
        .filter_map(|line| serde_json::from_str::<serde_json::Value>(line).ok())
        .find(|entry| entry["kind"] == "acceptDraft" && entry["branch"] == branch)?["draftId"]
        .as_str()?
        .to_owned();
    let (_, history) = History::load(work, branch).ok()?;
    history.entry(&draft).ok().cloned()
}

impl Engine {
    /// Reads the open branch's draft history and current generation state.
    ///
    /// # Errors
    /// If this branch is no longer open or its draft file cannot be read.
    pub fn draft_state(&self, work_id: &str, branch: &str) -> Result<DraftState, EngineError> {
        let server = lock(&self.server);
        let work = server.tools(work_id)?.directory();
        let mut state = self.state();
        let _files = store::review::lock_at(work)?;
        let (open, store) = active(&mut state, work_id, branch)?;
        let (mut file, mut history) = History::load(work, branch)?;
        history.recover(&mut file, store, work, open)?;
        let stage = writing_of(&server, work, branch)
            .is_some_and(MonitoredRun::active)
            .then_some(ChatStage::Thinking);
        Ok(history.view(Some(open), stage))
    }

    /// Carries out an action on the branch's draft and returns its updated history.
    ///
    /// # Errors
    /// If the branch or proposal changed, a run is active, or the store cannot write.
    pub fn draft_action(
        &self,
        work_id: &str,
        branch: &str,
        action: DraftAction,
    ) -> Result<DraftState, EngineError> {
        match action {
            DraftAction::Request { .. } | DraftAction::Again { .. } => {
                self.start_draft(work_id, branch, action)
            }
            DraftAction::Stop => {
                let work = lock(&self.server).tools(work_id)?.directory().clone();
                self.stop_run(|server| writing_of(server, &work, branch));
                match self.draft_state(work_id, branch) {
                    Err(EngineError::NotFound(_)) => Ok(DraftState::default()),
                    result => result,
                }
            }
            other => self.change_draft(work_id, branch, other),
        }
    }

    fn change_draft(
        &self,
        work_id: &str,
        branch: &str,
        action: DraftAction,
    ) -> Result<DraftState, EngineError> {
        let path = self.work(work_id)?;
        let work = Directory::open(&path)?;
        let mut state = self.state();
        let _files = store::review::lock_at(&work)?;
        let (open, writer) = active(&mut state, work_id, branch)?;
        let (mut file, mut history) = History::load(&work, branch)?;
        history.recover(&mut file, writer, &work, open)?;
        let change = Change {
            file: &mut file,
            writer,
            work: &work,
            history: &mut history,
        };
        let accepted = change.apply(open, action, &(self.now)())?;
        let view = history.view(Some(open), None);
        drop(_files);
        drop(state);
        if accepted {
            self.version(Moment::Now);
            self.refresh_mentions(&path, work_id);
        }
        Ok(view)
    }
}

/// The run of the draft about the part now at `branch`: it is kept under the place the part had when she asked for it.
fn writing_of<'a>(
    server: &'a WorkServer,
    work: &Directory,
    branch: &str,
) -> Option<&'a MonitoredRun> {
    let moves = chat::moves(work);
    std::iter::once(branch)
        .chain(moves.past(branch))
        .find_map(|place| server.runs.of(&Lane::Draft(place.to_owned())))
}

fn active<'a>(
    state: &'a mut State,
    work: &str,
    branch: &str,
) -> Result<(&'a mut Open, &'a mut store::Store), EngineError> {
    state
        .editing(work, branch)
        .map_err(|_| EngineError::NotFound(branch.to_owned()))
}

struct Change<'a> {
    file: &'a mut Sidecar,
    writer: &'a mut store::Store,
    work: &'a Directory,
    history: &'a mut History,
}

impl Change<'_> {
    fn apply(
        mut self,
        open: &mut Open,
        action: DraftAction,
        date: &str,
    ) -> Result<bool, EngineError> {
        match action {
            DraftAction::Edit { id, paragraphs } => {
                let entry = self.history.active_mut(&id)?;
                entry.paragraphs = paragraphs;
            }
            DraftAction::Discard { id } => self.discard(open, id, date)?,
            DraftAction::Restore { id } => {
                self.history.entry_mut(&id)?.discarded = false;
                self.history.active = Some(id);
            }
            DraftAction::Accept { id } => return self.accept(open, &id, date),
            _ => return Err(EngineError::Invalid("invalid draft decision".to_owned())),
        }
        self.file.save(self.writer, self.history)?;
        self.history
            .recover(self.file, self.writer, self.work, open)?;
        Ok(false)
    }

    fn discard(&mut self, open: &Open, id: String, date: &str) -> Result<(), EngineError> {
        self.history.active_mut(&id)?.discarded = true;
        self.history.active = None;
        self.history.pending = Some(Pending {
            id: random::uuid()?,
            version: id,
            before: open.hash().to_owned(),
            after: open.hash().to_owned(),
            date: date.to_owned(),
            paragraphs: None,
        });
        Ok(())
    }

    fn accept(&mut self, open: &mut Open, id: &str, date: &str) -> Result<bool, EngineError> {
        let base = open.hash().to_owned();
        open.read_revision(&base)?;
        let entry = self.history.active_mut(id)?;
        let next = entry.insertion(open)?;
        self.history.pending = Some(Pending {
            id: random::uuid()?,
            version: id.to_owned(),
            before: base.clone(),
            after: store::hash(next.source().as_bytes()),
            date: date.to_owned(),
            paragraphs: Some(entry.authorship()),
        });
        self.file.save(self.writer, self.history)?;
        let work = self.work.path();
        open.write(self.writer, work, next, &base, CommentsGo::WithTheirWords)?;
        self.history.active = None;
        drop(
            self.history
                .recover(self.file, self.writer, self.work, open),
        );
        Ok(true)
    }
}

#[cfg(test)]
mod tests;
