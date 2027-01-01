//! The Mac's editorial team, run for a paired phone: it opens the part on the Mac's own copy and starts the very runs the
//! desktop starts.
//!
//! Nothing here applies model text. A run proposes, as on the desktop; the phone shows each proposal with the exact text it would
//! write; and the author's decision is carried out by the engine's own `decide_chat` or `draft_action`, whose result reaches the
//! phone by the next sync. The phone's request never puts the author's text on a command line: it reaches the run through the same
//! channels the desktop chat uses.

use std::collections::BTreeMap;
use std::fs;
use std::sync::{Arc, Condvar, Mutex};
use std::time::Instant;

use crate::base::error::EngineError;
use crate::base::locks::lock;
use crate::engine::Engine;
use crate::phone::ai::{
    ELSEWHERE, Followed, Here, LOOK_AGAIN, Names, RUNS, TAKEN_IN, WATCH, being_written, busy,
    guard, json, refusal, remember, renamed, seen,
};
use crate::phone::api::host::entries::Attributions;
use crate::phone::api::host::readings::Readings;
use crate::phone::bring_in::Proposals;
use crate::phone::host::ai::{AiCall, AiContext, AiReply};
use crate::store;
use crate::team::chat::{self, ChatAction, ChatRequest, ChatTurn, Conversation, UndoScope};
use crate::team::drafts::{Anchor as DraftAnchor, DraftAction};
use crate::team::payload::ReviewSelection;
use crate::writing::api::outside;
use crate::writing::landing::TYPING;
use crate::writing::open_part::Open;

/// The Mac's memory of the runs it follows for phones, shared by every clone of the engine.
#[derive(Default)]
pub(crate) struct PhoneAi {
    runs: Mutex<BTreeMap<String, Followed>>,
    news: Condvar,
    /// Held while a request that starts a run is answered, so that the same request never starts two.
    pub(crate) starting: Mutex<()>,
    /// The canon attributions the Mac runs for phones.
    pub(crate) attributions: Attributions,
    /// The proposals for a folder being brought in that the Mac runs for phones.
    pub(crate) proposals: Proposals,
    /// The readings the Mac makes for phones.
    pub(crate) readings: Readings,
}

impl PhoneAi {
    /// A conversation changed: the news a `Watch` waits for.
    pub(crate) fn publish(&self, conversation: &Conversation) {
        let done = !being_written(conversation);
        let mut runs = guard(&self.runs);
        let version = runs
            .get(&conversation.id)
            .map_or(1, |known| known.version + 1);
        runs.insert(
            conversation.id.clone(),
            Followed {
                version,
                conversation: conversation.clone(),
                done,
            },
        );
        if runs.len() > RUNS {
            let oldest = runs
                .iter()
                .filter(|(_, run)| run.done)
                .min_by_key(|(_, run)| run.version)
                .map(|(id, _)| id.clone());
            if let Some(oldest) = oldest {
                runs.remove(&oldest);
            }
        }
        drop(runs);
        self.news.notify_all();
    }

    /// The reply being written has grown: only its turn changes in what the phones are told.
    pub(crate) fn writing(&self, conversation_id: &str, turn: &ChatTurn) {
        let mut runs = guard(&self.runs);
        let Some(run) = runs.get_mut(conversation_id) else {
            return;
        };
        let last = run.conversation.turns.last_mut();
        let Some(last) = last.filter(|last| last.id == turn.id) else {
            return;
        };
        last.clone_from(turn);
        run.version += 1;
        drop(runs);
        self.news.notify_all();
    }
}

impl Engine {
    /// Answers one request of a phone for the Mac's editorial team.
    #[must_use]
    pub(crate) fn serve_phone_ai(&self, context: &AiContext<'_>, call: AiCall) -> AiReply {
        let here = match self.about_this_space(context.space) {
            Ok(held) => held,
            Err(reason) => return AiReply::refused(reason),
        };
        // What waits, or writes nothing in the space, does not keep her from opening another one.
        let call = match call {
            AiCall::DiscussTree {
                draft, question, ..
            } => {
                drop(here);
                return self.phone_discuss_tree(*draft, question);
            }
            waits @ (AiCall::Watch { .. } | AiCall::Attribution { .. }) => {
                drop(here);
                self.wait_for_news(&waits);
                waits
            }
            call => {
                let reply = self.answer_phone_ai(context, call);
                drop(here);
                return reply;
            }
        };
        match self.about_this_space(context.space) {
            Ok(_here) => self.answer_phone_ai(context, call),
            Err(reason) => AiReply::refused(reason),
        }
    }

