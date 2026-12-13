//! Chat commands, their store transactions and the connection to the open work.

use std::{
    path::Path,
    sync::{Mutex, Weak, mpsc::Sender},
};

use serde::Deserialize;
use vivarium_core::{CommentProse, CommentSpan, Document};

use super::{Engine, EngineEvent, Open, State, WorkServer, lock, refused};
use crate::agent::{self, AgentLayer, Layers, Stored};
use crate::ai::{
    Vivarium,
    chat::{
        self, ChatAction, ChatAnchor, ChatBranch, ChatRequest, ChatStage, ChatTurn, Conversation,
        Kept, ProseProposal, TurnRecord,
    },
    review::AgentRun,
};
use crate::comments::{self, Proposal};
use crate::error::EngineError;
use crate::payload::{CommentCreated, ReviewSelection};
use crate::settings::Task;
use crate::store::{self, Directory, Moment, review::Sidecar};
use crate::{random, tree};

pub(super) struct RunningChat {
    id: String,
    worker: AgentRun,
}

impl RunningChat {
    pub(super) fn active(&self) -> bool {
        self.worker.active()
    }
}

impl Engine {
    /// Reads the conversations of the work that is open.
    ///
    /// # Errors
    /// If this work is no longer open or its conversation directory cannot be read.
    pub fn conversations(&self, work_id: &str) -> Result<Vec<Conversation>, EngineError> {
        let server = lock(&self.server);
        let work = server.tools(work_id)?.directory();
        let active = server
            .chat
            .as_ref()
            .filter(|chat| chat.active())
            .map(|chat| chat.id.as_str());
        Ok(chat::list(work, active)?)
    }

    /// Persists the author's question and starts its reply in the background.
    ///
    /// # Errors
    /// If another run is still active, the branch has changed, or the question cannot be saved.
    pub fn start_chat(&self, work_id: String, request: ChatRequest) -> Result<String, EngineError> {
        let mut server = lock(&self.server);
        if self.claude.stopping() || server.agent_active() {
            return Err(EngineError::Invalid(
                "another editorial run is active".to_owned(),
            ));
        }
        let default = self.model_for(Task::Chat)?;
        let tools = server.tools(&work_id)?.clone();
        let (ChatRequest::Send { panel, .. } | ChatRequest::Retry { panel, .. }) = &request;
        let panel = panel.clone();
        self.claude.close_chats_except(Some(&work_id));
        let conversation = self.prepare_chat(&tools, &work_id, request)?;
        let model = conversation.model.unwrap_or(default);
        let work = tools.directory().clone();
        let agent = self.agent_for(model, &work);
        let audit = lock(&self.state).store.review_integrity(work.clone());
        let id = conversation.id.clone();
        let writer = ConversationWriter {
            state: std::sync::Arc::downgrade(&self.state),
            work,
            work_id,
            events: self.events.clone(),
            now: self.now.clone(),
            before: serde_json::to_value(conversation.turns.last().ok_or_else(missing_turn)?)
                .map_err(std::io::Error::other)?,
        };
        let worker = chat::start(
            tools,
            agent,
            self.events.clone(),
            conversation,
            chat::Turn {
                audit,
                root_types: self.root_types_for(writer.work.path()).into(),
                panel,
            },
            move |conversation, kept| writer.finish(conversation, kept),
        )?;
        server.chat = Some(RunningChat {
            id: id.clone(),
            worker,
        });
        Ok(id)
    }

    /// The author closed this conversation: its live process ends once the reply it is giving, if any, does.
    pub fn close_chat(&self, work_id: &str, conversation_id: &str) {
        self.claude.close_chat(work_id, conversation_id);
        self.session_ended(work_id, conversation_id);
    }

    /// Stops and reaps this reply, keeping any answer already received.
    pub fn stop_chat(&self, work_id: &str, conversation_id: &str) {
        let mut server = lock(&self.server);
        if server.work_id.as_deref() == Some(work_id) {
            drop(server.chat.take_if(|chat| chat.id == conversation_id));
        }
    }

