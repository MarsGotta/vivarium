//! What a sync of the phone brought that she did not do there (E16): the texts of her works the Mac changed, added, moved or took
//! away. The app takes them once and tells them in a notice; what each said before is kept while the app runs, to show what changed
//! and to put it back. What she decided on the phone and the Mac wrote for her is hers, and is not told. Where each thing went is
//! told apart from that, hers or not, by a sync or by the copy.

use std::cell::OnceCell;
use std::collections::BTreeMap;
use std::path::Path;
use std::sync::PoisonError;
use std::time::SystemTime;

use vivarium_core::{RootHeader, split};

use crate::base::error::EngineError;
use crate::engine::Engine;
use crate::phone::arrived::{Arrivals, accepted, card_of, text_of, written_for_her};
use crate::phone::host::ai::{AiCall, AiReply};
use crate::store::{self, Directory};
use crate::story::continuity::place_in;
use crate::team::chat::{self, ChatAction, Conversation};
use crate::team::proposals::ChangeCard;
use crate::writing::outside_files::{
    OutsideFile, OutsideKind, OutsideNotice, POINTS_ELSEWHERE, name_of, passages_between,
};
use crate::writing::payload::OutsidePassage;

impl Engine {
    fn arrivals_kept(&self) -> std::sync::MutexGuard<'_, Arrivals> {
        let arrived = &self.outbox.arrived;
        arrived.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Takes note of a file a sync wrote or removed, which said `before`.
    pub(crate) fn note_arrival(&self, space: &Directory, path: &str, before: Option<Vec<u8>>) {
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

    /// Takes note of a file, or a work's folder, that a sync took to another place.
    pub(crate) fn note_moved(&self, space: &Directory, from: &str, to: &str) {
        self.tell_moved(from, to);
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
            name: name_of(&work, &OnceCell::new(), inside, &source),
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
            // One the same sync moved and then wrote goes on saying where it was.
            file.was = file.was.or(known.was);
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

    /// Where the syncs, the copy and her changes of levels took each thing since it was last asked, as `(from, to)` in the space:
    /// what waits on the device for a text goes with it, whether or not she is told of the move.
    pub fn take_moved(&self) -> Vec<(String, String)> {
        std::mem::take(&mut self.arrivals_kept().moved)
    }

    /// What a change of hers on this phone took to another place inside a work: what waits for each file goes with it, as
    /// after a sync, and her screens are told that what they read is old.
    pub(crate) fn follow_her_moves(&self, work_id: &str, moves: &[(String, String)]) {
        if !self.phone || moves.is_empty() {
            return;
        }
        let Ok(root) = self.state().root().map(Path::to_path_buf) else {
            return;
        };
        for (from, to) in moves {
            let (from, to) = (format!("{work_id}/{from}"), format!("{work_id}/{to}"));
            self.keep_with(&root, &from, &to);
            self.tell_moved(&from, &to);
        }
        self.arrived();
    }

    pub(crate) fn tell_moved(&self, from: &str, to: &str) {
        let moved = (from.to_owned(), to.to_owned());
        self.arrivals_kept().moved.push(moved);
    }

    pub(crate) fn forget_arrivals(&self) {
        let mut arrivals = self.arrivals_kept();
        arrivals.new.clear();
        arrivals.moved.clear();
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
        let work = self.state().work(work_id)?;
        let now = Directory::open(&work)?.read(Path::new(id))?;
        let (before, now) = (
            String::from_utf8_lossy(&before).into_owned(),
            String::from_utf8_lossy(&now).into_owned(),
        );
        Ok(passages_between(&work, [&before, &now]))
    }

    /// «Volver a la de antes»: puts back what a text said before the sync changed it, or the file it took away. It is a change of
    /// hers from then on, and what the Mac wrote stays in its versions.
    ///
    /// # Errors
    /// When the text was not there before, she is told nothing of it, what it says now cannot go into a version, or it cannot be
    /// written.
    pub fn take_back_arrived(&self, work_id: &str, id: &str) -> Result<(), EngineError> {
        let before = self.said_before(work_id, id)?;
        self.put_back_text(work_id, id, &before)
    }

    /// Remembers which files the Mac is about to bring because of what she decided on this phone.
    pub(crate) fn note_hers(&self, call: &AiCall, reply: &AiReply) {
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
        let held = chat::list(&work, None).ok()?;
        let conversation = held.iter().find(|one| one.id == conversation_id)?;
        card_of(conversation, card).cloned()
    }
}
