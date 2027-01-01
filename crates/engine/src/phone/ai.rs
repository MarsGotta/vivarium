//! The Mac's editorial team, run for a paired phone: the Mac's half (`serve_phone_ai`, which opens the part on the Mac's own copy and
//! starts the very runs the desktop starts) and the phone's half (the queue of what she asked while the Mac was away, and the
//! steps that send it).
//!
//! Nothing here applies model text. A run proposes, as on the desktop; the phone shows each proposal with the exact text it would
//! write; and the author's decision is carried out by the engine's own `decide_chat` or `draft_action`, whose result reaches the
//! phone by the next sync. The phone's request never puts the author's text on a command line: it reaches the run through the same
//! channels the desktop chat uses.

use std::fs;
use std::io;
use std::path::Path;
use std::sync::{Mutex, PoisonError};
use std::time::Duration;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::base::error::EngineError;
use crate::base::trouble_log::Heeded;
use crate::phone::host::ai::{AiCall, AiReply};
use crate::store;
use crate::store::places::moved_path;
use crate::team::chat::{ChatRequest, ChatStage, Conversation};
use crate::team::drafts::DraftAction;
use crate::team::payload::ReviewSelection;
use crate::writing::comments::CommentRange;
use crate::writing::open_part::Open;

/// How long a `Watch` waits on the Mac for news.
pub(crate) const WATCH: Duration = Duration::from_secs(6);

/// How long the desktop's editor is given to take a change to its own open part before a phone's request about it waits.
pub(crate) const TAKEN_IN: Duration = Duration::from_secs(2);

pub(crate) const LOOK_AGAIN: Duration = Duration::from_millis(50);

/// Why a request waits while the desktop is somewhere else.
pub(crate) const ELSEWHERE: &str = "the desktop has another part open";

/// How many requests the Mac remembers having started.
pub(crate) const REMEMBERED: usize = 500;

/// How many runs the Mac keeps the last news of.
pub(crate) const RUNS: usize = 24;

/// The most the phone keeps waiting for its Mac.
pub(crate) const QUEUED: usize = 50;

/// The most characters of what she wrote the queue shows.
pub(crate) const SHOWN: usize = 160;

pub(crate) struct Followed {
    pub(crate) version: u64,
    pub(crate) conversation: Conversation,
    pub(crate) done: bool,
}

