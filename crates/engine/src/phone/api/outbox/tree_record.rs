//! What she decides in the conversation that starts a tree on the phone, carried to the Mac's record. The desktop's `create_tree`
//! starts a new work's decision log with a line for each root she accepted or discarded; the phone's does the same in its own copy,
//! but a work's `.vivarium/` never travels with a sync, and the Mac, where Claude and Codex read that log, would never see them.
//!
//! The phone keeps what she decided (a [`TreeRecord`], with an id of its own) in `.vivarium/phone/tree-records.json`, which never
//! travels either. Once a sync has put the tree's files on the Mac, the same sync sends each record, oldest first, as a `recordTree`
//! request. The Mac's engine composes the lines with the very function its own `create_tree` uses (`new_tree::decision_lines`),
//! dated when she created the tree, appends them through its store and records a version, as the desktop's creation does. The phone
//! sends what she decided and never a line of the Mac's log.
//!
//! Only once: the Mac remembers the phone's id (`ai-seen.json` in the hub's folder, as for the other requests that change
//! something), and its store writes no lines the log already holds, so a lost answer, a retry or a second sync writes nothing twice.
//! A record leaves the phone only when the Mac says it is in its record.

use std::io;
use std::path::Path;
use std::sync::Mutex;

use serde::{Deserialize, Serialize};

use crate::base::error::EngineError;
use crate::base::random;
use crate::base::trouble_log::Heeded;
use crate::engine::Engine;
use crate::phone::ai::guard;
use crate::phone::host::ai::{AiCall, AiReply};
use crate::phone::link::Session;
use crate::phone::records::TreeRecord;
use crate::store;
use crate::tree::draft::{RootDecision, RootIdeaCard};

/// Held while the phone reads and writes what waits for the Mac's record.
static KEPT: Mutex<()> = Mutex::new(());

/// A record that waits on the phone, with the phone's own id for it.
#[derive(Clone, Debug, Deserialize, Serialize)]
struct Waiting {
    pub(crate) id: String,
    pub(crate) record: TreeRecord,
}

/// Whether a record can go now.
enum Ready {
    /// The Mac holds the tree's files as the phone does.
    Now,
    /// The tree is not on the Mac yet, or a text of it waits for her choice.
    Later,
    /// The tree is gone from the phone: there is nothing to carry.
    Gone,
}

fn waiting(root: &Path) -> io::Result<Vec<Waiting>> {
    store::phone_record(root, store::TREE_RECORDS)
}

/// What waits, about to be added to: a list that cannot be read is put aside first.
fn waiting_to_add(root: &Path) -> io::Result<Vec<Waiting>> {
    store::phone_record_anew(root, store::TREE_RECORDS)
}

fn keep(root: &Path, waiting: &[Waiting]) -> Result<(), EngineError> {
    let bytes = serde_json::to_vec_pretty(waiting).map_err(|e| EngineError::Io(e.to_string()))?;
    store::set_tree_records(root, &bytes).map_err(|e| EngineError::SaveFailed(e.to_string()))
}

/// Takes the record `id` off what waits.
fn settle(root: &Path, id: &str) {
    let _kept = guard(&KEPT);
    let Some(mut left) = waiting(root).noted("device", "tree-records-unreadable") else {
        return;
    };
    left.retain(|item| item.id != id);
    // Not written now, it is sent again and the Mac, which knows its id, writes nothing twice.
    keep(root, &left).noted("device", "records-not-kept");
}

impl Engine {
    /// Whether the record of `work_id` can go: the Mac holds the tree as the phone last had it from the Mac, and no text of it waits
    /// for her choice.
    fn record_ready(&self, root: &Path, work_id: &str) -> Ready {
        if self.state().work(work_id).is_err() {
            return Ready::Gone;
        }
        let inside = format!("{work_id}/");
        let on_the_mac = store::phone_base(root)
            .files
            .contains_key(&format!("{inside}index.md"));
        // Not knowing what waits for her, the record waits too.
        let undecided = store::held(root)
            .noted("device", "held-unreadable")
            .is_none_or(|held| held.iter().any(|held| held.path.starts_with(&inside)));
        if on_the_mac && !undecided {
            Ready::Now
        } else {
            Ready::Later
        }
    }

    /// Carries to the Mac, oldest first, what she decided in the trees she created on the phone whose files the Mac now holds. A
    /// record leaves only when the Mac says it is in its record; one whose tree is not on the Mac yet waits for a later sync, and one
    /// whose tree is gone from the phone has nothing to carry. Nothing here fails the sync it follows: what is not carried now is
    /// carried at the next one. Says how many went.
    pub(crate) async fn carry_tree_records(&self, root: &Path, session: &mut Session) -> u32 {
        let mut carried = 0;
        let records = waiting(root).noted("device", "tree-records-unreadable");
        for item in records.unwrap_or_default() {
            match self.record_ready(root, &item.record.work_id) {
                Ready::Gone => {
                    settle(root, &item.id);
                    continue;
                }
                Ready::Later => continue,
                Ready::Now => {}
            }
            let call = AiCall::RecordTree {
                id: item.id.clone(),
                record: item.record,
            };
            match session.ai(call).await {
                Ok(AiReply::Recorded { .. }) => {
                    settle(root, &item.id);
                    carried += 1;
                }
                // The Mac could not write it now: it waits for the next sync.
                Ok(_) => {}
                // The connection is gone, or the Mac does not know the request: the rest waits, in its order.
                Err(_) => break,
            }
        }
        carried
    }
}

/// Keeps what she decided in the conversation of the tree just created at `work_id`, for the Mac's record; nothing waits when
/// she decided no root. It is a courtesy to the Mac's record: the tree stands whatever happens here.
pub(crate) fn keep_tree_record(root: &Path, work_id: &str, date: &str, roots: &[RootIdeaCard]) {
    let roots: Vec<RootIdeaCard> = roots
        .iter()
        .filter(|card| card.decision != RootDecision::Pending)
        .cloned()
        .collect();
    if roots.is_empty() {
        return;
    }
    let Ok(id) = random::uuid() else {
        return;
    };
    let record = TreeRecord {
        work_id: work_id.to_owned(),
        date: date.to_owned(),
        roots,
    };
    let _kept = guard(&KEPT);
    let Some(mut all) = waiting_to_add(root).noted("device", "tree-records-unreadable") else {
        return;
    };
    all.push(Waiting { id, record });
    keep(root, &all).noted("device", "records-not-kept");
}

/// What waits of a work goes by the name its folder has now.
pub(crate) fn tree_records_go_by(root: &Path, from: &str, to: &str) {
    if from.contains('/') {
        return;
    }
    let _kept = guard(&KEPT);
    // None of an unreadable list moves: nothing of it is written.
    let read = waiting(root).noted("device", "tree-records-unreadable");
    let mut all = read.unwrap_or_default();
    let of_it = all.iter_mut().filter(|item| item.record.work_id == from);
    if of_it
        .map(|item| to.clone_into(&mut item.record.work_id))
        .count()
        > 0
    {
        keep(root, &all).noted("device", "records-not-kept");
    }
}
