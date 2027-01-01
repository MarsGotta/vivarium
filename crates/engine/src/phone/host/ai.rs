//! What a paired phone asks of its Mac's editorial team, and what the Mac answers. Claude Code and Codex never run on the phone: the
//! phone sends what the author asked, the Mac runs its team with Vivarium's tools on its own copy (the same engine paths the
//! desktop's chat and drafts use), and what comes back is read, never applied, until the author decides.
//!
//! The requests ride the hub's channel as one step each. A run's progress is read by asking again (`Watch`), which waits a few
//! seconds for news, so a phone that loses the connection loses nothing: the run goes on on the Mac and the next `Watch` finds it.
//! Every request that starts something carries the phone's own id, and the Mac answers a second request with the same id by
//! naming what the first started, so a request that was answered and lost is never run twice.

use std::path::Path;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::language::SpellingEdit;
use crate::phone::link::{ClientError, Session};
use crate::phone::records::{PhoneRecord, TreeRecord};
use crate::team::assistants::{Effort, Task};
use crate::team::chat::{ChatAction, ChatRequest, ConversationChange};
use crate::team::drafts::{Anchor as DraftAnchor, DraftAction};
use crate::team::payload::CloseDecision;
use crate::team::review::{ReadingRequest, SecondReadingRequest};
use crate::tree::draft::TreeDraft;