pub(crate) fn guard<T>(mutex: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Whether the last reply of a conversation is still being written.
pub(crate) fn being_written(conversation: &Conversation) -> bool {
    conversation
        .turns
        .last()
        .is_some_and(|turn| turn.stage == ChatStage::Thinking)
}

/// The Mac is in use; the phone's request waits.
pub(crate) fn busy(why: &str) -> AiReply {
    AiReply::Refused {
        reason: "busy".to_owned(),
        detail: why.to_owned(),
    }
}

/// What the Mac's engine holds open now, as far as a request is concerned.
pub(crate) struct Here {
    /// The work is the one served.
    pub(crate) served: bool,
    /// The part asked for is the open one.
    pub(crate) open: bool,
    /// The part asked for is the one the desktop itself has open.
    pub(crate) desktops: bool,
    /// The request is about the work and no part.
    pub(crate) whole_work: bool,
    /// The author typed lately.
    pub(crate) typing: bool,
    /// The desktop serves another work, or has another part open: opening this one would move it.
    pub(crate) elsewhere: bool,
}

impl Here {
    /// Whether the request would leave her place as it is.
    pub(crate) fn undisturbed(&self) -> bool {
        self.served && (self.open || self.whole_work)
    }
}

/// The word the phone is told for a refusal, and what the engine said.
pub(crate) fn refusal(error: &EngineError) -> AiReply {
    AiReply::Refused {
        reason: error.phone_word().to_owned(),
        detail: error.to_string(),
    }
}

pub(crate) fn json<T: Serialize>(value: &T) -> Result<serde_json::Value, AiReply> {
    serde_json::to_value(value).map_err(|error| AiReply::Refused {
        reason: "bad".to_owned(),
        detail: error.to_string(),
    })
}

/// Whose names the paragraphs of a passage go by. An open part keeps the ones its editor gives them while the author writes, which nobody
/// else knows; whoever reads the file numbers them from the start.
#[derive(Clone, Copy)]
pub(crate) enum Names {
    /// Of a reading of the file: how a passage goes from the phone to the Mac.
    File,
    /// Of the open part.
    Editor,
}

/// The passage with its paragraphs named the other way; none when the open part is not the text she chose it in.
pub(crate) fn renamed(
    open: &Open,
    selection: &ReviewSelection,
    by: Names,
) -> Option<Vec<CommentRange>> {
    if open.hash() != selection.revision {
        return None;
    }
    let shown = open.document().as_ref();
    let file = shown.reread(shown.source().to_owned());
    let (from, to) = match by {
        Names::File => (shown, &file),
        Names::Editor => (&file, shown),
    };
    selection
        .ranges
        .iter()
        .map(|range| {
            let block = from.same_block(&range.block_id, to)?;
            Some(CommentRange {
                block_id: block.id.clone(),
                ..range.clone()
            })
        })
        .collect()
}

pub(crate) const SEEN: &str = "ai-seen.json";

pub(crate) fn seen(folder: &Path, id: &str) -> Option<String> {
    let known: Vec<(String, String)> =
        serde_json::from_slice(&fs::read(folder.join(SEEN)).ok()?).ok()?;
    known
        .into_iter()
        .find(|(known, _)| known == id)
        .map(|(_, started)| started)
}

pub(crate) fn remember(folder: &Path, id: &str, started: &str) {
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

/// What kind of request waits.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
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
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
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
    #[ts(type = "'waiting' | 'refused'")]
    pub state: String,
    /// Why the Mac did not do it, when it said.
    pub reason: Option<String>,
    /// The request, as the Mac will be sent it.
    pub call: AiCall,
}

impl Queued {
    /// Takes the place its part, or its work, has once `from` is at `to`; false when neither is what moved.
    pub(crate) fn goes_by(&mut self, from: &str, to: &str) -> bool {
        let place = format!("{}/{}", self.work_id, self.branch_id);
        let Some(now) = moved_path(&place, from, to) else {
            return false;
        };
        let Some((work, part)) = now.split_once('/') else {
            return false;
        };
        self.call.goes_to(work, part);
        work.clone_into(&mut self.work_id);
        part.clone_into(&mut self.branch_id);
        true
    }
}

/// What a flush of the queue did.
#[derive(Debug, Clone, Default, Serialize, Deserialize, TS)]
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
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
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
pub(crate) enum Taken {
    Started(FlushedOne),
    Refused,
    Busy,
}

pub(crate) fn shown(text: &str) -> String {
    let line: String = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if line.chars().count() > SHOWN {
        let mut cut: String = line.chars().take(SHOWN).collect();
        cut.push('…');
        cut
    } else {
        line
    }
}

pub(crate) fn words_of(call: &AiCall) -> (QueuedKind, String) {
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

pub(crate) fn read_queue(root: &Path) -> io::Result<Vec<Queued>> {
    store::phone_record(root, store::AI_QUEUE)
}

/// The queue about to be written over: one that cannot be read is put aside first.
pub(crate) fn queue_to_write(root: &Path) -> io::Result<Vec<Queued>> {
    store::phone_record_anew(root, store::AI_QUEUE)
}

pub(crate) fn write_queue(root: &Path, queue: &[Queued]) -> Result<(), EngineError> {
    let bytes = serde_json::to_vec_pretty(queue).map_err(|e| EngineError::Io(e.to_string()))?;
    store::set_ai_queue(root, &bytes).map_err(|e| EngineError::SaveFailed(e.to_string()))
}
