//! The chat with the team: the conversations a work keeps, what a reply is sent with and what it gives back.

mod changes;
mod citations;
mod decision;
mod documents;
mod live;
mod named_property;
mod note;
mod opens;
mod orient;
mod run;
mod saved;
mod selection;
mod slot;
mod tools;

#[cfg(test)]
pub(crate) use citations::settle as settle_citations;
pub use documents::ChatPending;
pub(crate) use documents::DocumentDecision;
pub(crate) use note::{THE_WORK, ai_name, only_part, told};
pub(crate) use run::{DraftAsk, Kept, ProseProposal, Scope, Turn, TurnRecord, start, start_draft};
pub(crate) use saved::{
    DeletedChat, can_reopen, load, missing_turn, named, new_turn, retry, unchanged_turn,
};
pub(crate) use slot::Slot;
pub(crate) use tools::{call, definitions};

use std::io;
use std::path::Path;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::base::assistants::Model;
use crate::base::trouble_log::Heeded;
use crate::roots::undo;
use crate::store::Directory;
use crate::store::review::{self, Sidecar};
use crate::team::assistants::{model_provider, name_ok};
use crate::team::chat::selection::ChatAnchor;
use crate::team::memory::SentContext;
use crate::team::payload::ReviewSelection;
use crate::team::proposals::ChangeCard;
use crate::team::tools::Receipt;
use crate::tree::Locations;

pub(crate) const FOLDER: &str = ".vivarium/conversations";

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Conversation {
    #[ts(skip)]
    pub(crate) version: u8,
    pub id: String,
    pub title: String,
    pub updated_at: String,
    /// The model the author moved this conversation to; without it, the chat task's model answers.
    #[serde(default)]
    pub model: Option<Model>,
    /// Which of that tool's models she chose: its id, or the tool's word for its own choice. A file written
    /// before has none, and an app that does not know the key reads the rest as it always did.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub model_name: Option<String>,
    /// Whether the author keeps it on top of the list.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    #[ts(as = "Option<bool>", optional)]
    pub pinned: bool,
    pub turns: Vec<ChatTurn>,
}

/// What the author changes of a conversation in the list.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum ConversationChange {
    Rename { title: String },
    Pin { pinned: bool },
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ChatTurn {
    pub id: String,
    /// The part the question is about, or none when it is about the whole work.
    #[serde(default)]
    pub branch: Option<ChatBranch>,
    pub quote: Option<String>,
    pub question: String,
    pub model: Option<String>,
    pub reading: Vec<String>,
    pub answer: String,
    pub stage: ChatStage,
    #[ts(type = "number | null")]
    pub reset_at: Option<u64>,
    pub proposals: Vec<ChatProposal>,
    /// The cards of changes the app itself would make. A key of its own: an app from before them reads the
    /// conversation as it always did, and shows none of them.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(as = "Option<Vec<ChangeCard>>", optional)]
    pub changes: Vec<ChangeCard>,
    pub branch_proposals: Vec<String>,
    #[ts(skip)]
    pub(crate) selection: Option<ReviewSelection>,
    #[ts(skip)]
    #[serde(default)]
    pub(crate) anchor: Option<ChatAnchor>,
    /// What the engine sent with this turn's question: the fixed layer's pieces and «dónde estás».
    #[serde(default)]
    pub sent: Option<SentContext>,
    /// The author asked the team to prepare itself with this question.
    #[ts(skip)]
    #[serde(default)]
    pub(crate) prepare: bool,
    /// What the message of this turn carried of the work, each file in the revision it had: the next turn
    /// sends again only what has changed since.
    #[ts(skip)]
    #[serde(default)]
    pub(crate) given: Vec<Receipt>,
    /// The words the answer quotes, each with where they are in the work, or with no place when Vivarium
    /// does not find them.
    #[serde(default)]
    #[ts(as = "Option<Vec<ChatCitation>>", optional)]
    pub citations: Vec<ChatCitation>,
    /// The place the author asked to be taken to with this question.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub opens: Option<ChatPlace>,
}

/// Words an answer quotes, and where they are.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ChatCitation {
    /// The words as the answer has them, without their quotation marks.
    pub quote: String,
    pub place: Option<ChatPlace>,
}