/// What the phone asks.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(
    tag = "type",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum AiCall {
    /// A chat message (or the retry of a failed one), with the context the desktop chat sends: the part, her selection and the
    /// panel she has open. `id` is the phone's own id for this request.
    Send {
        /// The phone's id for this request.
        id: String,
        /// The work the conversation belongs to.
        work_id: String,
        /// The message, as the desktop sends it.
        request: ChatRequest,
    },
    /// Where a conversation's run stands, once it is past `seen`; waits a few seconds for news.
    Watch {
        /// The work.
        work_id: String,
        /// The conversation.
        conversation_id: String,
        /// The last version the phone has.
        #[ts(type = "number")]
        seen: u64,
    },
    /// The conversations of a work, as saved.
    Conversations {
        /// The work.
        work_id: String,
    },
    /// «Cambiar el nombre», «Fijar arriba» or «Dejar de fijar» of a conversation, answered with the conversations as they stand.
    ChangeConversation {
        /// The work.
        work_id: String,
        /// The conversation.
        conversation_id: String,
        /// What she changes of it.
        change: ConversationChange,
    },
    /// «Eliminar…», answered with the conversations that are left.
    DeleteConversation {
        /// The work.
        work_id: String,
        /// The conversation.
        conversation_id: String,
    },
    /// «Deshacer» of the conversation deleted last, answered with the conversations as they stand.
    RestoreConversation {
        /// The work.
        work_id: String,
        /// The conversation.
        conversation_id: String,
    },
    /// One conversation, as saved.
    Conversation {
        /// The work.
        work_id: String,
        /// The conversation.
        conversation_id: String,
    },
    /// The author accepts, rejects or sets aside one proposal of a conversation: the Mac's engine writes it, as on the desktop.
    Decide {
        /// The work.
        work_id: String,
        /// The conversation.
        conversation_id: String,
        /// The proposal.
        proposal_id: String,
        /// What she decided, with the exact text she accepts.
        action: ChatAction,
    },
    /// The author takes back a card of changes she accepted, as «Deshacer» does on the desktop.
    Undo {
        /// The work.
        work_id: String,
        /// The conversation.
        conversation_id: String,
        /// The card.
        proposal_id: String,
    },
    /// Stops the reply being written.
    Stop {
        /// The work.
        work_id: String,
        /// The conversation.
        conversation_id: String,
    },
    /// A step of the draft the AI writes for a part: asking for one, again, restoring, accepting or discarding. `id` is the
    /// phone's own id for this request.
    Draft {
        /// The phone's id for this request.
        id: String,
        /// The work.
        work_id: String,
        /// The part.
        branch_id: String,
        /// What she asks of the draft.
        action: DraftAction,
        /// Where a draft she asks for goes: by its words, for she may have written on while the request waited. The phone's engine
        /// gives it.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        anchor: Option<DraftAnchor>,
    },
    /// «Que la lea la IA» asked from the phone: the Mac makes the readings over its own copy of the part, which the sync brought
    /// up to date, and what they find comes back with the next sync as comments. `id` is the phone's own id for this request.
    Read {
        /// The phone's id for this request.
        id: String,
        /// The work.
        work_id: String,
        /// The part.
        branch_id: String,
        /// The readings, the revision and the passage.
        request: Box<ReadingRequest>,
    },
    /// How the readings of a part go on the Mac, and when it was last read.
    Reading {
        /// The work.
        work_id: String,
        /// The part.
        branch_id: String,
    },
    /// «Detener»: stops the readings the phone asked for. What they left stays.
    StopReading {
        /// The work.
        work_id: String,
        /// The part.
        branch_id: String,
    },
    /// The second reading made before a part is approved, and of a draft she accepted: the Mac makes it over its own copy of the
    /// part, and the comments it leaves reach the phone with its next sync. `claude` and `codex` are what the Mac last told the
    /// phone is connected there. `id` is the phone's own id for this request.
    SecondReading {
        /// The phone's id for this request.
        id: String,
        /// The work; empty for the setting alone.
        work_id: String,
        /// Claude is connected on the Mac.
        claude: bool,
        /// Codex is connected on the Mac.
        codex: bool,
        /// What she asks of it.
        ask: SecondReadingAsk,
    },
    /// What the part's draft holds now.
    DraftState {
        /// The work.
        work_id: String,
        /// The part.
        branch_id: String,
    },
    /// A turn of the conversation that starts a new tree: the conversation and what she says. The Mac runs its own `discuss_tree`
    /// and answers with the `TreeReply`; nothing is written on the Mac. `id` is the phone's own id for this request.
    DiscussTree {
        /// The phone's id for this request.
        id: String,
        /// The conversation, as the phone keeps it.
        draft: Box<TreeDraft>,
        /// What she says.
        question: String,
    },
    /// «Pulir mi voz»: turned on or off on the Mac, as the desktop's switch does, or only read when `polish` is none. `id` is the
    /// phone's own id for this request.
    Polish {
        /// The phone's id for this request.
        id: String,
        /// What she chose, or none to read it.
        polish: Option<bool>,
    },
    /// «Atribuir con la IA»: the Mac runs its attribution of the lines nobody marks in one canon document. `id` is the phone's
    /// own id for this request.
    Attribute {
        /// The phone's id for this request.
        id: String,
        /// The work.
        work_id: String,
        /// The canon document.
        document: String,
    },
    /// Where a canon document's attribution stands on the Mac, once past `seen`; waits a few seconds for news while it runs.
    Attribution {
        /// The work.
        work_id: String,
        /// The canon document.
        document: String,
        /// The last version the phone has.
        #[ts(type = "number")]
        seen: u64,
    },
    /// The author confirms what the AI proposed of one line, or leaves the line as it is: the Mac's engine writes it.
    DecideLine {
        /// The work.
        work_id: String,
        /// The canon document.
        document: String,
        /// The line's anchor.
        line: String,
        /// What she decided, with the exact names she confirms.
        action: LineChoice,
    },
    /// The roots she accepted or discarded in the conversation that started a tree on the phone, carried once the tree's files
    /// are on the Mac: the Mac's engine writes them in the work's decision log as its own `create_tree` does. `id` is the phone's
    /// own id for it.
    RecordTree {
        /// The phone's id for this request.
        id: String,
        /// What she decided.
        record: TreeRecord,
    },
    /// Something else she did on the phone that the desktop keeps in a work's hidden files (a decision on a review card, a norm
    /// check, a word or name left alone, an alias kept): the Mac's engine writes it with the desktop's own functions. `id` is the
    /// phone's own id for it.
    Record {
        /// The phone's id for this request.
        id: String,
        /// What she did.
        record: PhoneRecord,
    },
    /// «Qué modelo hace cada tarea»: the model and the effort of one task, chosen on the Mac as its Ajustes keeps them, or only read
    /// when `choice` is none. `id` is the phone's own id for this request.
    Models {
        /// The phone's id for this request.
        id: String,
        /// What she chose, or none to read them.
        choice: Option<ModelChoice>,
    },
    /// «Ortografía y norma»: her own dictionary and the norm rules, changed on the Mac in order as its Ajustes changes them, or only
    /// read when `edits` is empty. `id` is the phone's own id for this request.
    Spelling {
        /// The phone's id for this request.
        id: String,
        /// What she changed, oldest first.
        edits: Vec<SpellingEdit>,
    },
    /// A step of «Cerrar ciclo». The proposals wait in the Mac's hidden files, which no sync carries, so every step answers with the
    /// close as the Mac holds it. `id` is the phone's own id for a step that changes something.
    Close {
        /// The phone's id for this request; empty for a step that only reads.
        id: String,
        /// The work.
        work_id: String,
        /// The part that closes.
        branch_id: String,
        /// What she asks of the close.
        step: CloseStep,
    },
}

