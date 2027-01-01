//! What she does on the phone that the desktop keeps in a work's hidden files, waiting for the Mac as the tree's decisions
//! do (`tree_record.rs`): her decisions on review cards (with the outcome and the correction the lessons read), a norm check that
//! ran, a word or a name she leaves alone and an alias she keeps in Salud. The phone keeps each, in the order she did them, with an
//! id of its own, in `.vivarium/phone/records.json` (it never travels); a sync sends them after the notes they refer to.

use std::path::Path;

use crate::base::random;
use crate::base::trouble_log::Heeded;
use crate::engine::Engine;
use crate::phone::ai::guard;
use crate::phone::api::outbox::tree_record;
use crate::phone::api::rounds;
use crate::phone::host::ai::{AiCall, AiReply};
use crate::phone::link::Session;
use crate::phone::records::{
    CardAsk, KEPT, PhoneRecord, WAITING, Waiting, keep, record_waits, waiting, waiting_to_add,
};
use crate::team::review::{SecondReadingSkip, SecondReadingTrigger};
use crate::writing::comments::{CommentAction, Review};

fn settle(root: &Path, id: &str) {
    let _waiting = guard(&WAITING);
    let Some(mut left) = waiting(root).noted("device", "records-unreadable") else {
        return;
    };
    left.retain(|item| item.id != id);
    // Not written now, it is sent again and the Mac, which knows its id, writes nothing twice.
    keep(root, &left).noted("device", "records-not-kept");
}

impl Engine {
    /// Keeps what she did for the Mac's record, on the phone only. It is a courtesy to the Mac's record: what she did stands whatever
    /// happens here.
    pub(crate) fn keep_record(&self, record: PhoneRecord) {
        if !self.phone {
            return;
        }
        let (Ok(root), Ok(id)) = (self.root(), random::uuid()) else {
            return;
        };
        let _waiting = guard(&WAITING);
        let Some(mut all) = waiting_to_add(&root).noted("device", "records-unreadable") else {
            return;
        };
        all.push(Waiting { id, record });
        if all.len() > KEPT {
            all.drain(..all.len() - KEPT);
        }
        keep(&root, &all).noted("device", "records-not-kept");
    }

    /// What an action on a card will come to for the Mac's record, read before it is taken; nothing off the phone.
    pub(crate) fn card_asked(&self, action: &CommentAction, review: &Review) -> Option<CardAsk> {
        if self.phone {
            CardAsk::of(action, review)
        } else {
            None
        }
    }

    /// Keeps what she decided on a card for the Mac's record, once the card stands decided or removed.
    pub(crate) fn keep_card(
        &self,
        asked: Option<CardAsk>,
        path: String,
        date: &str,
        review: &Review,
    ) {
        if let Some(record) = asked.and_then(|asked| asked.record(path, date, review)) {
            self.keep_record(record);
        }
    }

    /// Carries what waits, oldest first, after the notes went. A record leaves only when the Mac says it is in its record; one whose
    /// work is gone from the phone has nothing to carry. Nothing here fails the sync. Says how many went.
    pub(crate) async fn carry_records(&self, root: &Path, session: &mut Session) -> u32 {
        let mut carried = 0;
        let records = waiting(root).noted("device", "records-unreadable");
        for item in records.unwrap_or_default() {
            if self.state().work(item.record.work()).is_err() {
                settle(root, &item.id);
                continue;
            }
            if record_waits(root, &item.record) {
                continue;
            }
            let call = AiCall::Record {
                id: item.id.clone(),
                record: item.record,
            };
            match session.ai(call).await {
                Ok(AiReply::Recorded { .. }) => {
                    settle(root, &item.id);
                    carried += 1;
                }
                Ok(_) => {}
                Err(_) => break,
            }
        }
        carried
    }

    /// What follows the merge of the texts on the same connection, in order: the notes, then what she decided on them and the other
    /// records, then the conversations of new trees. Says how many parts' notes were taken in and how many records went.
    pub(crate) async fn after_merge(
        &self,
        root: &Path,
        session: &mut Session,
        sync: &str,
    ) -> (u32, u32) {
        let notes = match self.exchange_notes(root, session, sync).await {
            Ok(notes) => {
                // Nothing of this sync is left to ask the Mac about.
                rounds::forget_offer(root).noted("device", "offer-not-forgotten");
                notes
            }
            Err(notes) => notes,
        };
        if notes > 0 {
            self.arrived();
        }
        let records = self.carry_records(root, session).await;
        let trees = self.carry_tree_records(root, session).await;
        (notes, records + trees)
    }
}

impl Engine {
    /// On the phone: keeps for the Mac's history that she approved without the second reading, and why.
    pub fn phone_unread(
        &self,
        work_id: &str,
        branch_id: &str,
        reason: SecondReadingSkip,
        trigger: SecondReadingTrigger,
    ) {
        let date = (self.now)();
        self.keep_record(PhoneRecord::Unread {
            path: format!("{work_id}/{branch_id}"),
            date: date.get(..10).unwrap_or(&date).to_owned(),
            reason,
            trigger,
        });
    }
}

/// What waits for the Mac's record goes by the place its part, or its work, has now.
pub(crate) fn records_go_by(root: &Path, from: &str, to: &str) {
    {
        let _waiting = guard(&WAITING);
        let read = waiting(root).noted("device", "records-unreadable");
        let mut all = read.unwrap_or_default();
        let mut moved = false;
        for item in &mut all {
            moved |= item.record.goes_by(from, to);
        }
        if moved {
            keep(root, &all).noted("device", "records-not-kept");
        }
    }
    tree_record::tree_records_go_by(root, from, to);
}
