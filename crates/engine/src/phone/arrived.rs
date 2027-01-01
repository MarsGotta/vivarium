//! What a sync of the phone brought that she did not do there (E16): the texts of her works the Mac changed, added, moved or took
//! away. The app takes them once and tells them in a notice; what each said before is kept while the app runs, to show what changed
//! and to put it back. What she decided on the phone and the Mac wrote for her is hers, and is not told. Where each thing went is
//! told apart from that, hers or not, by a sync or by the copy.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use crate::phone::host::ai::{AiCall, AiReply, CloseStep, LineChoice};
use crate::team::chat::{ChatAction, ChatDecision, Conversation};
use crate::team::drafts::DraftAction;
use crate::team::payload::CloseDecision;
use crate::team::proposals::ChangeCard;
use crate::writing::outside_files::OutsideFile;

/// What waits to be told, what each text said before, and the paths she had the Mac write.
#[derive(Default)]
pub(crate) struct Arrivals {
    pub(crate) new: Vec<(String, OutsideFile)>,
    pub(crate) before: BTreeMap<(String, String), Option<Vec<u8>>>,
    pub(crate) hers: BTreeSet<String>,
    /// Where each thing went, as `(from, to)` in the space.
    pub(crate) moved: Vec<(String, String)>,
}

/// The work and the file inside it, when the file is a text of the author's: Markdown, not hidden and not what a folder says of
/// itself.
pub(crate) fn text_of(path: &str) -> Option<(&str, &str)> {
    let (work, inside) = path.split_once('/')?;
    let file = Path::new(inside);
    let hidden = path.split('/').any(|part| part.starts_with('.'));
    let folder = file.file_name().is_some_and(|name| name == "index.md");
    let markdown = file.extension().is_some_and(|extension| extension == "md");
    (markdown && !hidden && !folder).then_some((work, inside))
}

pub(crate) fn card_of<'a>(conversation: &'a Conversation, id: &str) -> Option<&'a ChangeCard> {
    let cards = conversation.turns.iter().flat_map(|turn| &turn.changes);
    cards.into_iter().find(|card| card.id == id)
}

/// The accepted changes of a card that write a file, by their place in it.
pub(crate) fn accepted(card: Option<&ChangeCard>) -> BTreeMap<usize, String> {
    let items = card
        .into_iter()
        .flat_map(|card| card.items.iter().enumerate());
    items
        .filter(|(_, item)| item.status == ChatDecision::Accepted)
        .filter_map(|(index, item)| Some((index, item.change.file()?.to_owned())))
        .collect()
}

/// The text the Mac wrote because she said so, when the answer to `call` says it did.
pub(crate) fn written_for_her(call: &AiCall, reply: &AiReply) -> Option<String> {
    match (call, reply) {
        (
            AiCall::Decide {
                work_id,
                proposal_id,
                action: ChatAction::Accept { .. },
                ..
            },
            AiReply::Conversation { conversation },
        ) => {
            let conversation: Conversation = serde_json::from_value(conversation.clone()).ok()?;
            let proposals = conversation.turns.iter().flat_map(|turn| &turn.proposals);
            let target = proposals
                .into_iter()
                .find(|proposal| &proposal.id == proposal_id)?;
            Some(format!("{work_id}/{}", target.target))
        }
        (
            AiCall::Draft {
                work_id,
                branch_id,
                action: DraftAction::Accept { .. },
                ..
            },
            AiReply::Draft { .. },
        ) => Some(format!("{work_id}/{branch_id}")),
        _ => written_in_the_record(call, reply),
    }
}

/// The same for an attribution she confirmed and for a proposal of a close she accepted.
pub(crate) fn written_in_the_record(call: &AiCall, reply: &AiReply) -> Option<String> {
    match (call, reply) {
        (
            AiCall::DecideLine {
                work_id,
                document,
                action: LineChoice::Confirm { .. },
                ..
            },
            AiReply::Attribution { .. },
        ) => Some(format!("{work_id}/{document}")),
        (
            AiCall::Close {
                work_id,
                step:
                    CloseStep::Decide {
                        proposal_id,
                        choice: CloseDecision::Accept { .. },
                    },
                ..
            },
            AiReply::Close { close, .. },
        ) => {
            let proposals = close.get("proposals")?.as_array()?;
            let found = proposals
                .iter()
                .find(|proposal| proposal["id"] == proposal_id.as_str())?;
            Some(format!("{work_id}/{}", found["target"].as_str()?))
        }
        _ => None,
    }
}