    /// Takes back an accepted proposal: the file is put back as it was, only when it still holds exactly what
    /// the acceptance wrote (otherwise nothing changes and the author is told it changed since). The proposal
    /// opens again under the next revision of its id, and the undo is a decision of its own in the log.
    ///
    /// # Errors
    /// If the file changed since the acceptance, or there is no pre-image kept for this proposal.
    pub fn undo_proposal(
        &self,
        work_id: &str,
        scope: chat::UndoScope,
        proposal_id: &str,
    ) -> Result<(), EngineError> {
        let server = lock(&self.server);
        let work = server.tools(work_id)?.directory().clone();
        let mut state = lock(&self.state);
        let _files = store::review::lock_at(&work)?;
        // The proposal must be able to open again before the file is put back, so an undo never
        // leaves the file reverted with the card still saying Accepted.
        Self::can_reopen(&work, &scope, proposal_id)?;
        let target = crate::roots::undo::restore(&mut state.store, &work, proposal_id)?;
        let closing = match &scope {
            chat::UndoScope::Close { branch_id } => Some(branch_id.clone()),
            chat::UndoScope::Chat { .. } => None,
        };
        self.reopen_proposal(&mut state.store, &work, scope, proposal_id)?;
        drop(state.store.append_decision(
            work.path(),
            &crate::store::Decision {
                date: &(self.now)(),
                branch: &target,
                action: crate::store::Action::UndoProposal {
                    proposal_id,
                    target: &target,
                    decided_by: comments::CommentAuthor::Author,
                },
            },
        ));
        if let Some(branch_id) = closing {
            super::cycle::resync_open(&mut state, work_id, &branch_id);
        }
        drop(state);
        self.version(Moment::Now);
        self.refresh_mentions(work.path(), work_id);
        Ok(())
    }

    /// Whether the accepted proposal can open again where it was decided; nothing is written.
    fn can_reopen(
        work: &Directory,
        scope: &chat::UndoScope,
        proposal_id: &str,
    ) -> Result<(), EngineError> {
        match scope {
            chat::UndoScope::Chat { conversation_id } => {
                let file = chat::file(work, conversation_id)?;
                load(&file, conversation_id)?
                    .reopen(proposal_id)
                    .map(|_| ())
                    .ok_or_else(missing_turn)
            }
            chat::UndoScope::Close { branch_id } => {
                crate::roots::proposals::Record::read(work, branch_id)?.can_reopen(proposal_id)
            }
        }
    }

    /// Opens an accepted proposal again, under the next revision of its id, where it was decided.
    fn reopen_proposal(
        &self,
        store: &mut store::Store,
        work: &Directory,
        scope: chat::UndoScope,
        proposal_id: &str,
    ) -> Result<(), EngineError> {
        match scope {
            chat::UndoScope::Chat { conversation_id } => {
                let mut file = chat::file(work, &conversation_id)?;
                let mut conversation = load(&file, &conversation_id)?;
                conversation.reopen(proposal_id).ok_or_else(missing_turn)?;
                file.save(store, &conversation).map_err(refused)
            }
            chat::UndoScope::Close { branch_id } => {
                crate::roots::proposals::Record::read(work, &branch_id)?
                    .reopen(store, proposal_id)
                    .map(|_| ())
            }
        }
    }

    /// Applies or rejects an open document proposal through the checked store.
    ///
    /// # Errors
    /// If the conversation was moved or a proposed change no longer applies.
    pub fn decide_chat(
        &self,
        work_id: &str,
        conversation_id: &str,
        proposal_id: &str,
        action: ChatAction,
    ) -> Result<Conversation, EngineError> {
        let server = lock(&self.server);
        let work = server.tools(work_id)?.directory().clone();
        let conversation = self.write_chat_decision(&work, conversation_id, proposal_id, action)?;
        self.version(Moment::Now);
        self.refresh_mentions(work.path(), work_id);
        Ok(conversation)
    }

    fn write_chat_decision(
        &self,
        work: &Directory,
        id: &str,
        proposal: &str,
        action: ChatAction,
    ) -> Result<Conversation, EngineError> {
        let mut state = lock(&self.state);
        let _files = store::review::lock_at(work)?;
        let mut file = chat::file(work, id)?;
        let mut conversation = load(&file, id)?;
        chat::DocumentDecision {
            work,
            kit: self.kit_for(work.path()),
            types: self.root_types_for(work.path()),
            store: &mut state.store,
        }
        .decide(&mut conversation, &mut file, proposal, action, (self.now)())?;
        Ok(conversation)
    }