/// What the phone asks of the second reading.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum SecondReadingAsk {
    /// What the part offers before it is approved, and how its reading goes.
    Read {
        /// The part.
        branch_id: String,
    },
    /// Has another model read the part.
    Start {
        /// The part.
        branch_id: String,
        /// Why, and by which model, as the desktop asks.
        request: SecondReadingRequest,
    },
    /// «Parar»: stops the reading of this part. What it left stays.
    Stop {
        /// The part.
        branch_id: String,
    },
    /// «Segunda lectura antes de aprobar»: turned on or off, or only read when `enabled` is none.
    Setting {
        /// What she chose.
        enabled: Option<bool>,
    },
}

/// What the author asks of the close of a part.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum CloseStep {
    /// How it stands.
    Read,
    /// «Preparar con la IA»: the Mac runs the desktop's own reading of what changed.
    Prepare,
    /// She accepts or rejects one proposal.
    Decide {
        /// The proposal.
        proposal_id: String,
        /// What she decided, as the desktop sends it.
        choice: CloseDecision,
    },
    /// «Terminar»: the Mac keeps the close's version.
    Finish,
}

/// The model and the effort the author chose for one task: none takes it back to the default, as on the desktop.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
pub struct ModelChoice {
    /// The task.
    pub task: Task,
    /// The model, or none for the default.
    pub model: Option<String>,
    /// The effort, or none for the default.
    pub effort: Option<Effort>,
}

/// What the author decides of what the AI proposed for a canon line.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum LineChoice {
    /// Writes who speaks and to whom, as the proposal she saw says.
    Confirm {
        /// Who speaks.
        speaker: Option<String>,
        /// To whom.
        addressee: Option<String>,
    },
    /// Leaves the line as it is and sets the proposal aside.
    Dismiss,
}

impl AiCall {
    /// Gives the request its id, when it is one that starts something, which the Mac remembers. Every request says here
    /// whether it is one, so that a new one cannot be left without its id.
    pub fn with_id(&mut self, new: &str) {
        match self {
            Self::Send { id, .. }
            | Self::Draft { id, .. }
            | Self::DiscussTree { id, .. }
            | Self::Read { id, .. }
            | Self::SecondReading { id, .. }
            | Self::Polish { id, .. }
            | Self::Attribute { id, .. }
            | Self::RecordTree { id, .. }
            | Self::Record { id, .. }
            | Self::Models { id, .. }
            | Self::Spelling { id, .. }
            | Self::Close { id, .. } => new.clone_into(id),
            Self::Watch { .. }
            | Self::Conversations { .. }
            | Self::ChangeConversation { .. }
            | Self::DeleteConversation { .. }
            | Self::RestoreConversation { .. }
            | Self::Conversation { .. }
            | Self::Decide { .. }
            | Self::Undo { .. }
            | Self::Stop { .. }
            | Self::Reading { .. }
            | Self::StopReading { .. }
            | Self::DraftState { .. }
            | Self::Attribution { .. }
            | Self::DecideLine { .. } => {}
        }
    }

    /// Has a request that waits name the work and the part these are now, when either moved since she asked.
    pub(crate) fn goes_to(&mut self, work: &str, part: &str) {
        match self {
            Self::Send {
                work_id,
                request: ChatRequest::Send { branch_id, .. },
                ..
            } => {
                work.clone_into(work_id);
                if let Some(branch_id) = branch_id {
                    part.clone_into(branch_id);
                }
            }
            Self::Draft {
                work_id, branch_id, ..
            }
            | Self::Read {
                work_id, branch_id, ..
            } => {
                work.clone_into(work_id);
                part.clone_into(branch_id);
            }
            Self::Attribute { work_id, .. } => work.clone_into(work_id),
            _ => {}
        }
    }