    fn answer_phone_ai(&self, context: &AiContext<'_>, call: AiCall) -> AiReply {
        match call {
            AiCall::Send {
                id,
                work_id,
                request,
            } => self.phone_send(context, &id, &work_id, request),
            AiCall::Watch {
                work_id,
                conversation_id,
                seen,
            } => self.phone_watch(&work_id, &conversation_id, seen),
            talk @ (AiCall::Conversations { .. }
            | AiCall::Conversation { .. }
            | AiCall::ChangeConversation { .. }
            | AiCall::DeleteConversation { .. }
            | AiCall::RestoreConversation { .. }
            | AiCall::Stop { .. }) => self.serve_talk(talk),
            card @ (AiCall::Decide { .. } | AiCall::Undo { .. }) => self.serve_card(card),
            AiCall::Draft {
                id,
                work_id,
                branch_id,
                action,
                anchor,
            } => self.phone_draft(context, &id, (&work_id, &branch_id), action, anchor),
            AiCall::DraftState { work_id, branch_id } => {
                self.phone_draft_state(&work_id, &branch_id)
            }
            reading @ (AiCall::Read { .. }
            | AiCall::Reading { .. }
            | AiCall::StopReading { .. }
            | AiCall::SecondReading { .. }) => self.serve_reading(context, reading),
            entry @ (AiCall::DiscussTree { .. }
            | AiCall::Polish { .. }
            | AiCall::Attribute { .. }
            | AiCall::Attribution { .. }
            | AiCall::DecideLine { .. }
            | AiCall::RecordTree { .. }
            | AiCall::Record { .. }
            | AiCall::Models { .. }
            | AiCall::Spelling { .. }
            | AiCall::Close { .. }) => self.serve_entry(context, entry),
        }
    }

    /// What the author decides about a card, and taking it back.
    fn serve_card(&self, call: AiCall) -> AiReply {
        match call {
            AiCall::Decide {
                work_id,
                conversation_id,
                proposal_id,
                action,
            } => self.phone_decide(&work_id, &conversation_id, &proposal_id, action),
            AiCall::Undo {
                work_id,
                conversation_id,
                proposal_id,
            } => self.phone_undo(&work_id, conversation_id, &proposal_id),
            _ => AiReply::refused("bad"),
        }
    }

    pub(crate) fn phone_conversation(&self, work_id: &str, conversation_id: &str) -> AiReply {
        match self.saved_conversation(work_id, conversation_id) {
            Ok(conversation) => json(&conversation).map_or_else(
                |reply| reply,
                |conversation| AiReply::Conversation { conversation },
            ),
            Err(reply) => reply,
        }
    }

    /// Stops a reply. One that is being written is written in the work served, so nothing has to be opened to stop it.
    pub(crate) fn phone_stop(&self, work_id: &str, conversation_id: &str) -> AiReply {
        self.stop_chat(work_id, conversation_id);
        AiReply::Stopped
    }

    fn phone_draft_state(&self, work_id: &str, branch_id: &str) -> AiReply {
        if let Err(reply) = self.serving(work_id, Some(branch_id), false) {
            return reply;
        }
        match self.draft_state(work_id, branch_id) {
            Ok(state) => json(&state).map_or_else(|reply| reply, |state| AiReply::Draft { state }),
            Err(error) => refusal(&error),
        }
    }