    fn prepare_chat(
        &self,
        tools: &Vivarium,
        work_id: &str,
        request: ChatRequest,
    ) -> Result<Conversation, EngineError> {
        let mut state = lock(&self.state);
        let work = tools.directory();
        let _files = store::review::lock_at(work)?;
        let now = (self.now)();
        let (ChatRequest::Send { model, .. } | ChatRequest::Retry { model, .. }) = &request;
        let model = *model;
        let (mut file, mut conversation) = match request {
            ChatRequest::Send {
                conversation_id,
                branch_id,
                text,
                selection,
                prepare,
                ..
            } => {
                let open = state
                    .open
                    .as_ref()
                    .filter(|open| open.work_id == work_id && open.branch_id == branch_id)
                    .ok_or_else(|| EngineError::NotFound(branch_id.clone()))?;
                let branch = tree::scan_open(work, &self.work_kit(work.path()))
                    .into_iter()
                    .find(|node| node.id == branch_id)
                    .map(|node| ChatBranch {
                        id: node.id,
                        label: node.label,
                    })
                    .ok_or(EngineError::NotFound(branch_id))?;
                new_turn(
                    work,
                    &now,
                    (conversation_id, text, prepare.unwrap_or(false)),
                    (branch, open, selection),
                )?
            }
            ChatRequest::Retry {
                conversation_id, ..
            } => retry(work, &conversation_id)?,
        };
        if model.is_some() {
            conversation.model = model;
        }
        conversation.updated_at = now;
        file.save(&mut state.store, &conversation)
            .map_err(refused)?;
        Ok(conversation)
    }
}

impl WorkServer {
    pub(super) fn tools(&self, work_id: &str) -> Result<&Vivarium, EngineError> {
        self.vivarium
            .as_ref()
            .filter(|server| {
                self.work_id.as_deref() == Some(work_id) && server.directory().is_current()
            })
            .ok_or_else(|| EngineError::NotFound(work_id.to_owned()))
    }

    /// The conversation a reply is being written for, while there is one.
    pub(super) fn active_conversation(&self) -> Option<&str> {
        self.chat
            .as_ref()
            .filter(|chat| chat.active())
            .map(|chat| chat.id.as_str())
    }

    pub(super) fn agent_active(&self) -> bool {
        self.filling.load(std::sync::atomic::Ordering::SeqCst)
            || self.chat.as_ref().is_some_and(RunningChat::active)
            || self.review.as_ref().is_some_and(AgentRun::active)
            || self.close.as_ref().is_some_and(AgentRun::active)
            || self.migration.as_ref().is_some_and(AgentRun::active)
            || self.canon.as_ref().is_some_and(AgentRun::active)
            || self.presence.as_ref().is_some_and(AgentRun::active)
            || self.lessons.as_ref().is_some_and(AgentRun::active)
            || self
                .draft
                .as_ref()
                .is_some_and(super::drafts::RunningDraft::active)
    }
}

fn new_turn(
    work: &Directory,
    now: &str,
    (id, text, prepare): (Option<String>, String, bool),
    (branch, open, selection): (ChatBranch, &Open, Option<ReviewSelection>),
) -> Result<(Sidecar, Conversation), EngineError> {
    let question = text.trim().to_owned();
    if question.is_empty() {
        return Err(missing_turn());
    }
    let captured = selection
        .as_ref()
        .map(|selection| selected_quote(open, selection))
        .transpose()?;
    let (quote, anchor) = captured.unzip();
    let (file, mut conversation) = conversation_for(work, id, &question, now)?;
    if let Some(last) = conversation.turns.last_mut()
        && last.stage == ChatStage::Thinking
    {
        last.stage = ChatStage::Error;
    }
    conversation.turns.push(ChatTurn {
        id: random::uuid()?,
        branch,
        quote,
        question,
        selection,
        anchor,
        sent: None,
        prepare,
        model: None,
        reading: Vec::new(),
        answer: String::new(),
        stage: ChatStage::Thinking,
        reset_at: None,
        proposals: Vec::new(),
        branch_proposals: Vec::new(),
    });
    Ok((file, conversation))
}

fn conversation_for(
    work: &Directory,
    id: Option<String>,
    question: &str,
    now: &str,
) -> Result<(Sidecar, Conversation), EngineError> {
    if let Some(id) = id {
        let file = chat::file(work, &id)?;
        let conversation = load(&file, &id)?;
        return Ok((file, conversation));
    }
    let id = random::uuid()?;
    let file = chat::file(work, &id)?;
    let title = question
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .chars()
        .take(64)
        .collect();
    Ok((
        file,
        Conversation {
            version: 1,
            id,
            title,
            updated_at: now.to_owned(),
            model: None,
            turns: Vec::new(),
        },
    ))
}

