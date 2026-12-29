//! The Mac's editorial team, run for a paired phone: the Mac's half (`serve_phone_ai`, which opens the part on the Mac's own copy and
//! starts the very runs the desktop starts) and the phone's half (the queue of what she asked while the Mac was away, and the
//! steps that send it).
//!
//! Nothing here applies model text. A run proposes, as on the desktop; the phone shows each proposal with the exact text it would
//! write; and the author's decision is carried out by the engine's own `decide_chat` or `draft_action`, whose result reaches the
//! phone by the next sync. The phone's request never puts the author's text on a command line: it reaches the run through the same
//! channels the desktop chat uses.

use crate::trouble_log::Heeded;
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Condvar, Mutex, PoisonError};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

use super::{DraftAction, Engine, lock, outside};
use crate::ai::chat::{ChatAction, ChatRequest, ChatStage, Conversation};
use crate::error::EngineError;
use crate::hub::{ClientError, Identity, MacTarget, Session};
use crate::mac_ai::{AiCall, AiContext, AiReply};
use crate::store;

/// How long a `Watch` waits on the Mac for news.
pub(super) const WATCH: Duration = Duration::from_secs(6);
/// How long after the editor last said the author was typing the Mac's part is hers and a phone's request waits.
const TYPING: Duration = Duration::from_secs(30);
/// How long the desktop's editor is given to take a change to its own open part before a phone's request about it waits.
const TAKEN_IN: Duration = Duration::from_secs(2);
const LOOK_AGAIN: Duration = Duration::from_millis(50);
/// Why a request waits while the desktop is somewhere else.
const ELSEWHERE: &str = "the desktop has another part open";
/// How many requests the Mac remembers having started.
const REMEMBERED: usize = 500;
/// How many runs the Mac keeps the last news of.
const RUNS: usize = 24;
/// The most the phone keeps waiting for its Mac.
const QUEUED: usize = 50;
/// The most characters of what she wrote the queue shows.
const SHOWN: usize = 160;

/// The Mac's memory of the runs it follows for phones, shared by every clone of the engine.
#[derive(Default)]
pub(crate) struct PhoneAi {
    runs: Mutex<BTreeMap<String, Followed>>,
    news: Condvar,
    /// Held while a request that starts a run is answered, so that the same request never starts two.
    pub(super) starting: Mutex<()>,
    /// Held while the phone's queue is read and written.
    queue: Mutex<()>,
    /// Held across a flush of the phone's queue, so that two never send the same request.
    flushing: tokio::sync::Mutex<()>,
    /// Held across a sync of the phone, so that the ones the app starts and the ones a request starts go one after the other.
    pub(super) syncing: tokio::sync::Mutex<()>,
    /// How many things the syncs of this phone brought from its Mac (`Engine::arrivals`).
    arrivals: AtomicU64,
    /// The canon attributions the Mac runs for phones.
    pub(super) attributions: super::phone_entries::Attributions,
    /// The proposals for a folder being brought in that the Mac runs for phones.
    pub(super) proposals: super::phone_bring_in::Proposals,
    /// The readings the Mac makes for phones.
    pub(super) readings: super::phone_readings::Readings,
    /// What the phone's syncs brought from outside and she was not told yet.
    pub(super) arrived: Mutex<super::phone_arrived::Arrivals>,
}

struct Followed {
    version: u64,
    conversation: Conversation,
    done: bool,
}