    /// Makes the work the one the Mac's engine serves, and the part its open one, so that a run starts on the Mac's own copy.
    ///
    /// The engine has one open work and one open part, and the desktop's save, autosave and proposals act on them, so the desktop's
    /// own always win: a request that would move them waits (`busy`), and so does one that would move her while she types. What only
    /// a phone's request opened keeps nobody waiting, unless a run is under way in it. A preference run makes way for what she starts,
    /// as it does on the Mac.
    pub(crate) fn serving(
        &self,
        work_id: &str,
        branch: Option<&str>,
        starts: bool,
    ) -> Result<(), AiReply> {
        let here = self.what_is_open(work_id, branch);
        if here.elsewhere {
            return Err(busy(ELSEWHERE));
        }
        if here.typing && !here.undisturbed() {
            return Err(busy("the author is typing"));
        }
        if starts {
            drop(self.room_for_a_run().map_err(|error| refusal(&error))?);
        } else if !here.undisturbed() && lock(&self.server).runs.active() {
            return Err(busy("a run is under way"));
        }
        self.open_for(work_id, branch, &here)
    }

    /// Opens the work, and the part read again from its file (the sync may have changed it) unless it is the desktop's own.
    fn open_for(&self, work_id: &str, branch: Option<&str>, here: &Here) -> Result<(), AiReply> {
        if !here.served {
            self.serve_for_phone(work_id)?;
        }
        match branch {
            Some(_) if here.desktops => self.desktop_took_it_in(),
            Some(part) => self.open_part_for_phone(work_id, part),
            None => Ok(()),
        }
    }

    /// Serves a work for a phone's request while the desktop serves none of its own.
    fn serve_for_phone(&self, work_id: &str) -> Result<(), AiReply> {
        let mut moved = false;
        let opened = self.open_work_and(work_id, |server, directory| {
            // Looked at again now that nobody else can move it: the desktop may have opened one of its own meanwhile.
            moved = server.work_id.is_some() && !server.for_phone;
            if moved {
                return Err(EngineError::Invalid(ELSEWHERE.to_owned()));
            }
            server.runs.may_start(self.programs.stopping())?;
            self.put_in_service(server, work_id.to_owned(), directory, true);
            Ok(())
        });
        match opened {
            Ok(_) => Ok(()),
            Err(_) if moved => Err(busy(ELSEWHERE)),
            Err(error) => Err(refusal(&error)),
        }
    }

    /// Opens a part for a phone's request while the desktop has none of its own open.
    fn open_part_for_phone(&self, work_id: &str, part: &str) -> Result<(), AiReply> {
        let mut state = self.state();
        if state.open.as_ref().is_some_and(|open| !open.for_phone) {
            return Err(busy(ELSEWHERE));
        }
        self.open_branch_in(&mut state, work_id, part, true)
            .map(|_| ())
            .map_err(|error| refusal(&error))
    }

    /// The desktop's own open part is never read again under its editor, which holds what she sees and may hold words that are not
    /// saved. When its file changed (the phone's last sync did, say) the desktop is told, as of any outside change, and the request
    /// goes on once the editor took it in; while she has not decided which text to keep, it waits.
    pub(crate) fn desktop_took_it_in(&self) -> Result<(), AiReply> {
        let until = Instant::now() + TAKEN_IN;
        loop {
            let (current, change) = {
                let mut state = self.state();
                let current = state.open.as_ref().is_none_or(|open| {
                    fs::read(open.path()).map_or(true, |bytes| store::hash(&bytes) == open.hash())
                });
                let change = state.open.as_mut().and_then(Open::outside_change);
                (current, change)
            };
            if current {
                return Ok(());
            }
            if let Some(change) = change {
                let state = Arc::downgrade(&self.state);
                outside::tell(&state, &self.recording, &self.events, &self.now, change);
            }
            if Instant::now() >= until {
                return Err(busy("the desktop has not taken in a change to the part"));
            }
            std::thread::sleep(LOOK_AGAIN);
        }
    }

    pub(crate) fn what_is_open(&self, work_id: &str, branch: Option<&str>) -> Here {
        let server = lock(&self.server);
        let state = self.state();
        let open = state.open.as_ref();
        let asked = open.filter(|open| {
            open.work_id() == work_id && branch.is_none_or(|part| open.branch_id() == part)
        });
        let served = server.work_id.as_deref();
        Here {
            served: served == Some(work_id) && server.vivarium.is_some(),
            open: asked.is_some(),
            desktops: asked.is_some_and(|open| !open.for_phone),
            whole_work: branch.is_none(),
            typing: state.store.typed_within(TYPING),
            elsewhere: (!server.for_phone && served.is_some_and(|served| served != work_id))
                || open.is_some_and(|open| !open.for_phone && asked.is_none()),
        }
    }

