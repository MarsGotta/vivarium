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

use crate::trouble_log::Heeded;
use std::path::Path;
use std::sync::Mutex;

use serde::{Deserialize, Serialize};

use super::new_tree::{RootDecision, RootIdeaCard, decision_lines};
use super::phone_ai::{guard, refusal, remember, seen};
use super::{Engine, Moment, lock};
use crate::error::EngineError;
use crate::hub::Session;
use crate::mac_ai::{AiCall, AiContext, AiReply};
use crate::store;

/// The most roots one record carries.
const MAX_ROOTS: usize = 2_000;
/// The longest date a record may give its lines.
const MAX_DATE: usize = 64;

/// Held while the phone reads and writes what waits for the Mac's record.
static KEPT: Mutex<()> = Mutex::new(());

/// What she decided in the conversation that started a tree on the phone, as the Mac's record is to hold it.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TreeRecord {
    /// The work's folder.
    pub work_id: String,
    /// When she created the tree: the date the work's decision log gives its lines.
    pub date: String,
    /// The roots she accepted or discarded, in the conversation's order.
    pub roots: Vec<RootIdeaCard>,
}

/// A record that waits on the phone, with the phone's own id for it.
#[derive(Clone, Debug, Deserialize, Serialize)]
struct Waiting {
    id: String,
    record: TreeRecord,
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

fn waiting(root: &Path) -> Vec<Waiting> {
    // A missing or damaged file is nothing waiting, as for the phone's other lists.
    serde_json::from_slice(&store::tree_records(root)).unwrap_or_default()
}

fn keep(root: &Path, waiting: &[Waiting]) -> Result<(), EngineError> {
    let bytes = serde_json::to_vec_pretty(waiting).map_err(|e| EngineError::Io(e.to_string()))?;
    store::set_tree_records(root, &bytes).map_err(|e| EngineError::SaveFailed(e.to_string()))
}

/// Takes the record `id` off what waits.
fn settle(root: &Path, id: &str) {
    let _kept = guard(&KEPT);
    let mut left = waiting(root);
    left.retain(|item| item.id != id);
    // Not written now, it is sent again and the Mac, which knows its id, writes nothing twice.
    keep(root, &left).noted("device", "records-not-kept");
}

/// Whether the date is a clock's text, as the engine gives one.
fn clock_text(date: &str) -> bool {
    !date.is_empty()
        && date.len() <= MAX_DATE
        && date
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | ':' | '.' | '+'))
}

// ---------------------------------------------------------------------------------------------------------------------
// The phone
// ---------------------------------------------------------------------------------------------------------------------

impl Engine {
    /// Keeps what she decided in the conversation of the tree just created at `work_id`, for the Mac's record; nothing waits when
    /// she decided no root. It is a courtesy to the Mac's record: the tree stands whatever happens here.
    pub(super) fn keep_tree_record(root: &Path, work_id: &str, date: &str, roots: &[RootIdeaCard]) {
        let roots: Vec<RootIdeaCard> = roots
            .iter()
            .filter(|card| card.decision != RootDecision::Pending)
            .cloned()
            .collect();
        if roots.is_empty() {
            return;
        }
        let Ok(id) = crate::random::uuid() else {
            return;
        };
        let record = TreeRecord {
            work_id: work_id.to_owned(),
            date: date.to_owned(),
            roots,
        };
        let _kept = guard(&KEPT);
        let mut all = waiting(root);
        all.push(Waiting { id, record });
        keep(root, &all).noted("device", "records-not-kept");
    }

    /// What waits of a work goes by the name its folder has now.
    pub(super) fn tree_records_go_by(root: &Path, from: &str, to: &str) {
        if from.contains('/') {
            return;
        }
        let _kept = guard(&KEPT);
        let mut all = waiting(root);
        let of_it = all.iter_mut().filter(|item| item.record.work_id == from);
        if of_it
            .map(|item| to.clone_into(&mut item.record.work_id))
            .count()
            > 0
        {
            keep(root, &all).noted("device", "records-not-kept");
        }
    }

    /// Whether the record of `work_id` can go: the Mac holds the tree as the phone last had it from the Mac, and no text of it waits
    /// for her choice.
    fn record_ready(&self, root: &Path, work_id: &str) -> Ready {
        if lock(&self.state).work(work_id).is_err() {
            return Ready::Gone;
        }
        let inside = format!("{work_id}/");
        let on_the_mac = store::phone_base(root)
            .files
            .contains_key(&format!("{inside}index.md"));
        let undecided = store::held(root)
            .iter()
            .any(|held| held.path.starts_with(&inside));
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
    pub(super) async fn carry_tree_records(&self, root: &Path, session: &mut Session) -> u32 {
        let mut carried = 0;
        for item in waiting(root) {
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

// ---------------------------------------------------------------------------------------------------------------------
// The Mac
// ---------------------------------------------------------------------------------------------------------------------

impl Engine {
    /// Writes what she decided in the conversation of a tree she created on the phone in the work's decision log, as the Mac's own
    /// `create_tree` writes it, once for each of the phone's ids, and records a version that holds it.
    pub(super) fn phone_record_tree(
        &self,
        context: &AiContext<'_>,
        id: &str,
        record: &TreeRecord,
    ) -> AiReply {
        let _starting = guard(&self.phone_ai.starting);
        if seen(context.folder, id).is_some() {
            return AiReply::Recorded { repeated: true };
        }
        match self.write_tree_record(record) {
            Ok(wrote) => {
                remember(context.folder, id, &record.work_id);
                if wrote {
                    self.version(Moment::Now);
                }
                AiReply::Recorded { repeated: !wrote }
            }
            Err(error) => refusal(&error),
        }
    }

    /// Appends the record's lines to the work's decision log through the store, checked against the kit the work names on the Mac;
    /// says whether it wrote them (the log may hold them already).
    fn write_tree_record(&self, record: &TreeRecord) -> Result<bool, EngineError> {
        if record.roots.len() > MAX_ROOTS || !clock_text(&record.date) {
            return Err(EngineError::Invalid(
                "not the decisions of a tree".to_owned(),
            ));
        }
        let mut state = lock(&self.state);
        let work = state.work(&record.work_id)?;
        let kinds = crate::kit::of_work(&work).map_or(&[][..], |kit| kit.root_types.as_slice());
        let lines = decision_lines(&record.roots, kinds, &record.date)?;
        Ok(state.store.append_decision_lines(&work, &lines)?)
    }
}
