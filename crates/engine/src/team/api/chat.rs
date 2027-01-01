//! Chat commands, their store transactions and the connection to the open work.

use std::path::Path;
use std::sync::mpsc::Sender;
use std::sync::{Mutex, Weak};

use serde::Deserialize;

use crate::base::error::EngineError;
use crate::base::locks::lock;
use crate::base::trouble_log::Heeded;
use crate::base::who::CommentAuthor;
use crate::engine::{Engine, EngineEvent, State};
use crate::kit::templates::root_types_of;
use crate::phone::api::host::ai::PhoneAi;
use crate::roots::undo;
use crate::store::{self, Action, Decision, Directory, Moment};
use crate::team::api::proposed_changes::is_card;
use crate::team::api::room::Lane;
use crate::team::api::service::WorkServer;
use crate::team::assistants::Task;
use crate::team::chat::{
    self, ChatAction, ChatBranch, ChatRequest, ChatStage, ChatTurn, Conversation,
    ConversationChange, DeletedChat, Kept, ProseProposal, TurnRecord, can_reopen, load,
    missing_turn, named, new_turn, retry, unchanged_turn,
};
use crate::team::closing::Record;
use crate::team::event::{TeamEvent, Tell};
use crate::team::memory::{self, AgentLayer, Layers, Stored};
use crate::team::runs::MonitoredRun;
use crate::team::tools::{Now, Vivarium};
use crate::tree;
use crate::writing::comments::{self, Proposal};
use crate::writing::open_part::Open;
use crate::writing::payload::CommentCreated;

/// How the run of a chat tells it: each update of its conversation is shown to the phones that follow it before it goes on to the
/// windows, whoever started the run.
fn tapped(tell: Tell, phones: std::sync::Arc<PhoneAi>) -> Tell {
    std::sync::Arc::new(move |event| {
        match &event {
            TeamEvent::ChatUpdated(update) => phones.publish(&update.conversation),
            TeamEvent::ChatWriting(reply) => phones.writing(&reply.conversation_id, &reply.turn),
            _ => {}
        }
        tell(event);
    })
}

impl Engine {
    /// Reads the conversations of the work that is open.
    ///
    /// # Errors
    /// If this work is no longer open or its conversation directory cannot be read.
    pub fn conversations(&self, work_id: &str) -> Result<Vec<Conversation>, EngineError> {
        let server = lock(&self.server);
        let work = server.tools(work_id)?.directory();
        Ok(chat::list(work, server.runs.active_conversation())?)
    }