    /// The word for a request that could not be carried out: it waits when the desktop opened something else, or closed the work,
    /// meanwhile.
    pub(crate) fn refusal_here(
        &self,
        error: &EngineError,
        work_id: &str,
        branch: Option<&str>,
    ) -> AiReply {
        let served = lock(&self.server).work_id.as_deref() == Some(work_id);
        if !served || self.what_is_open(work_id, branch).elsewhere {
            return busy(ELSEWHERE);
        }
        refusal(error)
    }

    /// The conversations of a work as they are saved, read without opening it: reading them moves nobody.
    fn read_conversations(&self, work_id: &str) -> Result<Vec<Conversation>, EngineError> {
        let work = self.work(work_id)?;
        if work != self.root()?.join(work_id) {
            return Err(EngineError::NotFound(work_id.to_owned()));
        }
        let work = store::Directory::open(&work)?;
        let answering = self.answering(work_id);
        Ok(chat::list(&work, answering.as_deref())?)
    }

    /// The conversation of the work a reply is being written for now.
    pub(crate) fn answering(&self, work_id: &str) -> Option<String> {
        let server = lock(&self.server);
        server
            .runs
            .active_conversation()
            .filter(|_| server.work_id.as_deref() == Some(work_id))
            .map(str::to_owned)
    }

    fn saved_conversation(&self, work_id: &str, id: &str) -> Result<Conversation, AiReply> {
        self.read_conversations(work_id)
            .map_err(|error| refusal(&error))?
            .into_iter()
            .find(|conversation| conversation.id == id)
            .ok_or_else(|| AiReply::refused("notFound"))
    }

    pub(crate) fn phone_conversations(&self, work_id: &str) -> AiReply {
        match self.read_conversations(work_id) {
            Ok(items) => {
                json(&items).map_or_else(|reply| reply, |items| AiReply::Conversations { items })
            }
            Err(error) => refusal(&error),
        }
    }

    fn phone_send(
        &self,
        context: &AiContext<'_>,
        id: &str,
        work_id: &str,
        mut request: ChatRequest,
    ) -> AiReply {
        let _starting = guard(&self.phone_ai.starting);
        if let Some(started) = seen(context.folder, id) {
            return AiReply::Started {
                conversation_id: started,
                repeated: true,
            };
        }
        let branch = match self.branch_of(work_id, &request) {
            Ok(branch) => branch,
            Err(reply) => return reply,
        };
        if let Err(reply) = self.serving(work_id, branch.as_deref(), true) {
            return reply;
        }
        let started = match &mut request {
            ChatRequest::Send {
                selection: Some(selection),
                ..
            } => self.found_here(selection),
            _ => Ok(()),
        }
        .and_then(|()| self.start_chat(work_id.to_owned(), request));
        match started {
            Ok(conversation_id) => {
                remember(context.folder, id, &conversation_id);
                AiReply::Started {
                    conversation_id,
                    repeated: false,
                }
            }
            Err(error) => self.refusal_here(&error, work_id, branch.as_deref()),
        }
    }

    /// Finds a passage the phone sent in the part open here.
    pub(crate) fn found_here(&self, selection: &mut ReviewSelection) -> Result<(), EngineError> {
        selection.ranges = self
            .state()
            .open
            .as_ref()
            .and_then(|open| renamed(open, selection, Names::Editor))
            .ok_or(EngineError::ExternalEditConflict)?;
        Ok(())
    }

    /// The part a chat request is about: the one it names, or the one its conversation was last about.
    fn branch_of(&self, work_id: &str, request: &ChatRequest) -> Result<Option<String>, AiReply> {
        match request {
            ChatRequest::Send { branch_id, .. } => Ok(branch_id.clone()),
            ChatRequest::Retry {
                conversation_id, ..
            } => Ok(self
                .saved_conversation(work_id, conversation_id)?
                .turns
                .last()
                .and_then(|turn| turn.part().map(str::to_owned))),
        }
    }