/// A place of the work the app can open.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ChatPlace {
    pub kind: ChatPlaceKind,
    /// The branch's or the root's id, or the document's file.
    pub id: String,
    /// What the author calls it.
    pub label: String,
    /// The words to show there, as the saved text has them.
    pub quote: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum ChatPlaceKind {
    Branch,
    Root,
    /// One of the work's own documents, such as the outline.
    Document,
}

/// What the author has on the screen when she writes: only what the app shows her, never more.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ChatScreen {
    /// The screen, in the app's own plain word for it.
    pub view: String,
    /// What is open in it: a branch's or a root's id, or a document's file.
    pub open: Option<String>,
    /// The words she has selected there, when she has not quoted them.
    pub selected: Option<String>,
    /// The first words of the paragraph the caret is in, or of the first one in sight.
    pub near: Option<String>,
}

#[derive(Debug, Copy, Clone, Serialize, Deserialize, PartialEq, Eq, TS)]
#[serde(rename_all = "camelCase")]
pub enum ChatStage {
    Thinking,
    Done,
    Stopped,
    UsageLimit,
    Disconnected,
    Error,
    IntegrityError,
    /// Claude Code started with something Vivarium did not give it, so the answer was stopped.
    LaunchRefused,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ChatBranch {
    pub id: String,
    pub label: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ChatProposal {
    pub id: String,
    pub target: String,
    pub label: String,
    pub quote: String,
    pub replacement: String,
    pub rationale: String,
    pub status: ChatDecision,
    revision: String,
    #[serde(default)]
    pub(crate) field: Option<String>,
    #[serde(default)]
    pending: Option<ChatPending>,
    /// What the card proposes: a change to a document, or a plot decision the notebook does not hold.
    #[serde(default)]
    pub kind: ChatProposalKind,
}

/// What a chat card proposes.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum ChatProposalKind {
    /// An exact replacement in a document's body or a root's field.
    #[default]
    Document,
    /// A new entry of the work's notebook: a plot decision, with the whole file as its text.
    Decision,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, TS)]
#[serde(rename_all = "camelCase")]
pub enum ChatDecision {
    Open,
    Accepted,
    Rejected,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum ChatRequest {
    Send {
        conversation_id: Option<String>,
        /// The open part the question is about, or none when it is about the whole work.
        branch_id: Option<String>,
        text: String,
        selection: Option<ReviewSelection>,
        /// Moves the conversation to this model, from this question on.
        model: Option<Model>,
        /// Which of its models, when she chose one; it goes with `model` and means nothing without it.
        #[serde(default)]
        #[ts(optional)]
        model_name: Option<String>,
        /// The panel the author has open, as the UI names it.
        panel: Option<String>,
        /// What she has on the screen.
        #[serde(default)]
        #[ts(optional)]
        screen: Option<ChatScreen>,
        /// This question is «Preparar el equipo»: the team reads her notes and proposes its identity.
        #[serde(default)]
        prepare: Option<bool>,
    },
    Retry {
        conversation_id: String,
        /// Moves the conversation to this model before the failed turn runs again.
        model: Option<Model>,
        /// Which of its models, as in `Send`.
        #[serde(default)]
        #[ts(optional)]
        model_name: Option<String>,
        /// The panel the author has open, as the UI names it.
        panel: Option<String>,
        /// What she has on the screen.
        #[serde(default)]
        #[ts(optional)]
        screen: Option<ChatScreen>,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum ChatAction {
    Accept {
        shown: Box<ChatProposal>,
        replacement: String,
    },
    /// Accepts the changes of a card that still wait, in order, with her words where she edited them.
    Apply {
        shown: Box<ChangeCard>,
        words: Vec<Option<String>>,
    },
    /// Sets the card aside, with the reason she gave when she gave one.
    Reject {
        #[serde(default)]
        reason: Option<String>,
    },
}

#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ChatUpdate {
    pub work_id: String,
    pub conversation: Conversation,
}

/// The turn being answered, as it is written: the windows already have the rest of its conversation,
/// which is neither copied nor sent again with every word.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ChatWriting {
    pub work_id: String,
    pub conversation_id: String,
    pub turn: ChatTurn,
}

impl ChatTurn {
    /// The id of the part the question is about, when it is about one.
    pub(crate) fn part(&self) -> Option<&str> {
        self.branch.as_ref().map(|branch| branch.id.as_str())
    }

