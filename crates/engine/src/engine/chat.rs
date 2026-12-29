//! Chat commands, their store transactions and the connection to the open work.

use crate::trouble_log::Heeded;
use std::{
    path::Path,
    sync::{Mutex, Weak, mpsc::Sender},
};

use serde::Deserialize;
use vivarium_core::{CommentProse, CommentSpan};

use super::{Engine, EngineEvent, Open, State, WorkServer, lock, refused};
use crate::agent::{self, AgentLayer, Layers, Stored};
use crate::ai::{
    Vivarium,
    chat::{
        self, ChatAction, ChatAnchor, ChatBranch, ChatRequest, ChatStage, ChatTurn, Conversation,
        ConversationChange, Kept, ProseProposal, TurnRecord,
    },
    review::AgentRun,
};
use crate::comments::{self, Proposal};
use crate::error::EngineError;
use crate::payload::{CommentCreated, ReviewSelection};
use crate::settings::Task;
use crate::store::{self, Directory, Moment, review::Sidecar};
use crate::{random, tree};

/// The channel a run publishes on: each update of its conversation is shown to the phones that follow it before it goes on to the
/// app's own channel, whoever started the run.
fn tapped(
    events: &Sender<EngineEvent>,
    phones: std::sync::Arc<super::phone_ai::PhoneAi>,
) -> Sender<EngineEvent> {
    let (sender, receiver) = std::sync::mpsc::channel::<EngineEvent>();
    let onward = events.clone();
    let spawned = std::thread::Builder::new()
        .name("vivarium-chat-tap".to_owned())
        .spawn(move || {
            for event in receiver {
                if let EngineEvent::ChatUpdated(update) = &event {
                    phones.publish(&update.conversation);
                }
                let _ = onward.send(event);
            }
        });
    if spawned.is_err() {
        return events.clone();
    }
    sender
}

/// A conversation the author deleted, kept in memory while she may take it back.
pub(super) struct DeletedChat {
    work: String,
    id: String,
    path: std::path::PathBuf,
    bytes: Vec<u8>,
}

pub(super) struct RunningChat {
    id: String,
    worker: AgentRun,
}

