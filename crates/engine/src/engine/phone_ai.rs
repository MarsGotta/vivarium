//! The Mac's editorial team, run for a paired phone: the Mac's half (`serve_phone_ai`, which opens the part on the Mac's own copy and
//! starts the very runs the desktop starts) and the phone's half (the queue of what she asked while the Mac was away, and the
//! steps that send it).
//!
//! Nothing here applies model text. A run proposes, as on the desktop; the phone shows each proposal with the exact text it would
//! write; and the author's decision is carried out by the engine's own `decide_chat` or `draft_action`, whose result reaches the
//! phone by the next sync. The phone's request never puts the author's text on a command line: it reaches the run through the same
//! channels the desktop chat uses.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::sync::{Arc, Condvar, Mutex, PoisonError};
use std::time::Duration;

use serde::{Deserialize, Serialize};

use super::chat::ChatTap;
use super::{DraftAction, Engine, lock};
use crate::ai::chat::{ChatAction, ChatRequest, ChatStage, Conversation};
use crate::error::EngineError;
use crate::hub::{ClientError, Identity, MacTarget, Session};
use crate::mac_ai::{AiCall, AiContext, AiReply};
use crate::store;

/// How long a `Watch` waits on the Mac for news.
pub(super) const WATCH: Duration = Duration::from_secs(6);
/// How long after the editor last said the author was typing the Mac's part is hers and a phone's request waits.
const TYPING: Duration = Duration::from_secs(30);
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
    /// The canon attributions the Mac runs for phones.
    pub(super) attributions: super::phone_entries::Attributions,
}

struct Followed {
    version: u64,
    conversation: Conversation,
    done: bool,
}