    /// Calls the part the turn is about by where it is now.
    pub(crate) fn follow(&mut self, moves: &Locations) {
        if let Some(branch) = &mut self.branch {
            let now = moves.current(&branch.id).to_owned();
            branch.id = now;
        }
    }
}

impl Conversation {
    /// The conversation as the screens take it: each part called by where it is now, which the file is not written for.
    pub(crate) fn followed(mut self, moves: &Locations) -> Self {
        for turn in &mut self.turns {
            turn.follow(moves);
        }
        self
    }

    /// The card of changes called `id`.
    pub(crate) fn card(&mut self, id: &str) -> Option<&mut ChangeCard> {
        self.turns
            .iter_mut()
            .flat_map(|turn| &mut turn.changes)
            .find(|card| card.id == id)
    }

    /// The proposal called `id` of a change to a document.
    pub(crate) fn proposal(&mut self, id: &str) -> Option<&mut ChatProposal> {
        self.turns
            .iter_mut()
            .flat_map(|turn| &mut turn.proposals)
            .find(|proposal| proposal.id == id)
    }

    /// Moves the conversation to a tool, on one of its models when the name is one of them.
    pub(crate) fn move_to(&mut self, model: Model, name: Option<String>) {
        self.model = Some(model);
        self.model_name = name;
        self.model_name = self.chosen_name().map(str::to_owned);
    }

    /// The model she chose for the conversation, when the file holds a name of the tool it is on: the file
    /// is read as anything else from outside.
    pub(crate) fn chosen_name(&self) -> Option<&str> {
        let model = self.model?;
        self.model_name
            .as_deref()
            .filter(|name| name_ok(name) && model_provider(name) == model)
    }

    /// Opens an accepted proposal again, as the next revision of its id, after the author took it back.
    pub(crate) fn reopen(&mut self, id: &str) -> Option<String> {
        if let Some(card) = self.card(id) {
            return card.reopen();
        }
        let proposal = self
            .turns
            .iter_mut()
            .flat_map(|turn| turn.proposals.iter_mut())
            .find(|proposal| proposal.id == id && proposal.status == ChatDecision::Accepted)?;
        let next = undo::next_id(id);
        proposal.id.clone_from(&next);
        proposal.status = ChatDecision::Open;
        proposal.pending = None;
        Some(next)
    }
}

/// Where an accepted proposal can be taken back.
#[derive(Debug, Deserialize, TS)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum UndoScope {
    Chat { conversation_id: String },
    Close { branch_id: String },
}

pub(crate) fn file(work: &Directory, id: &str) -> io::Result<Sidecar> {
    if id.len() != 36
        || !id
            .bytes()
            .all(|byte| byte.is_ascii_hexdigit() || byte == b'-')
    {
        return Err(io::Error::other("invalid conversation id"));
    }
    // A save has the file out of its place for a moment, and the window reads holding no folder.
    review::read_whole(work, Path::new(FOLDER).join(format!("{id}.json")))
}

pub(crate) fn list(work: &Directory, active: Option<&str>) -> io::Result<Vec<Conversation>> {
    let entries = match review::list_whole(work, Path::new(FOLDER), &[work]) {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(error),
    };
    let moves = moves(work);
    let mut conversations = entries
        .into_iter()
        .filter_map(|(name, folder)| {
            let id = name.to_str().filter(|_| !folder)?.strip_suffix(".json")?;
            read_conversation(work, id, active)
        })
        .map(|conversation| conversation.followed(&moves))
        .collect::<Vec<_>>();
    // The moments, not their texts: a conversation written before is in UTC, and one written since in her own time.
    conversations.sort_by_cached_key(|conversation| {
        let moment = vivarium_core::instant_of(&conversation.updated_at);
        (std::cmp::Reverse(moment), conversation.id.clone())
    });
    Ok(conversations)
}

/// The conversation a file of the work holds, or none when it cannot be read.
pub(crate) fn stored(work: &Directory, id: &str) -> Option<Conversation> {
    read_conversation(work, id, None).map(|conversation| conversation.followed(&moves(work)))
}

/// Where the branches went since what names them was written.
pub(crate) fn moves(work: &Directory) -> Locations {
    Locations::read(work)
        .noted("chat", "moves-unread")
        .unwrap_or_default()
}