fn selected_quote(
    open: &Open,
    selection: &ReviewSelection,
) -> Result<(String, ChatAnchor), EngineError> {
    let spans = selection
        .ranges
        .iter()
        .cloned()
        .map(CommentSpan::from)
        .collect::<Vec<_>>();
    let prose = CommentProse::new(&open.document);
    if selection.revision != open.hash {
        return Err(EngineError::ExternalEditConflict);
    }
    ChatAnchor::capture(&prose, &spans).ok_or_else(missing_turn)
}

fn retry(work: &Directory, id: &str) -> Result<(Sidecar, Conversation), EngineError> {
    let file = chat::file(work, id)?;
    let mut conversation = load(&file, id)?;
    let turn = conversation
        .turns
        .last_mut()
        .filter(|turn| turn.stage != ChatStage::Done)
        .ok_or_else(missing_turn)?;
    turn.id = random::uuid()?;
    turn.stage = ChatStage::Thinking;
    turn.reset_at = None;
    Ok((file, conversation))
}

fn load(file: &Sidecar, id: &str) -> Result<Conversation, EngineError> {
    file.decode::<Conversation>()?
        .filter(|conversation| conversation.id == id && conversation.version == 1)
        .ok_or_else(|| EngineError::NotFound(id.to_owned()))
}

fn missing_turn() -> EngineError {
    EngineError::Invalid("the chat question or selection is no longer available".to_owned())
}

fn unchanged_turn<'a>(
    conversation: &'a mut serde_json::Value,
    before: &serde_json::Value,
) -> Result<&'a mut serde_json::Value, EngineError> {
    conversation
        .get_mut("turns")
        .and_then(serde_json::Value::as_array_mut)
        .and_then(|turns| turns.last_mut())
        .filter(|saved| *saved == before)
        .ok_or(EngineError::ExternalEditConflict)
}

struct ConversationWriter {
    state: Weak<Mutex<State>>,
    work: Directory,
    work_id: String,
    events: Sender<EngineEvent>,
    now: crate::ai::Now,
    before: serde_json::Value,
}

impl ConversationWriter {
    fn finish(&self, conversation: &mut Conversation, kept: Kept) {
        let Kept {
            prose,
            tray,
            record,
        } = kept;
        let result = self.keep(conversation, (prose, tray));
        self.journal(conversation, &record);
        let Err(error) = result else {
            return;
        };
        let conflict = matches!(error, EngineError::ExternalEditConflict);
        if conflict
            && let Ok(current) = chat::file(&self.work, &conversation.id)
                .map_err(EngineError::from)
                .and_then(|file| load(&file, &conversation.id))
        {
            *conversation = current;
        }
        if let Some(turn) = conversation.turns.last_mut() {
            if conflict || turn.stage == ChatStage::IntegrityError {
                turn.stage = ChatStage::IntegrityError;
            } else {
                turn.stage = ChatStage::Error;
            }
            if !conflict {
                turn.proposals.clear();
            }
        }
    }

    fn keep(
        &self,
        conversation: &mut Conversation,
        (proposals, tray): (Vec<ProseProposal>, Vec<(AgentLayer, Stored)>),
    ) -> Result<(), EngineError> {
        let shared = self.state.upgrade().ok_or_else(missing_turn)?;
        let mut state = lock(&shared);
        let _files = store::review::lock_at(&self.work)?;
        let mut file = chat::file(&self.work, &conversation.id)?;
        let mut bytes = file.decode::<serde_json::Value>()?.unwrap_or_default();
        let saved = unchanged_turn(&mut bytes, &self.before)?;
        let turn = conversation.turns.last_mut().ok_or_else(missing_turn)?;
        let created = self.keep_proposals(&mut state.store, turn, proposals);
        let waits = self.keep_tray(&mut state.store, turn, tray);
        *saved = serde_json::to_value(&*turn).map_err(std::io::Error::other)?;
        // Decisions on earlier turns and unrecognized fields stay as they are on disk.
        let current = Conversation::deserialize(&bytes).map_err(std::io::Error::other)?;
        file.save(&mut state.store, &bytes).map_err(refused)?;
        self.announce_proposals(&turn.branch.id, created);
        self.announce_tray(waits);
        *conversation = current;
        Ok(())
    }