    /// The work the request is about; for a new tree, which has no folder yet, its conversation's id.
    #[must_use]
    pub fn work(&self) -> &str {
        match self {
            Self::DiscussTree { draft, .. } => &draft.id,
            Self::Send { work_id, .. }
            | Self::Watch { work_id, .. }
            | Self::Conversations { work_id }
            | Self::Conversation { work_id, .. }
            | Self::ChangeConversation { work_id, .. }
            | Self::DeleteConversation { work_id, .. }
            | Self::RestoreConversation { work_id, .. }
            | Self::Decide { work_id, .. }
            | Self::Undo { work_id, .. }
            | Self::Stop { work_id, .. }
            | Self::Draft { work_id, .. }
            | Self::DraftState { work_id, .. } => work_id,
            Self::SecondReading { work_id, .. } => work_id,
            Self::Read { work_id, .. }
            | Self::Reading { work_id, .. }
            | Self::StopReading { work_id, .. } => work_id,
            Self::Attribute { work_id, .. }
            | Self::Attribution { work_id, .. }
            | Self::DecideLine { work_id, .. }
            | Self::Close { work_id, .. } => work_id,
            Self::RecordTree { record, .. } => &record.work_id,
            // A record names its work inside it; the queue never holds one.
            Self::Record { .. } => "",
            // The voice belongs to the author space, not to a work.
            Self::Polish { .. } => "",
            // So do the models of the tasks and her dictionary.
            Self::Models { .. } | Self::Spelling { .. } => "",
        }
    }
}

/// What the Mac answers. Each payload is the desktop's own JSON for it, typed in `ui/src/engine/bindings.ts`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum AiReply {
    /// A run started, or the request was already known and this is what it started.
    #[serde(rename_all = "camelCase")]
    Started {
        /// The conversation the run writes in (`draft` for a draft).
        conversation_id: String,
        /// The Mac had this request already and started nothing new.
        repeated: bool,
    },
    /// Where a run stands: `conversation` as it is now, `version` to ask past, `done` when no more will come.
    #[serde(rename_all = "camelCase")]
    Progress {
        /// Grows with each change.
        #[ts(type = "number")]
        version: u64,
        /// The `Conversation`.
        #[ts(type = "Conversation")]
        conversation: serde_json::Value,
        /// The run ended.
        done: bool,
    },
    /// The `Conversation[]` of the work.
    #[serde(rename_all = "camelCase")]
    Conversations {
        /// The conversations.
        #[ts(type = "Array<Conversation>")]
        items: serde_json::Value,
    },
    /// One `Conversation`, as saved or as a decision left it.
    #[serde(rename_all = "camelCase")]
    Conversation {
        /// The conversation.
        #[ts(type = "Conversation")]
        conversation: serde_json::Value,
    },
    /// The reply to a stop.
    Stopped,
    /// The second reading as the Mac has it.
    #[serde(rename_all = "camelCase")]
    SecondReading {
        /// «Segunda lectura antes de aprobar» is on.
        enabled: bool,
        /// The `SecondReadingState` of the part; null when only the setting was asked.
        #[ts(type = "SecondReadingState | null")]
        offer: serde_json::Value,
        /// The `SecondReadingRun`, or null when this Mac made none since it opened.
        #[ts(type = "SecondReadingRun | null")]
        run: serde_json::Value,
    },
    /// The `DraftState` of a part.
    #[serde(rename_all = "camelCase")]
    Draft {
        /// The state.
        #[ts(type = "DraftState")]
        state: serde_json::Value,
    },
    /// How the readings of a part go.
    #[serde(rename_all = "camelCase")]
    Reading {
        /// The Mac is reading the part now.
        running: bool,
        /// The ids of the readings asked for, in order; empty when this Mac was not asked since it opened.
        asked: Vec<String>,
        /// The latest `ReviewProgress` of each reading that has started.
        #[ts(type = "Array<ReviewProgress>")]
        progress: serde_json::Value,
        /// The `LastReading` of the whole part, or null when it never was read.
        #[ts(type = "LastReading | null")]
        last: serde_json::Value,
        /// The models that draft and chat: a reading by one of them is read by who writes.
        #[ts(type = "Array<Model>")]
        writers: serde_json::Value,
    },
    /// The `TreeReply` to a turn of a new tree's conversation.
    #[serde(rename_all = "camelCase")]
    Tree {
        /// The reply.
        #[ts(type = "TreeReply")]
        reply: serde_json::Value,
    },
    /// «Pulir mi voz» as the Mac keeps it now.
    #[serde(rename_all = "camelCase")]
    Polish {
        /// Whether it is on.
        polish: bool,
        /// The `VoicePending[]` the closes left undecided: they wait in the Mac's hidden files, which no sync carries, so the
        /// answer brings them.
        #[serde(default)]
        #[ts(type = "Array<VoicePending>")]
        pending: serde_json::Value,
    },
    /// A canon document as the Mac reads it, with what the AI proposed beside its lines: that waits in the Mac's hidden files,
    /// which no sync carries, so the answer brings it.
    #[serde(rename_all = "camelCase")]
    Attribution {
        /// Grows when a run starts or ends.
        #[ts(type = "number")]
        version: u64,
        /// An attribution of the document runs now.
        running: bool,
        /// How the last one ended (`ReviewStage`), when one ended since the Mac opened.
        #[ts(type = "ReviewStage | null")]
        stage: Option<serde_json::Value>,
        /// The `CanonDocumentView`.
        #[ts(type = "CanonDocumentView")]
        view: serde_json::Value,
    },
    /// The decisions of a tree are in the Mac's record: written now, or already (`repeated`).
    #[serde(rename_all = "camelCase")]
    Recorded {
        /// The Mac had them already and wrote nothing.
        repeated: bool,
    },
    /// The `TaskRoute[]` of «Qué modelo hace cada tarea» as the Mac keeps them now: they live in the Mac's own settings, which no
    /// sync carries, and depend on whether Codex is connected there.
    #[serde(rename_all = "camelCase")]
    Models {
        /// The routes.
        #[ts(type = "Array<TaskRoute>")]
        routes: serde_json::Value,
        /// The `ModelCatalogue` of this Mac; null from a Mac from before.
        #[serde(default)]
        #[ts(type = "ModelCatalogue | null")]
        catalogue: serde_json::Value,
    },
    /// The `SpellingSettings` the Mac keeps now: her own dictionary and the norm rules, which live in the Mac's own settings.
    #[serde(rename_all = "camelCase")]
    Spelling {
        /// The settings.
        #[ts(type = "SpellingSettings")]
        settings: serde_json::Value,
    },
    /// The close of a part as the Mac holds it now.
    #[serde(rename_all = "camelCase")]
    Close {
        /// The Mac's team is preparing it.
        running: bool,
        /// How the last preparation a phone asked for ended (`ReviewStage`), when one ended since the Mac opened.
        #[ts(type = "ReviewStage | null")]
        stage: Option<serde_json::Value>,
        /// The `CycleClose`.
        #[ts(type = "CycleClose")]
        close: serde_json::Value,
    },
    /// The Mac does not do it: `noSpace`, `busy`, `notFound`, `stale`, `invalid` or `bad`.
    #[serde(rename_all = "camelCase")]
    Refused {
        /// The reason, a word.
        reason: String,
        /// What the engine said, for a log and never for the author's eyes.
        detail: String,
    },
}

