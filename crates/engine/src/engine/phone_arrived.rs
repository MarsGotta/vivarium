//! What a sync of the phone brought that she did not do there (E16): the texts of her works the Mac changed, added, moved or took
//! away. The app takes them once and tells them in a notice; what each said before is kept while the app runs, to show what changed
//! and to put it back. What she decided on the phone and the Mac wrote for her is hers, and is not told.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::PoisonError;
use std::time::SystemTime;

use vivarium_core::{RootHeader, changed_passages, split};

use super::outside_files::{POINTS_ELSEWHERE, name_of, shown};
use super::{DraftAction, Engine, Moment, OutsidePassage, lock};
use crate::ai::chat::ChatDecision;
use crate::ai::chat::{ChatAction, Conversation};
use crate::continuity::place_in;
use crate::error::EngineError;
use crate::mac_ai::{AiCall, AiReply, CloseStep, LineChoice};
use crate::outside_files::{OutsideFile, OutsideKind, OutsideNotice};
use crate::payload::CloseDecision;
use crate::proposed_changes::ChangeCard;
use crate::store::{self, Directory};

/// What waits to be told, what each text said before, and the paths she had the Mac write.
#[derive(Default)]
pub(crate) struct Arrivals {
    new: Vec<(String, OutsideFile)>,
    before: BTreeMap<(String, String), Option<Vec<u8>>>,
    hers: BTreeSet<String>,
}

/// The work and the file inside it, when the file is a text of the author's: Markdown, not hidden and not what a folder says of
/// itself.
fn text_of(path: &str) -> Option<(&str, &str)> {
    let (work, inside) = path.split_once('/')?;
    let file = Path::new(inside);
    let hidden = path.split('/').any(|part| part.starts_with('.'));
    let folder = file.file_name().is_some_and(|name| name == "index.md");
    let markdown = file.extension().is_some_and(|extension| extension == "md");
    (markdown && !hidden && !folder).then_some((work, inside))
}

impl Engine {
    fn arrivals_kept(&self) -> std::sync::MutexGuard<'_, Arrivals> {
        let arrived = &self.phone_ai.arrived;
        arrived.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Takes note of a file a sync wrote or removed, which said `before`.
    pub(super) fn note_arrival(&self, space: &Directory, path: &str, before: Option<Vec<u8>>) {
        let after = space.read(Path::new(path)).ok();
        let change = match (&before, &after) {
            (None, Some(_)) => OutsideKind::New,
            (Some(_), None) => OutsideKind::Missing,
            (Some(was), Some(is)) if was != is => OutsideKind::Changed,
            _ => return,
        };
        let text = after.or_else(|| before.clone()).unwrap_or_default();
        self.arrive(space, path, (change, None), (before, &text));
    }

    /// Takes note of a file a sync took to another place.
    pub(super) fn note_moved(&self, space: &Directory, from: &str, to: &str) {
        let (Some((_, was)), Ok(text)) = (text_of(from), space.read(Path::new(to))) else {
            return;
        };
        let change = (OutsideKind::Renamed, Some(was.to_owned()));
        self.arrive(space, to, change, (Some(text.clone()), &text));
    }

    fn arrive(
        &self,
        space: &Directory,
        path: &str,
        (change, was): (OutsideKind, Option<String>),
        (before, text): (Option<Vec<u8>>, &[u8]),
    ) {
        if self.arrivals_kept().hers.remove(path) {
            return;
        }
        let Some((work_id, inside)) = text_of(path) else {
            return;
        };
        let Ok(work) = Directory::open(&space.path().join(work_id)) else {
            return;
        };
        let source = String::from_utf8_lossy(text);
        let header = RootHeader::read(split(&source).front);
        if header
            .as_ref()
            .is_some_and(|header| header.text(POINTS_ELSEWHERE).is_some())
        {
            return;
        }
        let file = OutsideFile {
            id: inside.to_owned(),
            was,
            place: place_in(inside),
            name: name_of(&work, inside, &source),
            type_id: header
                .as_ref()
                .and_then(|header| header.text("type"))
                .map(str::to_owned),
            change,
        };
        self.keep_arrival(work_id, file, before);
    }

    fn keep_arrival(&self, work_id: &str, mut file: OutsideFile, before: Option<Vec<u8>>) {
        let mut arrivals = self.arrivals_kept();
        let at = arrivals
            .new
            .iter()
            .position(|(work, known)| work == work_id && known.id == file.id);
        if let Some(at) = at {
            // A text she was not told is new yet goes on being new.
            let (_, known) = arrivals.new.remove(at);
            if known.change == OutsideKind::New && file.change != OutsideKind::Missing {
                file.change = OutsideKind::New;
            }
        } else {
            let key = (work_id.to_owned(), file.id.clone());
            arrivals.before.insert(key, before);
        }
        arrivals.new.push((work_id.to_owned(), file));
    }

    /// What the syncs brought since it was last asked, one notice for each work.
    pub fn take_arrived(&self) -> Vec<OutsideNotice> {
        let new = std::mem::take(&mut self.arrivals_kept().new);
        let now = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .map_or(0, |since| since.as_secs());
        let mut works: BTreeMap<String, Vec<OutsideFile>> = BTreeMap::new();
        for (work, file) in new {
            works.entry(work).or_default().push(file);
        }
        works
            .into_iter()
            .map(|(work_id, files)| OutsideNotice {
                work_id,
                at: u32::try_from(now).unwrap_or(u32::MAX),
                kept: false,
                files,
            })
            .collect()
    }

    pub(super) fn forget_arrivals(&self) {
        self.arrivals_kept().new.clear();
    }

