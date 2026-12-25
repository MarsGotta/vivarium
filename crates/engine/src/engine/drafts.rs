//! Draft requests, version history and the explicit insertion into a saved branch.

mod history;
mod run;

use serde::{Deserialize, Serialize};
use ts_rs::TS;
use vivarium_core::Document;

use super::{Engine, Open, State, advance_review, lock, refused};
use crate::{
    ai::{chat::ChatStage, draft::DraftNote, review::AgentRun},
    comments::CommentRange,
    error::EngineError,
    payload::Run,
    settings::Model,
    store::{self, Directory, Moment, review::Sidecar},
};

use history::{History, Pending, unsafe_placement};

#[derive(Debug, Clone, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct DraftCursor {
    block_id: String,
    offset: u32,
}

#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct DraftVersion {
    id: String,
    created_at: String,
    note: DraftNote,
    paragraphs: Vec<Vec<Run>>,
    discarded: bool,
    /// The model that wrote this version; none for the versions kept before the author could choose.
    model: Option<Model>,
}

#[derive(Debug, Clone, Default, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct DraftState {
    versions: Vec<DraftVersion>,
    active: Option<String>,
    cursor: Option<DraftCursor>,
    stale: bool,
    stage: Option<ChatStage>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum DraftAction {
    Request {
        cursor: Option<DraftCursor>,
        direction: String,
        /// Writes this draft with this model, only this time; the draft task keeps its own.
        model: Option<Model>,
    },
    Again {
        id: String,
        /// Writes this version with this model, only this time.
        model: Option<Model>,
    },
    Stop,
    Restore {
        id: String,
    },
    Edit {
        id: String,
        paragraphs: Vec<Vec<Run>>,
    },
    Accept {
        id: String,
    },
    Discard {
        id: String,
    },
}

#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct DraftUpdate {
    work_id: String,
    branch_id: String,
    stage: ChatStage,
}

impl DraftAction {
    /// The model the author asked for this one run.
    fn model(&self) -> Option<Model> {
        match self {
            Self::Request { model, .. } | Self::Again { model, .. } => *model,
            _ => None,
        }
    }
}

pub(super) struct RunningDraft {
    branch: String,
    worker: AgentRun,
}

impl RunningDraft {
    pub(super) fn active(&self) -> bool {
        self.worker.active()
    }
}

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
        .map(|runs| history::joined(runs))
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
fn accepted(work: &Directory, branch: &str) -> Option<history::Entry> {
    let log = String::from_utf8(
        work.read(std::path::Path::new(".vivarium/decisions.jsonl"))
            .ok()?,
    )
    .ok()?;
    let draft = log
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
        let mut state = lock(&self.state);
        let _files = store::review::lock_at(work)?;
        let (open, store) = active(&mut state, work_id, branch)?;
        let (mut file, mut history) = History::load(work, branch)?;
        history.recover(&mut file, store, work, open)?;
        let stage = server
            .draft
            .as_ref()
            .filter(|run| run.branch == branch && run.active())
            .map(|_| ChatStage::Thinking);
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
                let mut server = lock(&self.server);
                server.tools(work_id)?;
                drop(server.draft.take_if(|run| run.branch == branch));
                drop(server);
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
        let mut state = lock(&self.state);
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

fn active<'a>(
    state: &'a mut State,
    work: &str,
    branch: &str,
) -> Result<(&'a mut Open, &'a mut store::Store), EngineError> {
    let open = state
        .open
        .as_mut()
        .filter(|open| open.work_id == work && open.branch_id == branch)
        .ok_or_else(|| EngineError::NotFound(branch.to_owned()))?;
    Ok((open, &mut state.store))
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
        self.file.save(self.writer, self.history).map_err(refused)?;
        self.history
            .recover(self.file, self.writer, self.work, open)?;
        Ok(false)
    }

    fn discard(&mut self, open: &Open, id: String, date: &str) -> Result<(), EngineError> {
        self.history.active_mut(&id)?.discarded = true;
        self.history.active = None;
        self.history.pending = Some(Pending {
            id: crate::random::uuid()?,
            version: id,
            before: open.hash.clone(),
            after: open.hash.clone(),
            date: date.to_owned(),
            paragraphs: None,
        });
        Ok(())
    }

    fn accept(&mut self, open: &mut Open, id: &str, date: &str) -> Result<bool, EngineError> {
        open.read_revision(&open.hash)?;
        let entry = self.history.active_mut(id)?;
        let next = entry.insertion(open)?;
        let target = store::hash(next.source().as_bytes());
        self.history.pending = Some(Pending {
            id: crate::random::uuid()?,
            version: id.to_owned(),
            before: open.hash.clone(),
            after: target.clone(),
            date: date.to_owned(),
            paragraphs: Some(entry.authorship()),
        });
        self.file.save(self.writer, self.history).map_err(refused)?;
        let review =
            open.stage_review_edits(self.writer, self.work.path(), &next, &target, None)?;
        open.write_prose_from(self.writer, next.source(), &open.hash)?;
        advance_review(review, self.writer, &target);
        open.document = next.into();
        open.hash = target;
        if let Ok(stamp) = store::Stamp::of(&open.path) {
            open.stamp = stamp;
        }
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