pub(super) fn guard<T>(mutex: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Whether the last reply of a conversation is still being written.
fn being_written(conversation: &Conversation) -> bool {
    conversation
        .turns
        .last()
        .is_some_and(|turn| turn.stage == ChatStage::Thinking)
}

impl PhoneAi {
    /// A conversation changed: the news a `Watch` waits for.
    pub(super) fn publish(&self, conversation: &Conversation) {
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
}

/// The Mac is in use; the phone's request waits.
fn busy(why: &str) -> AiReply {
    AiReply::Refused {
        reason: "busy".to_owned(),
        detail: why.to_owned(),
    }
}

/// What the Mac's engine holds open now, as far as a request is concerned.
pub(super) struct Here {
    /// The work is the one served.
    served: bool,
    /// The part asked for is the open one.
    open: bool,
    /// The part asked for is the one the desktop itself has open.
    pub(super) desktops: bool,
    /// The request is about the work and no part.
    whole_work: bool,
    /// The author typed lately.
    typing: bool,
    /// The desktop serves another work, or has another part open: opening this one would move it.
    elsewhere: bool,
}

impl Here {
    /// Whether the request would leave her place as it is.
    fn undisturbed(&self) -> bool {
        self.served && (self.open || self.whole_work)
    }
}

/// How the engine says that a run is under way, for which a request waits.
const RUNNING: [&str; 4] = [
    "another editorial run",
    "still being written",
    "still preparing",
    "run is already active",
];

/// The word the phone is told for a refusal, and what the engine said.
pub(super) fn refusal(error: &EngineError) -> AiReply {
    let reason = match error {
        EngineError::NotASpace => "noSpace",
        EngineError::NotFound(_) => "notFound",
        EngineError::ExternalEditConflict | EngineError::StaleComment => "stale",
        EngineError::Locked => "locked",
        EngineError::Invalid(why) if RUNNING.iter().any(|run| why.contains(run)) => "busy",
        EngineError::Invalid(_) => "invalid",
        _ => "bad",
    };
    AiReply::Refused {
        reason: reason.to_owned(),
        detail: error.to_string(),
    }
}

pub(super) fn json<T: Serialize>(value: &T) -> Result<serde_json::Value, AiReply> {
    serde_json::to_value(value).map_err(|error| AiReply::Refused {
        reason: "bad".to_owned(),
        detail: error.to_string(),
    })
}

// ---------------------------------------------------------------------------------------------------------------------
// What the Mac remembers of the requests it started
// ---------------------------------------------------------------------------------------------------------------------

const SEEN: &str = "ai-seen.json";

pub(super) fn seen(folder: &Path, id: &str) -> Option<String> {
    let known: Vec<(String, String)> =
        serde_json::from_slice(&fs::read(folder.join(SEEN)).ok()?).ok()?;
    known
        .into_iter()
        .find(|(known, _)| known == id)
        .map(|(_, started)| started)
}

pub(super) fn remember(folder: &Path, id: &str, started: &str) {
    let mut known: Vec<(String, String)> = fs::read(folder.join(SEEN))
        .ok()
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .unwrap_or_default();
    known.push((id.to_owned(), started.to_owned()));
    if known.len() > REMEMBERED {
        known.drain(..known.len() - REMEMBERED);
    }
    let Ok(bytes) = serde_json::to_vec(&known) else {
        return;
    };
    let temporary = folder.join(format!("{SEEN}.new"));
    if fs::write(&temporary, bytes).is_ok() {
        fs::rename(&temporary, folder.join(SEEN)).noted("device", "seen-not-written");
    }
}

// ---------------------------------------------------------------------------------------------------------------------
// The Mac
// ---------------------------------------------------------------------------------------------------------------------

impl Engine {
    /// Answers one request of a phone for the Mac's editorial team.
    #[must_use]
    pub fn serve_phone_ai(&self, context: &AiContext<'_>, call: AiCall) -> AiReply {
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
            } => self.phone_draft(context, &id, &work_id, &branch_id, action),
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

    pub(super) fn phone_conversation(&self, work_id: &str, conversation_id: &str) -> AiReply {
        match self.saved_conversation(work_id, conversation_id) {
            Ok(conversation) => json(&conversation).map_or_else(
                |reply| reply,
                |conversation| AiReply::Conversation { conversation },
            ),
            Err(reply) => reply,
        }
    }

    /// Stops a reply. One that is being written is written in the work served, so nothing has to be opened to stop it.
    pub(super) fn phone_stop(&self, work_id: &str, conversation_id: &str) -> AiReply {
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
    /// a phone's request opened keeps nobody waiting, unless a run is under way in it.
    pub(super) fn serving(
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
        if (starts || !here.undisturbed()) && lock(&self.server).agent_active() {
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
        let mut state = lock(&self.state);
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
    pub(super) fn desktop_took_it_in(&self) -> Result<(), AiReply> {
        let until = Instant::now() + TAKEN_IN;
        loop {
            let (current, change) = {
                let mut state = lock(&self.state);
                let current = state.open.as_ref().is_none_or(|open| {
                    fs::read(&open.path).map_or(true, |bytes| store::hash(&bytes) == open.hash)
                });
                (current, state.outside_change())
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

    pub(super) fn what_is_open(&self, work_id: &str, branch: Option<&str>) -> Here {
        let server = lock(&self.server);
        let state = lock(&self.state);
        let open = state.open.as_ref();
        let asked = open.filter(|open| {
            open.work_id == work_id && branch.is_none_or(|part| open.branch_id == part)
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

    /// The word for a request that could not be carried out: it waits when the desktop opened something else meanwhile.
    pub(super) fn refusal_here(
        &self,
        error: &EngineError,
        work_id: &str,
        branch: Option<&str>,
    ) -> AiReply {
        if self.what_is_open(work_id, branch).elsewhere {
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
        Ok(crate::ai::chat::list(&work, answering.as_deref())?)
    }

    /// The conversation of the work a reply is being written for now.
    pub(super) fn answering(&self, work_id: &str) -> Option<String> {
        let server = lock(&self.server);
        server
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

    pub(super) fn phone_conversations(&self, work_id: &str) -> AiReply {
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
        request: ChatRequest,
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
        match self.start_chat(work_id.to_owned(), request) {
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
        let scope = crate::ai::chat::UndoScope::Chat {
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
        work_id: &str,
        branch_id: &str,
        action: DraftAction,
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
        match self.draft_action(work_id, branch_id, action) {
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

// ---------------------------------------------------------------------------------------------------------------------
// The phone: what waits for the Mac, and the steps that ask it
// ---------------------------------------------------------------------------------------------------------------------

/// What kind of request waits.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum QueuedKind {
    /// A chat message.
    Chat,
    /// A draft the author asked for.
    Draft,
    /// A turn of a new tree's conversation.
    Tree,
    /// «Pulir mi voz» turned on or off.
    Polish,
    /// An attribution of a canon document.
    Canon,
    /// The model or the effort of a task, chosen on the phone.
    Models,
    /// Her own dictionary or the norm rules, changed on the phone.
    Spelling,
}

/// Something she asked of the Mac's team that the Mac has not taken yet.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Queued {
    /// The request's own id, which the Mac knows it by.
    pub id: String,
    /// When she asked, as the engine's clock says.
    pub at: String,
    /// The work.
    pub work_id: String,
    /// The part she was in.
    pub branch_id: String,
    /// What it is.
    pub kind: QueuedKind,
    /// What she wrote, cut to a line for the queue to show.
    pub text: String,
    /// Whether the Mac still waits to be asked (`waiting`) or answered that it does not do it (`refused`).
    pub state: String,
    /// Why the Mac did not do it, when it said.
    pub reason: Option<String>,
    /// The request, as the Mac will be sent it.
    pub call: AiCall,
}

/// What a flush of the queue did.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Flushed {
    /// The requests the Mac took, with what each started.
    pub sent: Vec<FlushedOne>,
    /// How many still wait.
    pub waiting: u32,
    /// The Mac was busy and the rest wait for a later time.
    pub busy: bool,
}

/// A request the Mac took.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FlushedOne {
    /// The request's id.
    pub id: String,
    /// The conversation the Mac started it in (`draft` for a draft).
    pub conversation_id: String,
    /// The work.
    pub work_id: String,
    /// The part.
    pub branch_id: String,
}

/// What the Mac did with a queued request.
enum Taken {
    Started(FlushedOne),
    Refused,
    Busy,
}

fn unwritten(error: impl std::fmt::Display) -> super::SyncError {
    super::SyncError::Failed(error.to_string())
}

fn shown(text: &str) -> String {
    let line: String = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if line.chars().count() > SHOWN {
        let mut cut: String = line.chars().take(SHOWN).collect();
        cut.push('…');
        cut
    } else {
        line
    }
}

fn words_of(call: &AiCall) -> (QueuedKind, String) {
    match call {
        AiCall::Send {
            request: ChatRequest::Send { text, .. },
            ..
        } => (QueuedKind::Chat, shown(text)),
        AiCall::Draft {
            action: DraftAction::Request { direction, .. },
            ..
        } => (QueuedKind::Draft, shown(direction)),
        AiCall::Draft { .. } => (QueuedKind::Draft, String::new()),
        AiCall::DiscussTree { question, .. } => (QueuedKind::Tree, shown(question)),
        AiCall::Polish { .. } => (QueuedKind::Polish, String::new()),
        AiCall::Attribute { .. } => (QueuedKind::Canon, String::new()),
        AiCall::Models { .. } => (QueuedKind::Models, String::new()),
        AiCall::Spelling { .. } => (QueuedKind::Spelling, String::new()),
        _ => (QueuedKind::Chat, String::new()),
    }
}

impl Engine {
    fn phone_queue_root(&self) -> Result<std::path::PathBuf, EngineError> {
        if !self.phone {
            return Err(EngineError::Invalid("not a phone".to_owned()));
        }
        self.root()
    }

    fn read_queue(root: &Path) -> Vec<Queued> {
        serde_json::from_slice(&store::ai_queue(root)).unwrap_or_default()
    }

    fn write_queue(root: &Path, queue: &[Queued]) -> Result<(), EngineError> {
        let bytes = serde_json::to_vec_pretty(queue).map_err(|e| EngineError::Io(e.to_string()))?;
        store::set_ai_queue(root, &bytes).map_err(|e| EngineError::SaveFailed(e.to_string()))
    }

    /// What waits for the Mac's team, oldest first.
    ///
    /// # Errors
    /// When the app was not launched on a space.
    pub fn ai_queue(&self) -> Result<Vec<Queued>, EngineError> {
        let root = self.phone_queue_root()?;
        let _one = guard(&self.phone_ai.queue);
        Ok(Self::read_queue(&root))
    }

    /// Keeps a request of hers until the Mac takes it, and gives it its id. It is the author's own words and stays on the phone,
    /// outside what travels with the space.
    ///
    /// # Errors
    /// When the queue is full or cannot be written.
    pub fn ai_enqueue(&self, mut call: AiCall, branch_id: &str) -> Result<Queued, EngineError> {
        let root = self.phone_queue_root()?;
        let id = crate::random::uuid().map_err(|e| EngineError::Io(e.to_string()))?;
        call.with_id(&id);
        let (kind, text) = words_of(&call);
        let item = Queued {
            id,
            at: (self.now)(),
            work_id: call.work().to_owned(),
            branch_id: branch_id.to_owned(),
            kind,
            text,
            state: "waiting".to_owned(),
            reason: None,
            call,
        };
        let _one = guard(&self.phone_ai.queue);
        let mut queue = Self::read_queue(&root);
        if queue.len() >= QUEUED {
            return Err(EngineError::Invalid(
                "too many requests wait for the Mac".to_owned(),
            ));
        }
        queue.push(item.clone());
        Self::write_queue(&root, &queue)?;
        Ok(item)
    }

    /// Drops a request that waits, or asks the Mac again for one it refused.
    ///
    /// # Errors
    /// When the queue cannot be written.
    pub fn ai_dequeue(&self, id: &str, again: bool) -> Result<(), EngineError> {
        let root = self.phone_queue_root()?;
        let _one = guard(&self.phone_ai.queue);
        let mut queue = Self::read_queue(&root);
        if again {
            for item in queue.iter_mut().filter(|item| item.id == id) {
                "waiting".clone_into(&mut item.state);
                item.reason = None;
            }
        } else {
            queue.retain(|item| item.id != id);
        }
        Self::write_queue(&root, &queue)
    }

    fn settle(
        &self,
        root: &Path,
        id: &str,
        outcome: Option<(&str, &str)>,
    ) -> Result<(), EngineError> {
        let _one = guard(&self.phone_ai.queue);
        let mut queue = Self::read_queue(root);
        match outcome {
            None => queue.retain(|item| item.id != id),
            Some((state, reason)) => {
                for item in queue.iter_mut().filter(|item| item.id == id) {
                    state.clone_into(&mut item.state);
                    item.reason = Some(reason.to_owned());
                }
            }
        }
        Self::write_queue(root, &queue)
    }

    /// Sends what waits to the Mac, in the order it was asked: first a sync, so that the Mac works on her latest text, then each
    /// request. A request leaves the queue only when the Mac says it took it; the Mac knows a request by its id, so one whose
    /// answer was lost is asked again and never run twice. When the Mac cannot be reached everything stays.
    ///
    /// # Errors
    /// When the Mac cannot be reached or the phone cannot read or write.
    pub async fn ai_flush(
        &self,
        identity: &Identity,
        target: &MacTarget,
        device: &str,
        progress: &(dyn Fn(super::SyncProgress) + Sync),
    ) -> Result<Flushed, super::SyncError> {
        let root = self.phone_queue_root().map_err(unwritten)?;
        let _one = self.phone_ai.flushing.lock().await;
        let waiting: Vec<Queued> = self
            .ai_queue()
            .map_err(unwritten)?
            .into_iter()
            .filter(|item| item.state == "waiting")
            .collect();
        let mut report = Flushed::default();
        if waiting.is_empty() {
            return Ok(report);
        }
        let synced = self.sync_with_mac(identity, target, device, progress).await;
        self.or_all_wait(&root, &waiting, synced)?;
        let mut session = self.session(identity, target).await?;
        for (index, item) in waiting.iter().enumerate() {
            match self.send_queued(&root, &mut session, item).await? {
                Taken::Started(one) => report.sent.push(one),
                Taken::Refused => {}
                Taken::Busy => {
                    // The Mac is in use or running something: this and the rest wait for a later time.
                    report.busy = true;
                    report.waiting = u32::try_from(waiting.len() - index).unwrap_or(u32::MAX);
                    break;
                }
            }
        }
        Ok(report)
    }

    /// Lets these requests go on after the sync they need. When the Mac is there and did not take it, they wait and say why.
    fn or_all_wait<T>(
        &self,
        root: &Path,
        waiting: &[Queued],
        synced: Result<T, super::SyncError>,
    ) -> Result<(), super::SyncError> {
        if let Err(super::SyncError::Refused(reason)) = &synced {
            for item in waiting {
                self.settle(root, &item.id, Some(("waiting", reason)))
                    .map_err(unwritten)?;
            }
        }
        synced.map(|_| ())
    }

    /// Asks the Mac for one queued request and settles it in the queue by what the Mac said.
    async fn send_queued(
        &self,
        root: &Path,
        session: &mut Session,
        item: &Queued,
    ) -> Result<Taken, super::SyncError> {
        let started = match self.send_one(session, item).await? {
            AiReply::Started {
                conversation_id, ..
            } => conversation_id,
            reply @ (AiReply::Draft { .. }
            | AiReply::Polish { .. }
            | AiReply::Attribution { .. }
            | AiReply::Models { .. }
            | AiReply::Spelling { .. }) => self.taken_entry(&reply),
            AiReply::Refused { reason, detail } => {
                return self.not_taken(root, &item.id, &reason, &detail);
            }
            _ => return Err(super::SyncError::Link(ClientError::Protocol)),
        };
        self.settle(root, &item.id, None).map_err(unwritten)?;
        Ok(Taken::Started(FlushedOne {
            id: item.id.clone(),
            conversation_id: started,
            work_id: item.work_id.clone(),
            branch_id: item.branch_id.clone(),
        }))
    }

    /// Settles a request the Mac did not take: it stays in the queue and says why, and one the Mac will not do is not sent again.
    fn not_taken(
        &self,
        root: &Path,
        id: &str,
        reason: &str,
        detail: &str,
    ) -> Result<Taken, super::SyncError> {
        let busy = format!("busy: {detail}");
        let (state, why, taken) = match reason {
            // The Mac is in use or running something.
            "busy" => ("waiting", busy.as_str(), Taken::Busy),
            // The Mac opened another space since: it waits for this one.
            super::phone_space::OTHER_SPACE => ("waiting", reason, Taken::Busy),
            _ => ("refused", reason, Taken::Refused),
        };
        self.settle(root, id, Some((state, why)))
            .map_err(unwritten)?;
        Ok(taken)
    }

    /// Something came from the Mac and is on the phone: her screens show what was there before.
    pub(super) fn arrived(&self) {
        self.phone_ai.arrivals.fetch_add(1, Ordering::Relaxed);
    }

    /// How many things have come from the Mac since the app opened, by any sync: the ones the app starts, the ones a request for the
    /// Mac starts and the ones that were cut. When it is not what it was, what the screens read is old.
    #[must_use]
    pub fn arrivals(&self) -> u64 {
        self.phone_ai.arrivals.load(Ordering::Relaxed)
    }

    /// Keeps the phone from sending or syncing while this is held; nothing while it does either.
    pub(super) fn phone_is_quiet(&self) -> Option<[tokio::sync::MutexGuard<'_, ()>; 2]> {
        let sending = self.phone_ai.flushing.try_lock().ok()?;
        Some([sending, self.phone_ai.syncing.try_lock().ok()?])
    }

    /// Asks the Mac one thing that is not kept in the queue (following a run, reading conversations, deciding on a proposal),
    /// after a sync when `sync_first` is asked, so that the Mac works on her latest text.
    ///
    /// # Errors
    /// When the Mac cannot be reached or refuses the sync.
    pub async fn ask_mac(
        &self,
        identity: &Identity,
        target: &MacTarget,
        device: &str,
        call: AiCall,
        sync_first: bool,
    ) -> Result<AiReply, super::SyncError> {
        // A phone that does not know which space it holds learns it by a sync.
        if sync_first || self.linked_space().is_none() {
            self.sync_with_mac(identity, target, device, &|_| {})
                .await?;
        }
        let mut session = self.session(identity, target).await?;
        let asked = call.clone();
        let reply = session.ai(call).await?;
        self.keep_from_mac(&reply);
        self.note_hers(&asked, &reply);
        Ok(reply)
    }
}