impl AiReply {
    /// A refusal with its reason.
    #[must_use]
    pub fn refused(reason: &str) -> Self {
        Self::Refused {
            reason: reason.to_owned(),
            detail: String::new(),
        }
    }
}

/// The name the editorial team's steps go by on the channel.
pub(crate) const CHANNEL: &str = "ai";

/// How long the Mac gets to answer a step of its editorial team: it may open a part first.
const ANSWER: Duration = Duration::from_secs(30);
/// How long a `Watch` is given: the Mac holds it for a few seconds before it says nothing changed.
const WATCH_ANSWER: Duration = Duration::from_secs(20);
/// How long a turn of a new tree's conversation is given: the Mac answers once Claude has, which may take two minutes.
const TREE_ANSWER: Duration = Duration::from_secs(150);

impl Session {
    /// Asks the Mac's editorial team one step. `Watch` waits on the Mac for news, so it gets more patience than the rest.
    ///
    /// # Errors
    /// When the connection breaks, or the Mac does not know the request.
    pub async fn ai(&mut self, call: AiCall) -> Result<AiReply, ClientError> {
        let patience = match call {
            AiCall::Watch { .. } => WATCH_ANSWER,
            AiCall::DiscussTree { .. } => TREE_ANSWER,
            _ => ANSWER,
        };
        self.say(CHANNEL, &call, patience).await
    }
}

/// Where a request comes from, which the Mac needs to answer it.
pub struct AiContext<'a> {
    /// The hub's own folder, where the Mac remembers the requests it has started.
    pub folder: &'a Path,
    /// The name the phone gave itself.
    pub device: &'a str,
    /// The id of the author space the phone holds; none when it has not met the Mac's.
    pub space: Option<&'a str>,
}