impl RunningChat {
    /// A reply that is being written, for the tests of what follows one and what makes way for it.
    #[cfg(test)]
    pub(super) fn in_progress_for_test(id: &str) -> Self {
        Self {
            id: id.to_owned(),
            worker: AgentRun::in_progress_for_test(),
        }
    }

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
        // Her question comes first: a run that only proposes a preference waits for the reply.
        server.yield_lessons();
        if self.claude.stopping() || server.agent_active() {
            return Err(EngineError::Invalid(
                "another editorial run is active".to_owned(),
            ));
        }
        let tools = server.tools(&work_id)?.clone();
        let default = self.model_for_work(Task::Chat, tools.directory())?;
        let (ChatRequest::Send { panel, screen, .. } | ChatRequest::Retry { panel, screen, .. }) =
            &request;
        let (panel, screen) = (panel.clone(), screen.clone());
        self.claude.close_chats_except(Some(&work_id));
        let conversation = self.prepare_chat(&tools, &work_id, request)?;
        let model = conversation.model.unwrap_or(default);
        let work = tools.directory().clone();
        let agent = self
            .agent_for(model, &work)
            .naming(Task::Chat, conversation.chosen_name());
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
        // A phone that follows the conversation knows from now on that it is being answered, before its first words.
        self.phone_ai.publish(&conversation);
        let worker = chat::start(
            tools,
            agent,
            tapped(&self.events, self.phone_ai.clone()),
            conversation,
            chat::Turn {
                audit,
                root_types: self.root_types_for(writer.work.path()).into(),
                panel,
                screen,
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

    /// Deletes a conversation of the work: its live process ends, what it was is put in a version, and
    /// its file goes in one write of the store, so «Versiones» keeps it. Its cards that wait go with it;
    /// what it left in the review tray and the corrections it taught stay. A conversation whose reply is
    /// still being written is not deleted.
    ///
    /// # Errors
    /// If a reply is still being written in it, there is no such conversation, the space keeps no
    /// versions, or the store cannot complete it. Nothing is deleted then.
    pub fn delete_conversation(
        &self,
        work_id: &str,
        conversation_id: &str,
    ) -> Result<(), EngineError> {
        if lock(&self.server)
            .chat
            .as_ref()
            .is_some_and(|chat| chat.id == conversation_id && chat.active())
        {
            return Err(EngineError::Invalid(
                "a reply is still being written in this conversation".to_owned(),
            ));
        }
        self.close_chat(work_id, conversation_id);
        let work = lock(&self.server).tools(work_id)?.directory().clone();
        let (path, bytes) = self.keep_chat_copy(&work, conversation_id)?;
        {
            let mut state = lock(&self.state);
            let _files = store::review::lock_at(&work)?;
            let change = store::Change {
                path: path.clone(),
                before: Some(bytes.clone()),
                after: None,
                permissions: None,
            };
            state.store.reorder(&work, &[change]).map_err(refused)?;
        }
        lock(&self.server).deleted_chat = Some(DeletedChat {
            work: work_id.to_owned(),
            id: conversation_id.to_owned(),
            path,
            bytes,
        });
        self.version(Moment::Now);
        Ok(())
    }

    /// Puts a conversation, as it is saved, in a version before it is deleted: the path comes from its id.
    fn keep_chat_copy(
        &self,
        work: &Directory,
        conversation_id: &str,
    ) -> Result<(std::path::PathBuf, Vec<u8>), EngineError> {
        {
            let mut state = lock(&self.state);
            let _files = store::review::lock_at(work)?;
            if !chat::file(work, conversation_id)?.exists() {
                return Err(EngineError::NotFound(conversation_id.to_owned()));
            }
            let path = Path::new(chat::FOLDER).join(format!("{conversation_id}.json"));
            let bytes = work.read(&path)?;
            if !store::keeps(state.root()?) {
                return Err(EngineError::Invalid(
                    "this space keeps no versions, so nothing is deleted".to_owned(),
                ));
            }
            state
                .store
                .keep_copies(work, &[(path.clone(), bytes.clone())]);
            drop(_files);
            drop(state);
            if self.version(Moment::Now) == store::Outcome::Failed {
                return Err(EngineError::SaveFailed(
                    "a copy could not be put in the history".to_owned(),
                ));
            }
            Ok((path, bytes))
        }
    }

    /// Takes back the deletion of the conversation deleted last, while the app has it: the same bytes go
    /// back where they were, never over a file that is there. The kept copy is let go only once they are
    /// back.
    ///
    /// # Errors
    /// If that conversation is not the one deleted last, or a file is there again.
    pub fn restore_conversation(
        &self,
        work_id: &str,
        conversation_id: &str,
    ) -> Result<(), EngineError> {
        let (work, path, bytes) = {
            let server = lock(&self.server);
            let work = server.tools(work_id)?.directory().clone();
            let deleted = server
                .deleted_chat
                .as_ref()
                .filter(|deleted| deleted.work == work_id && deleted.id == conversation_id)
                .ok_or_else(|| EngineError::NotFound(conversation_id.to_owned()))?;
            (work, deleted.path.clone(), deleted.bytes.clone())
        };
        {
            let mut state = lock(&self.state);
            let _files = store::review::lock_at(&work)?;
            if chat::file(&work, conversation_id)?.exists() {
                return Err(EngineError::ExternalEditConflict);
            }
            let change = store::Change {
                path,
                before: None,
                after: Some(bytes),
                permissions: None,
            };
            state.store.reorder(&work, &[change]).map_err(refused)?;
        }
        // The copy goes only once it is back: a «Deshacer» that failed can be pressed again.
        drop(
            lock(&self.server)
                .deleted_chat
                .take_if(|deleted| deleted.work == work_id && deleted.id == conversation_id),
        );
        self.version(Moment::Now);
        Ok(())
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
        if self.undo_card(work_id, &scope, proposal_id)? {
            return Ok(());
        }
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
        state
            .store
            .append_decision(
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
            )
            .noted("decisions", "not-written");
        if let Some(branch_id) = closing {
            super::cycle::resync_open(&mut state, work_id, &branch_id);
        }
        drop(state);
        self.version(Moment::Now);
        self.refresh_mentions(work.path(), work_id);
        Ok(())
    }

    /// Takes back a card of changes when that is what the id names.
    fn undo_card(
        &self,
        work_id: &str,
        scope: &chat::UndoScope,
        id: &str,
    ) -> Result<bool, EngineError> {
        let chat::UndoScope::Chat { conversation_id } = scope else {
            return Ok(false);
        };
        let work = lock(&self.server).tools(work_id)?.directory().clone();
        if !self.is_card(&work, conversation_id, id)? {
            return Ok(false);
        }
        self.undo_changes(work_id, &work, (conversation_id, id))?;
        Ok(true)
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
        if self.is_card(&work, conversation_id, proposal_id)? {
            // Applying goes through the same functions the screens call, which take their own locks.
            drop(server);
            return self.decide_changes(work_id, &work, (conversation_id, proposal_id), action);
        }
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
            types: &self.root_types_for(work.path()),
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
        let (ChatRequest::Send {
            model, model_name, ..
        }
        | ChatRequest::Retry {
            model, model_name, ..
        }) = &request;
        let (model, name) = (*model, model_name.clone());
        let (mut file, mut conversation) = match request {
            ChatRequest::Send {
                conversation_id,
                branch_id,
                text,
                selection,
                prepare,
                ..
            } => {
                let part = branch_id
                    .map(|id| self.asked_part(work, (work_id, id), state.open.as_ref()))
                    .transpose()?;
                new_turn(
                    work,
                    &now,
                    (conversation_id, text, prepare.unwrap_or(false)),
                    (part, selection),
                )?
            }
            ChatRequest::Retry {
                conversation_id, ..
            } => retry(work, &conversation_id)?,
        };
        if let Some(model) = model {
            conversation.move_to(model, name);
        }
        conversation.updated_at = now;
        file.save(&mut state.store, &conversation)
            .map_err(refused)?;
        Ok(conversation)
    }

    /// The part a question is about, which is the one the author has open.
    fn asked_part<'a>(
        &self,
        work: &Directory,
        (work_id, id): (&str, String),
        open: Option<&'a Open>,
    ) -> Result<(ChatBranch, &'a Open), EngineError> {
        let open = open
            .filter(|open| open.work_id == work_id && open.branch_id == id)
            .ok_or_else(|| EngineError::NotFound(id.clone()))?;
        let branch = tree::scan_open(work, &self.work_kit(work.path()))
            .into_iter()
            .find(|node| node.id == id)
            .map(|node| ChatBranch {
                id: node.id,
                label: node.label,
            })
            .ok_or(EngineError::NotFound(id))?;
        Ok((branch, open))
    }

    /// Changes the name of a conversation of the work, or keeps it on top of the list. What was said in it, when it was
    /// last used and anything this version does not know stay as they are, and a reply being written goes on.
    ///
    /// # Errors
    /// If the name is empty or longer than a line, there is no such conversation, or the store cannot save it.
    pub fn change_conversation(
        &self,
        work_id: &str,
        conversation_id: &str,
        change: ConversationChange,
    ) -> Result<Conversation, EngineError> {
        let (key, value) = match change {
            ConversationChange::Rename { title } => ("title", named(&title)?.into()),
            ConversationChange::Pin { pinned } => ("pinned", pinned.into()),
        };
        let work = lock(&self.server).tools(work_id)?.directory().clone();
        let mut state = lock(&self.state);
        let _files = store::review::lock_at(&work)?;
        let mut file = chat::file(&work, conversation_id)?;
        load(&file, conversation_id)?;
        let mut saved = file
            .decode::<serde_json::Map<String, serde_json::Value>>()?
            .unwrap_or_default();
        saved.insert(key.to_owned(), value);
        file.save(&mut state.store, &saved).map_err(refused)?;
        load(&file, conversation_id)
    }
}

/// The longest name a conversation takes, in characters.
const NAME: usize = 120;

/// The name on one line, or why it cannot be one.
fn named(title: &str) -> Result<String, EngineError> {
    let title = title.split_whitespace().collect::<Vec<_>>().join(" ");
    if title.is_empty() || title.chars().count() > NAME {
        return Err(EngineError::Invalid(
            "a conversation needs a name of one line".to_owned(),
        ));
    }
    Ok(title)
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
            || self.view_marks.as_ref().is_some_and(AgentRun::active)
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
    (part, selection): (Option<(ChatBranch, &Open)>, Option<ReviewSelection>),
) -> Result<(Sidecar, Conversation), EngineError> {
    let question = text.trim().to_owned();
    if question.is_empty() {
        return Err(missing_turn());
    }
    let captured = match (&selection, &part) {
        (None, _) => None,
        (Some(selection), Some((_, open))) => Some(selected_quote(open, selection)?),
        (Some(_), None) => return Err(missing_turn()),
    };
    let (quote, anchor) = captured.unzip();
    let (file, mut conversation) = conversation_for(work, id, &question, now)?;
    if let Some(last) = conversation.turns.last_mut()
        && last.stage == ChatStage::Thinking
    {
        last.stage = ChatStage::Error;
    }
    conversation.turns.push(ChatTurn {
        id: random::uuid()?,
        branch: part.map(|(branch, _)| branch),
        quote,
        question,
        selection,
        anchor,
        sent: None,
        given: Vec::new(),
        citations: Vec::new(),
        opens: None,
        prepare,
        model: None,
        reading: Vec::new(),
        answer: String::new(),
        stage: ChatStage::Thinking,
        reset_at: None,
        proposals: Vec::new(),
        changes: Vec::new(),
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
            model_name: None,
            pinned: false,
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

pub(super) fn load(file: &Sidecar, id: &str) -> Result<Conversation, EngineError> {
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
                turn.changes.clear();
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
        self.announce_proposals(turn.part().unwrap_or_default(), created);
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
            branch: turn.part().unwrap_or_default(),
            tools: &record.tools,
            proposals: &record.proposals,
            unknown: &record.unknown,
            archive: record.archive,
            ended: ended.as_deref().unwrap_or_default(),
            ran: Some(&record.ran),
        };
        agent::journal(&mut state.store, &self.work, &entry).noted("agent", "journal-not-written");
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
                Err(error) => {
                    Err::<(), _>(error).noted("chat", "card-not-kept");
                    turn.stage = ChatStage::Error;
                }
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
        let part = turn.part().ok_or_else(missing_turn)?;
        let proposal = Proposal {
            quote: raw.place.words(),
            rationale: &raw.rationale,
            proposal: Some(&raw.replacement),
            within: None,
            place: Some(&raw.place),
            label: None,
            root: None,
            model: None,
            second_reading: false,
            at: &(self.now)(),
        };
        comments::propose_with_id(
            store,
            &self.work,
            &self.work.path().join(part),
            &proposal,
            raw.id,
        )
    }
}