    fn said_before(&self, work_id: &str, id: &str) -> Result<Vec<u8>, EngineError> {
        let key = (work_id.to_owned(), id.to_owned());
        let before = self.arrivals_kept().before.get(&key).cloned().flatten();
        before.ok_or_else(|| EngineError::NotFound(id.to_owned()))
    }

    /// The words a sync changed in a text she was told of: its fields, then its paragraphs.
    ///
    /// # Errors
    /// When nothing was told of that text, or it cannot be read.
    pub fn arrived_passages(
        &self,
        work_id: &str,
        id: &str,
    ) -> Result<Vec<OutsidePassage>, EngineError> {
        let before = self.said_before(work_id, id)?;
        let work = lock(&self.state).work(work_id)?;
        let now = Directory::open(&work)?.read(Path::new(id))?;
        let (before, now) = (
            String::from_utf8_lossy(&before).into_owned(),
            String::from_utf8_lossy(&now).into_owned(),
        );
        let header = RootHeader::read(split(&now).front);
        let type_id = header.as_ref().and_then(|header| header.text("type"));
        let kinds = &self.root_types_for(&work);
        let kind = kinds.iter().find(|kind| Some(kind.id.as_str()) == type_id);
        let label = |key: &str| {
            kind.and_then(|kind| kind.fields.iter().find(|field| field.key == key))
                .map_or_else(|| key.to_owned(), |field| field.label.clone())
        };
        Ok(changed_passages(&before, &now)
            .into_iter()
            .map(|passage| shown(passage, label))
            .collect())
    }

    /// «Volver a la de antes»: puts back what a text said before the sync changed it, or the file it took away. It is a change of
    /// hers from then on, and what the Mac wrote stays in its versions.
    ///
    /// # Errors
    /// When the text was not there before, she is told nothing of it, or it cannot be written.
    pub fn take_back_arrived(&self, work_id: &str, id: &str) -> Result<(), EngineError> {
        let before = self.said_before(work_id, id)?;
        self.version(Moment::Now);
        let mut state = lock(&self.state);
        let work = Directory::open(&state.work(work_id)?)?;
        let path = Path::new(id);
        match work.read(path).ok() {
            Some(now) => state
                .store
                .write_inside(&work, path, &before, &store::hash(&now))
                .map_err(super::refused)?,
            None => state.store.create_inside(&work, path, &before, true)?,
        }
        self.tell_the_editor(&mut state, &work.path().join(path), &before);
        Ok(())
    }

    /// Remembers which files the Mac is about to bring because of what she decided on this phone.
    pub(super) fn note_hers(&self, call: &AiCall, reply: &AiReply) {
        if !self.phone {
            return;
        }
        let mut paths = self.changed_for_her(call, reply);
        paths.extend(written_for_her(call, reply));
        for path in paths {
            self.arrivals_kept().hers.insert(path);
        }
    }
}

impl Engine {
    /// The files the Mac changed because she accepted or took back a card: those of the changes
    /// that the answer shows accepted and this phone's copy did not, or the other way round. This
    /// is asked before the sync that brings the answer, so the copy is as the card was.
    fn changed_for_her(&self, call: &AiCall, reply: &AiReply) -> Vec<String> {
        let (work_id, conversation_id, card, applied) = match call {
            AiCall::Decide {
                work_id,
                conversation_id,
                proposal_id,
                action: ChatAction::Apply { .. },
            } => (work_id, conversation_id, proposal_id, true),
            AiCall::Undo {
                work_id,
                conversation_id,
                proposal_id,
            } => (work_id, conversation_id, proposal_id, false),
            _ => return Vec::new(),
        };
        let AiReply::Conversation { conversation } = reply else {
            return Vec::new();
        };
        let Ok(answered) = serde_json::from_value::<Conversation>(conversation.clone()) else {
            return Vec::new();
        };
        let held = self.held_card(work_id, conversation_id, card);
        // Without the copy nobody knows what an undo put back, so it is told.
        if held.is_none() && !applied {
            return Vec::new();
        }
        let before = accepted(held.as_ref());
        let after = accepted(card_of(&answered, card));
        let (now, then) = if applied {
            (after, before)
        } else {
            (before, after)
        };
        let flipped = now
            .into_iter()
            .filter(|(index, _)| !then.contains_key(index));
        flipped
            .map(|(_, file)| format!("{work_id}/{file}"))
            .collect()
    }

    /// The card as this device holds it.
    fn held_card(&self, work_id: &str, conversation_id: &str, card: &str) -> Option<ChangeCard> {
        let work = store::Directory::open(&self.work(work_id).ok()?).ok()?;
        let held = crate::ai::chat::list(&work, None).ok()?;
        let conversation = held.iter().find(|one| one.id == conversation_id)?;
        card_of(conversation, card).cloned()
    }
}

fn card_of<'a>(conversation: &'a Conversation, id: &str) -> Option<&'a ChangeCard> {
    let cards = conversation.turns.iter().flat_map(|turn| &turn.changes);
    cards.into_iter().find(|card| card.id == id)
}

/// The accepted changes of a card that write a file, by their place in it.
fn accepted(card: Option<&ChangeCard>) -> BTreeMap<usize, String> {
    let items = card
        .into_iter()
        .flat_map(|card| card.items.iter().enumerate());
    items
        .filter(|(_, item)| item.status == ChatDecision::Accepted)
        .filter_map(|(index, item)| Some((index, item.change.file()?.to_owned())))
        .collect()
}

/// The text the Mac wrote because she said so, when the answer to `call` says it did.
fn written_for_her(call: &AiCall, reply: &AiReply) -> Option<String> {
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
fn written_in_the_record(call: &AiCall, reply: &AiReply) -> Option<String> {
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