fn read_conversation(work: &Directory, id: &str, active: Option<&str>) -> Option<Conversation> {
    let mut conversation = file(work, id).ok()?.decode::<Conversation>().ok()??;
    if conversation.id != id || conversation.version != 1 {
        return None;
    }
    if let Some(turn) = conversation.turns.last_mut()
        && turn.stage == ChatStage::Thinking
        && active != Some(id)
    {
        turn.stage = ChatStage::Error;
    }
    Some(conversation)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::base::error::EngineError;
    use crate::store::{Store, read_mid_save};

    const ID: &str = "11111111-1111-4111-8111-111111111111";

    /// What `read` makes of a work's one conversation while a reply is saved in it.
    fn read_while_saved<T: Send + 'static>(
        read: impl FnOnce(&Directory) -> T + Send + 'static,
    ) -> Result<T, Box<dyn std::error::Error>> {
        let folder = tempfile::tempdir()?;
        std::fs::create_dir_all(folder.path().join(FOLDER))?;
        let held = OLD.replace(r#""id":"a""#, &format!(r#""id":"{ID}""#));
        let path = folder.path().join(FOLDER).join(format!("{ID}.json"));
        std::fs::write(path, held)?;
        let work = Directory::open(folder.path())?;
        let reader = work.clone();
        read_mid_save(
            move || read(&reader),
            || {
                let _files = review::lock_at(&work)?;
                let mut file = file(&work, ID)?;
                let mut held = file.decode::<serde_json::Value>()?.unwrap_or_default();
                held["title"] = "Nora".into();
                file.save(&mut Store::default(), &held)
                    .map_err(EngineError::from)
            },
        )
    }

    #[test]
    fn a_conversation_saved_while_they_are_listed_is_still_listed()
    -> Result<(), Box<dyn std::error::Error>> {
        let listed = read_while_saved(|work| list(work, None).map(|all| all.len()))??;
        assert_eq!(listed, 1);
        Ok(())
    }

    #[test]
    fn a_conversation_read_while_it_is_saved_is_there() -> Result<(), Box<dyn std::error::Error>> {
        assert!(read_while_saved(|work| stored(work, ID).is_some())?);
        Ok(())
    }

    type Tested = Result<(), serde_json::Error>;

    const OLD: &str =
        r#"{"version":1,"id":"a","title":"t","updatedAt":"x","model":"claude","turns":[]}"#;

    #[test]
    fn a_turn_with_keys_of_a_newer_version_is_read_without_losing_the_conversation() -> Tested {
        let newer = r#"{"version":1,"id":"a","title":"t","updatedAt":"x","somethingNew":{"a":1},
            "turns":[{"id":"u","branch":{"id":"b","label":"l"},"quote":null,"question":"q",
            "model":null,"reading":[],"answer":"a","stage":"done","resetAt":null,"proposals":[],
            "branchProposals":[],"cardsOfTheFuture":[{"kind":"other"}]}]}"#;
        let conversation: Conversation = serde_json::from_str(newer)?;
        assert_eq!(conversation.turns.len(), 1);
        assert_eq!(conversation.turns[0].answer, "a");
        Ok(())
    }

    #[test]
    fn a_file_written_before_reads_as_it_did_and_a_new_key_is_added_beside_the_tool() -> Tested {
        let mut conversation: Conversation = serde_json::from_str(OLD)?;
        assert_eq!(conversation.chosen_name(), None);
        assert!(!serde_json::to_string(&conversation)?.contains("modelName"));
        conversation.move_to(Model::Claude, Some("claude-opus-5-5".to_owned()));
        let written = serde_json::to_value(&conversation)?;
        assert_eq!(written["model"], "claude");
        assert_eq!(written["modelName"], "claude-opus-5-5");
        let read: Conversation = serde_json::from_value(written)?;
        assert_eq!(read.chosen_name(), Some("claude-opus-5-5"));
        Ok(())
    }

    #[test]
    fn a_name_of_the_other_tool_or_that_is_no_name_is_not_kept() -> Tested {
        let mut conversation: Conversation = serde_json::from_str(OLD)?;
        for name in ["gpt-6-sol", "--dangerously-skip-permissions", "two words"] {
            conversation.move_to(Model::Claude, Some(name.to_owned()));
            assert_eq!(conversation.model_name, None, "{name}");
        }
        conversation.move_to(Model::Codex, Some("gpt-6-sol".to_owned()));
        assert_eq!(conversation.chosen_name(), Some("gpt-6-sol"));
        // A file edited by hand is not believed either.
        conversation.model_name = Some("opus".to_owned());
        assert_eq!(conversation.chosen_name(), None);
        conversation.move_to(Model::Codex, None);
        assert_eq!(conversation.model_name, None);
        Ok(())
    }
}