pub(super) fn guard<T>(mutex: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

impl PhoneAi {
    /// A conversation changed: the news a `Watch` waits for.
    fn publish(&self, conversation: &Conversation) {
        let done = conversation
            .turns
            .last()
            .is_none_or(|turn| turn.stage != ChatStage::Thinking);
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
struct Here {
    /// The work is the one served.
    served: bool,
    /// The part asked for is the open one.
    open: bool,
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

/// The word the phone is told for a refusal, and what the engine said.
pub(super) fn refusal(error: &EngineError) -> AiReply {
    let reason = match error {
        EngineError::NotASpace => "noSpace",
        EngineError::NotFound(_) => "notFound",
        EngineError::ExternalEditConflict | EngineError::StaleComment => "stale",
        EngineError::Locked => "locked",
        EngineError::Invalid(why)
            if why.contains("another editorial run")
                || why.contains("still being written")
                || why.contains("run is already active") =>
        {
            "busy"
        }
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
        let _ = fs::rename(&temporary, folder.join(SEEN));
    }
}

// ---------------------------------------------------------------------------------------------------------------------
// The Mac
// ---------------------------------------------------------------------------------------------------------------------

impl Engine {
    /// Answers one request of a phone for the Mac's editorial team.
    #[must_use]
    pub fn serve_phone_ai(&self, context: &AiContext<'_>, call: AiCall) -> AiReply {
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
            AiCall::Conversations { work_id } => self.phone_conversations(&work_id),
            AiCall::Conversation {
                work_id,
                conversation_id,
            } => self.phone_conversation(&work_id, &conversation_id),
            AiCall::Decide {
                work_id,
                conversation_id,
                proposal_id,
                action,
            } => self.phone_decide(&work_id, &conversation_id, &proposal_id, action),
            AiCall::Stop {
                work_id,
                conversation_id,
            } => self.phone_stop(&work_id, &conversation_id),
            AiCall::Draft {
                id,
                work_id,
                branch_id,
                action,
            } => self.phone_draft(context, &id, &work_id, &branch_id, action),
            AiCall::DraftState { work_id, branch_id } => {
                self.phone_draft_state(&work_id, &branch_id)
            }
            AiCall::DiscussTree {
                draft, question, ..
            } => self.phone_discuss_tree(*draft, question),
            entry @ (AiCall::Polish { .. }
            | AiCall::Attribute { .. }
            | AiCall::Attribution { .. }
            | AiCall::DecideLine { .. }
            | AiCall::RecordTree { .. }
            | AiCall::Record { .. }
            | AiCall::Models { .. }
            | AiCall::Spelling { .. }) => self.serve_entry(context, entry),
        }
    }

    fn phone_conversation(&self, work_id: &str, conversation_id: &str) -> AiReply {
        match self.saved_conversation(work_id, conversation_id) {
            Ok(conversation) => json(&conversation).map_or_else(
                |reply| reply,
                |conversation| AiReply::Conversation { conversation },
            ),
            Err(reply) => reply,
        }
    }

    fn phone_stop(&self, work_id: &str, conversation_id: &str) -> AiReply {
        if let Err(reply) = self.serving(work_id, None, false) {
            return reply;
        }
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
    /// The author is never moved from a part she is typing in: then the request waits (`busy`). Nothing is opened for a request
    /// while another run is under way when it would start one.
    pub(super) fn serving(
        &self,
        work_id: &str,
        branch: Option<&str>,
        starts: bool,
    ) -> Result<(), AiReply> {
        let here = self.what_is_open(work_id, branch);
        // The engine has one open work and one open part, and the desktop's save, autosave and proposals act on them: a phone request
        // never moves them. While the desktop holds another work or part, the request waits.
        if here.elsewhere {
            return Err(busy("the desktop has another part open"));
        }
        if here.typing && !here.undisturbed() {
            return Err(busy("the author is typing"));
        }
        if starts && lock(&self.server).agent_active() {
            return Err(busy("a run is under way"));
        }
        self.open_for(work_id, branch, &here)
            .map_err(|error| refusal(&error))
    }

    /// Opens the work, and the part read again from its file (the sync may have changed it) unless she is typing in it now.
    fn open_for(
        &self,
        work_id: &str,
        branch: Option<&str>,
        here: &Here,
    ) -> Result<(), EngineError> {
        if !here.served {
            self.open_work(work_id)?;
            self.serve_work(work_id);
        }
        match branch {
            Some(part) if !(here.typing && here.open) => {
                self.open_branch(work_id, part).map(|_| ())
            }
            _ => Ok(()),
        }
    }

    fn what_is_open(&self, work_id: &str, branch: Option<&str>) -> Here {
        let server = lock(&self.server);
        let state = lock(&self.state);
        Here {
            served: server.work_id.as_deref() == Some(work_id) && server.vivarium.is_some(),
            open: state.open.as_ref().is_some_and(|open| {
                open.work_id == work_id && branch.is_none_or(|part| open.branch_id == part)
            }),
            whole_work: branch.is_none(),
            typing: state.store.typed_within(TYPING),
            elsewhere: server
                .work_id
                .as_deref()
                .is_some_and(|served| served != work_id)
                || state.open.as_ref().is_some_and(|open| {
                    open.work_id != work_id || branch.is_some_and(|part| open.branch_id != part)
                }),
        }
    }

    fn saved_conversation(&self, work_id: &str, id: &str) -> Result<Conversation, AiReply> {
        self.serving(work_id, None, false)?;
        self.conversations(work_id)
            .map_err(|error| refusal(&error))?
            .into_iter()
            .find(|conversation| conversation.id == id)
            .ok_or_else(|| AiReply::refused("notFound"))
    }

    fn phone_conversations(&self, work_id: &str) -> AiReply {
        if let Err(reply) = self.serving(work_id, None, false) {
            return reply;
        }
        match self.conversations(work_id) {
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
        let followed = Arc::clone(&self.phone_ai);
        let tap: ChatTap =
            Arc::new(move |conversation: &Conversation| followed.publish(conversation));
        match self.start_chat_with(work_id.to_owned(), request, Some(tap)) {
            Ok(conversation_id) => {
                remember(context.folder, id, &conversation_id);
                AiReply::Started {
                    conversation_id,
                    repeated: false,
                }
            }
            Err(error) => refusal(&error),
        }
    }

    /// The part a chat request is about: the one it names, or the one its conversation was last about.
    fn branch_of(&self, work_id: &str, request: &ChatRequest) -> Result<Option<String>, AiReply> {
        match request {
            ChatRequest::Send { branch_id, .. } => Ok(Some(branch_id.clone())),
            ChatRequest::Retry {
                conversation_id, ..
            } => Ok(self
                .saved_conversation(work_id, conversation_id)?
                .turns
                .last()
                .map(|turn| turn.branch.id.clone())),
        }
    }

    fn phone_watch(&self, work_id: &str, conversation_id: &str, seen: u64) -> AiReply {
        let runs = guard(&self.phone_ai.runs);
        let (runs, _) = self
            .phone_ai
            .news
            .wait_timeout_while(runs, WATCH, |runs| {
                runs.get(conversation_id)
                    .is_some_and(|run| run.version <= seen && !run.done)
            })
            .unwrap_or_else(PoisonError::into_inner);
        if let Some(run) = runs.get(conversation_id) {
            return match json(&run.conversation) {
                Ok(conversation) => AiReply::Progress {
                    version: run.version,
                    conversation,
                    done: run.done,
                },
                Err(reply) => reply,
            };
        }
        drop(runs);
        // Nothing is followed (the Mac was closed since): the conversation as saved is what there is, and no more will come.
        match self.saved_conversation(work_id, conversation_id) {
            Ok(conversation) => json(&conversation).map_or_else(
                |reply| reply,
                |conversation| AiReply::Progress {
                    version: seen + 1,
                    conversation,
                    done: true,
                },
            ),
            Err(reply) => reply,
        }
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
            Err(error) => refusal(&error),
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
        self.sync_with_mac(identity, target, device, progress)
            .await?;
        let mut session = Session::open(identity, target).await?;
        for (index, item) in waiting.iter().enumerate() {
            let taken = self.send_queued(&root, &mut session, item).await?;
            match taken {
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
            AiReply::Refused { reason, detail } if reason == "busy" => {
                // It stays in the queue, and says why: the Mac is in use or running something.
                self.settle(
                    root,
                    &item.id,
                    Some(("waiting", &format!("busy: {detail}"))),
                )
                .map_err(unwritten)?;
                return Ok(Taken::Busy);
            }
            AiReply::Refused { reason, .. } => {
                self.settle(root, &item.id, Some(("refused", &reason)))
                    .map_err(unwritten)?;
                return Ok(Taken::Refused);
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
        if sync_first {
            self.sync_with_mac(identity, target, device, &|_| {})
                .await?;
        }
        let mut session = Session::open(identity, target).await?;
        let reply = session.ai(call).await?;
        self.keep_from_mac(&reply);
        Ok(reply)
    }
}