    /// Waits a few seconds for news of the run a request follows.
    fn wait_for_news(&self, call: &AiCall) {
        match call {
            AiCall::Watch {
                work_id,
                conversation_id,
                seen,
            } => {
                if self.answering(work_id).as_deref() != Some(conversation_id) {
                    return;
                }
                let _ = self.phone_ai.news.wait_timeout_while(
                    guard(&self.phone_ai.runs),
                    WATCH,
                    |runs| {
                        runs.get(conversation_id)
                            .is_some_and(|run| run.version <= *seen)
                    },
                );
            }
            AiCall::Attribution {
                work_id,
                document,
                seen,
            } => self.phone_ai.attributions.wait(work_id, document, *seen),
            _ => {}
        }
    }

    /// How a conversation stands: with the words of its reply so far while the Mac writes one, whoever asked for it, and as saved
    /// when it does not, for she may have gone on with it or decided on its proposals since.
    fn phone_watch(&self, work_id: &str, conversation_id: &str, seen: u64) -> AiReply {
        let answering = self.answering(work_id).as_deref() == Some(conversation_id);
        let (version, live) = {
            let runs = guard(&self.phone_ai.runs);
            let run = runs.get(conversation_id);
            (
                run.map_or(seen + 1, |run| run.version),
                run.filter(|run| answering && !run.done)
                    .map(|run| run.conversation.clone()),
            )
        };
        let conversation = match live.map_or_else(
            || self.saved_conversation(work_id, conversation_id),
            Ok::<_, AiReply>,
        ) {
            Ok(conversation) => conversation,
            Err(reply) => return reply,
        };
        let done = !being_written(&conversation);
        json(&conversation).map_or_else(
            |reply| reply,
            |conversation| AiReply::Progress {
                version,
                conversation,
                done,
            },
        )
    }

    fn phone_decide(
        &self,
        work_id: &str,
        conversation_id: &str,
        proposal_id: &str,
        action: ChatAction,
    ) -> AiReply {
        if let Err(reply) = self.serving(work_id, None, false) {
            return reply;
        }
        match self.decide_chat(work_id, conversation_id, proposal_id, action) {
            Ok(conversation) => json(&conversation).map_or_else(
                |reply| reply,
                |conversation| AiReply::Conversation { conversation },
            ),
            Err(error) => refusal(&error),
        }
    }

    fn phone_undo(&self, work_id: &str, conversation_id: String, proposal_id: &str) -> AiReply {
        if let Err(reply) = self.serving(work_id, None, false) {
            return reply;
        }
        let scope = UndoScope::Chat {
            conversation_id: conversation_id.clone(),
        };
        match self.undo_proposal(work_id, scope, proposal_id) {
            Ok(()) => self.serve_talk(AiCall::Conversation {
                work_id: work_id.to_owned(),
                conversation_id,
            }),
            Err(error) => refusal(&error),
        }
    }

    fn phone_draft(
        &self,
        context: &AiContext<'_>,
        id: &str,
        (work_id, branch_id): (&str, &str),
        mut action: DraftAction,
        anchor: Option<DraftAnchor>,
    ) -> AiReply {
        let starts = matches!(
            action,
            DraftAction::Request { .. } | DraftAction::Again { .. }
        );
        let _starting = guard(&self.phone_ai.starting);
        if starts && let Some(started) = seen(context.folder, id) {
            return AiReply::Started {
                conversation_id: started,
                repeated: true,
            };
        }
        if let Err(reply) = self.serving(work_id, Some(branch_id), starts) {
            return reply;
        }
        let placed = match (&mut action, anchor) {
            (DraftAction::Request { cursor, .. }, Some(anchor)) => self
                .state()
                .open
                .as_ref()
                .ok_or(EngineError::ExternalEditConflict)
                .and_then(|open| anchor.locate(open))
                .map(|here| *cursor = here),
            _ => Ok(()),
        };
        match placed.and_then(|()| self.draft_action(work_id, branch_id, action)) {
            Ok(state) => {
                if starts {
                    remember(context.folder, id, "draft");
                }
                json(&state).map_or_else(|reply| reply, |state| AiReply::Draft { state })
            }
            Err(error) => self.refusal_here(&error, work_id, Some(branch_id)),
        }
    }
}