    /// Puts the reply's proposals for the review tray in the layers they are about; whether there were any.
    /// When they cannot be kept the turn ends in error, as it does when a prose proposal cannot be.
    fn keep_tray(
        &self,
        store: &mut store::Store,
        turn: &mut ChatTurn,
        tray: Vec<(AgentLayer, Stored)>,
    ) -> bool {
        if tray.is_empty() {
            return false;
        }
        let kept = Layers::open(&self.work)
            .map_err(EngineError::from)
            .and_then(|layers| agent::keep_tray(store, &layers, tray));
        if kept.is_err() {
            turn.stage = ChatStage::Error;
        }
        kept.is_ok()
    }

    fn announce_tray(&self, waits: bool) {
        if waits {
            let _ = self
                .events
                .send(EngineEvent::TrayChanged(self.work_id.clone()));
        }
    }

    /// Adds the turn to the day's journal. It is a record: when it cannot be written, the turn stands.
    fn journal(&self, conversation: &Conversation, record: &TurnRecord) {
        let (Some(shared), Some(turn)) = (self.state.upgrade(), conversation.turns.last()) else {
            return;
        };
        let mut state = lock(&shared);
        let Ok(_files) = store::review::lock_at(&self.work) else {
            return;
        };
        let at = (self.now)();
        let ended = record
            .ended
            .map(|stage| format!("{stage:?}").to_lowercase());
        let entry = agent::Entry {
            at: &at,
            what: "chat",
            conversation: &conversation.id,
            work: &self.work_id,
            branch: &turn.branch.id,
            tools: &record.tools,
            proposals: &record.proposals,
            unknown: &record.unknown,
            archive: record.archive,
            ended: ended.as_deref().unwrap_or_default(),
        };
        drop(agent::journal(&mut state.store, &self.work, &entry));
    }

    fn announce_proposals(&self, branch: &str, created: Vec<comments::Comment>) {
        for comment in created {
            let _ = self
                .events
                .send(EngineEvent::CommentCreated(Box::new(CommentCreated {
                    work_id: self.work_id.clone(),
                    branch_id: branch.to_owned(),
                    comment,
                })));
        }
    }

    fn keep_proposals(
        &self,
        store: &mut store::Store,
        turn: &mut ChatTurn,
        proposals: Vec<ProseProposal>,
    ) -> Vec<comments::Comment> {
        let mut created = Vec::new();
        for proposal in proposals {
            match self.keep_prose(store, turn, proposal) {
                Ok(comment) => {
                    turn.branch_proposals.push(comment.id.clone());
                    created.push(comment);
                }
                Err(_) => turn.stage = ChatStage::Error,
            }
        }
        created
    }

    fn keep_prose(
        &self,
        store: &mut store::Store,
        turn: &ChatTurn,
        raw: ProseProposal,
    ) -> Result<comments::Comment, EngineError> {
        let bytes = self.work.read(Path::new(&turn.branch.id))?;
        let revision = store::hash(&bytes);
        if turn.selection.is_none() && revision != raw.revision {
            return Err(EngineError::ExternalEditConflict);
        }
        let verse = crate::tree::is_verse(self.work.path(), &turn.branch.id);
        let document = Document::parse_as(
            String::from_utf8(bytes).map_err(std::io::Error::other)?,
            verse,
        );
        let prose = CommentProse::new(&document);
        let range = ChatAnchor::proposal_range(
            turn.selection.as_ref(),
            turn.anchor.as_ref(),
            turn.quote.as_deref(),
            &prose,
            &revision,
            &raw.quote,
        )
        .ok_or(EngineError::ExternalEditConflict)?;
        prose
            .splice(range.clone(), &raw.replacement)
            .ok_or_else(missing_turn)?;
        let spans = prose.spans(range);
        let body = comments::prose_revision(document.body());
        let proposal = Proposal {
            quote: &raw.quote,
            rationale: &raw.rationale,
            proposal: Some(&raw.replacement),
            selection: Some((&body, &spans)),
            checked_revision: None,
            label: None,
            root: None,
            at: &(self.now)(),
        };
        comments::propose_with_id(
            store,
            &self.work,
            &self.work.path().join(&turn.branch.id),
            &proposal,
            raw.id,
        )
    }
}
