//! Chat commands, their store transactions and the connection to the open work.

use vivarium_core::{CommentProse, CommentSpan};

use crate::base::error::EngineError;
use crate::base::random;
use crate::store::Directory;
use crate::store::review::Sidecar;
use crate::team::chat::selection::ChatAnchor;
use crate::team::chat::{ChatBranch, ChatStage, ChatTurn, Conversation};
use crate::team::closing::Record;
use crate::team::payload::ReviewSelection;
use crate::writing::open_part::Open;

/// A conversation the author deleted, kept in memory while she may take it back.
pub(crate) struct DeletedChat {
    pub(crate) work: String,
    pub(crate) id: String,
    pub(crate) path: std::path::PathBuf,
    pub(crate) bytes: Vec<u8>,
}

/// The longest name a conversation takes, in characters.
pub(crate) const NAME: usize = 120;

/// The name on one line, or why it cannot be one.
pub(crate) fn named(title: &str) -> Result<String, EngineError> {
    let title = title.split_whitespace().collect::<Vec<_>>().join(" ");
    if title.is_empty() || title.chars().count() > NAME {
        return Err(EngineError::Invalid(
            "a conversation needs a name of one line".to_owned(),
        ));
    }
    Ok(title)
}

pub(crate) fn new_turn(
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

pub(crate) fn conversation_for(
    work: &Directory,
    id: Option<String>,
    question: &str,
    now: &str,
) -> Result<(Sidecar, Conversation), EngineError> {
    if let Some(id) = id {
        let file = crate::team::chat::file(work, &id)?;
        let conversation = load(&file, &id)?;
        return Ok((file, conversation));
    }
    let id = random::uuid()?;
    let file = crate::team::chat::file(work, &id)?;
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

pub(crate) fn selected_quote(
    open: &Open,
    selection: &ReviewSelection,
) -> Result<(String, ChatAnchor), EngineError> {
    let spans = selection
        .ranges
        .iter()
        .cloned()
        .map(CommentSpan::from)
        .collect::<Vec<_>>();
    let prose = CommentProse::new(open.document());
    if selection.revision != open.hash() {
        return Err(EngineError::ExternalEditConflict);
    }
    ChatAnchor::capture(&prose, &spans).ok_or_else(missing_turn)
}

pub(crate) fn retry(work: &Directory, id: &str) -> Result<(Sidecar, Conversation), EngineError> {
    let file = crate::team::chat::file(work, id)?;
    let mut conversation = load(&file, id)?;
    let turn = conversation
        .turns
        .last_mut()
        .filter(|turn| turn.stage != ChatStage::Done)
        .ok_or_else(missing_turn)?;
    turn.follow(&crate::team::chat::moves(work));
    turn.id = random::uuid()?;
    turn.stage = ChatStage::Thinking;
    turn.reset_at = None;
    Ok((file, conversation))
}

pub(crate) fn load(file: &Sidecar, id: &str) -> Result<Conversation, EngineError> {
    file.decode::<Conversation>()?
        .filter(|conversation| conversation.id == id && conversation.version == 1)
        .ok_or_else(|| EngineError::NotFound(id.to_owned()))
}

pub(crate) fn missing_turn() -> EngineError {
    EngineError::Invalid("the chat question or selection is no longer available".to_owned())
}

pub(crate) fn unchanged_turn<'a>(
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

/// Whether the accepted proposal can open again where it was decided; nothing is written.
pub(crate) fn can_reopen(
    work: &Directory,
    scope: &crate::team::chat::UndoScope,
    proposal_id: &str,
) -> Result<(), EngineError> {
    match scope {
        crate::team::chat::UndoScope::Chat { conversation_id } => {
            let file = crate::team::chat::file(work, conversation_id)?;
            load(&file, conversation_id)?
                .reopen(proposal_id)
                .map(|_| ())
                .ok_or_else(missing_turn)
        }
        crate::team::chat::UndoScope::Close { branch_id } => {
            Record::read(work, branch_id)?.can_reopen(proposal_id)
        }
    }
}