    /// Persists the author's question and starts its reply in the background.
    ///
    /// # Errors
    /// If another run is still active, the branch has changed, or the question cannot be saved.
    pub fn start_chat(&self, work_id: String, request: ChatRequest) -> Result<String, EngineError> {
        let mut server = self.room_for_a_run()?;
        let tools = server.tools(&work_id)?.clone();
        let default = self.model_for_work(Task::Chat, tools.directory())?;
        let (ChatRequest::Send { panel, screen, .. } | ChatRequest::Retry { panel, screen, .. }) =
            &request;
        let (panel, screen) = (panel.clone(), screen.clone());
        self.programs.close_chats_except(Some(&work_id));
        let conversation = self.prepare_chat(&tools, &work_id, request)?;
        let model = conversation.model.unwrap_or(default);
        let work = tools.directory().clone();
        let assistant = self
            .assistant_for(model, &work)
            .by_name(conversation.model.is_some())
            .naming(Task::Chat, conversation.chosen_name());
        let audit = self.state().store.review_integrity(work.clone());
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
            assistant,
            tapped(self.team_tells(), self.phone_ai.clone()),
            conversation,
            chat::Turn {
                audit,
                root_types: root_types_of(writer.work.path()).into(),
                panel,
                screen,
            },
            move |conversation, kept| writer.finish(conversation, kept),
        )?;
        server.runs.keep(Lane::Chat(id.clone()), worker);
        Ok(id)
    }

    /// The author closed this conversation: its live process ends once the reply it is giving, if any, does.
    pub fn close_chat(&self, work_id: &str, conversation_id: &str) {
        self.programs.close_chat(work_id, conversation_id);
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
        let reply = Lane::Chat(conversation_id.to_owned());
        if lock(&self.server)
            .runs
            .of(&reply)
            .is_some_and(MonitoredRun::active)
        {
            return Err(EngineError::Busy);
        }
        self.close_chat(work_id, conversation_id);
        let work = lock(&self.server).tools(work_id)?.directory().clone();
        let (path, bytes) = self.keep_chat_copy(work_id, conversation_id)?;
        {
            let mut state = self.state();
            let _files = store::review::lock_at(&work)?;
            let change = store::Change {
                path: path.clone(),
                before: Some(bytes.clone()),
                after: None,
                permissions: None,
            };
            state.store.reorder(&work, &[change])?;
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
        work_id: &str,
        conversation_id: &str,
    ) -> Result<(std::path::PathBuf, Vec<u8>), EngineError> {
        let missing = || EngineError::NotFound(conversation_id.to_owned());
        let taken = self.keep_before_deleting(work_id, |_, work| {
            if !chat::file(work, conversation_id)?.exists() {
                return Err(missing());
            }
            let path = Path::new(chat::FOLDER).join(format!("{conversation_id}.json"));
            let bytes = work.read(&path)?;
            Ok(vec![(path, bytes)])
        })?;
        taken.into_iter().next().ok_or_else(missing)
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
            let mut state = self.state();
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
            state.store.reorder(&work, &[change])?;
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
        let reply = Lane::Chat(conversation_id.to_owned());
        self.stop_run(|server| {
            let here = server.work_id.as_deref() == Some(work_id);
            server.runs.of(&reply).filter(|_| here)
        });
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
        let work = lock(&self.server).tools(work_id)?.directory().clone();
        let mut state = self.state();
        let files = store::review::lock_at(&work)?;
        // The proposal must be able to open again before the file is put back, so an undo never
        // leaves the file reverted with the card still saying Accepted.
        can_reopen(&work, &scope, proposal_id)?;
        let target = undo::restore(&mut state.store, &work, proposal_id)?;
        state.take_in(&work, Path::new(&target));
        reopen_proposal(&mut state.store, &work, scope, proposal_id)?;
        state
            .store
            .append_decision(
                work.path(),
                &Decision {
                    date: &(self.now)(),
                    branch: &target,
                    action: Action::UndoProposal {
                        proposal_id,
                        target: &target,
                        decided_by: CommentAuthor::Author,
                    },
                },
            )
            .noted("decisions", "not-written");
        // The version waits for git and for whatever else records one: nothing of the work is held meanwhile.
        drop(files);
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
        if !is_card(&work, conversation_id, id)? {
            return Ok(false);
        }
        self.undo_changes(work_id, &work, (conversation_id, id))?;
        Ok(true)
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
        let work = lock(&self.server).tools(work_id)?.directory().clone();
        if is_card(&work, conversation_id, proposal_id)? {
            return self.decide_changes(work_id, &work, (conversation_id, proposal_id), action);
        }
        let conversation = self.write_chat_decision(&work, conversation_id, proposal_id, action)?;
        self.version(Moment::Now);
        self.refresh_mentions(work.path(), work_id);
        Ok(conversation.followed(&chat::moves(&work)))
    }

    fn write_chat_decision(
        &self,
        work: &Directory,
        id: &str,
        proposal: &str,
        action: ChatAction,
    ) -> Result<Conversation, EngineError> {
        let mut state = self.state();
        let _files = store::review::lock_at(work)?;
        let mut file = chat::file(work, id)?;
        let mut conversation = load(&file, id)?;
        chat::DocumentDecision {
            work,
            kit: self.kit_for(work.path()),
            types: &root_types_of(work.path()),
            store: &mut state.store,
        }
        .decide(&mut conversation, &mut file, proposal, action, (self.now)())?;
        if let Some(proposal) = conversation.proposal(proposal) {
            state.take_in(work, Path::new(&proposal.target));
        }
        Ok(conversation)
    }

    fn prepare_chat(
        &self,
        tools: &Vivarium,
        work_id: &str,
        request: ChatRequest,
    ) -> Result<Conversation, EngineError> {
        let mut state = self.state();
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
        file.save(&mut state.store, &conversation)?;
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
            .filter(|open| open.is(work_id, &id))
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
        let mut state = self.state();
        let _files = store::review::lock_at(&work)?;
        let mut file = chat::file(&work, conversation_id)?;
        load(&file, conversation_id)?;
        let mut saved = file
            .decode::<serde_json::Map<String, serde_json::Value>>()?
            .unwrap_or_default();
        saved.insert(key.to_owned(), value);
        file.save(&mut state.store, &saved)?;
        Ok(load(&file, conversation_id)?.followed(&chat::moves(&work)))
    }
}

impl WorkServer {
    pub(crate) fn tools(&self, work_id: &str) -> Result<&Vivarium, EngineError> {
        self.vivarium
            .as_ref()
            .filter(|server| {
                self.work_id.as_deref() == Some(work_id) && server.directory().is_current()
            })
            .ok_or_else(|| EngineError::NotFound(work_id.to_owned()))
    }
}

struct ConversationWriter {
    state: Weak<Mutex<State>>,
    work: Directory,
    work_id: String,
    events: Sender<EngineEvent>,
    now: Now,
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
        // She may have moved the part while the answer was on its way.
        let moves = chat::moves(&self.work);
        turn.follow(&moves);
        let created = self.keep_proposals(&mut state.store, turn, proposals);
        let waits = self.keep_tray(&mut state.store, turn, tray);
        *saved = serde_json::to_value(&*turn).map_err(std::io::Error::other)?;
        // Decisions on earlier turns and unrecognized fields stay as they are on disk.
        let current = Conversation::deserialize(&bytes).map_err(std::io::Error::other)?;
        file.save(&mut state.store, &bytes)?;
        self.announce_proposals(turn.part().unwrap_or_default(), created);
        self.announce_tray(waits);
        *conversation = current.followed(&moves);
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
            .and_then(|layers| memory::keep_tray(store, &layers, tray));
        if kept.is_err() {
            turn.stage = ChatStage::Error;
        }
        kept.is_ok()
    }

    fn announce_tray(&self, waits: bool) {
        if waits {
            let _ = self
                .events
                .send(TeamEvent::TrayChanged(self.work_id.clone()).into());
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
        let entry = memory::Entry {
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
        memory::journal(&mut state.store, &self.work, &entry).noted("agent", "journal-not-written");
    }

    fn announce_proposals(&self, branch: &str, created: Vec<comments::Comment>) {
        for comment in created {
            let _ = self.events.send(
                TeamEvent::CommentCreated(Box::new(CommentCreated {
                    work_id: self.work_id.clone(),
                    branch_id: branch.to_owned(),
                    comment,
                }))
                .into(),
            );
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

/// Opens an accepted proposal again, under the next revision of its id, where it was decided.
fn reopen_proposal(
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
            file.save(store, &conversation).map_err(EngineError::from)
        }
        chat::UndoScope::Close { branch_id } => Record::read(work, &branch_id)?
            .reopen(store, proposal_id)
            .map(|_| ()),
    }
}
