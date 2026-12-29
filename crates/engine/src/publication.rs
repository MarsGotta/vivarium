//! The publication state of a part and what is derived from it.
//!
//! A part's state lives in its own front matter and nowhere else: `status` says draft, approved,
//! scheduled or published, `x-vivarium-planned` holds the day a scheduled part is to be delivered
//! and `x-vivarium-published` the day it was published. The navigator, the branch header, the
//! library, the metrics, the close, the maps and the calendar all read it from the tree scan.
//! Approved and published text is locked: it changes only after the author unlocks it, and the
//! unlock is written to the decision log.

use serde::{Deserialize, Serialize};
use ts_rs::TS;
use vivarium_core::{Status, with_planned_day, with_scheduled, with_state};

use crate::engine::{Open, branch_status};
use crate::error::EngineError;
use crate::payload::BranchStatus;
use crate::store::{self, Stamp, Store};
use crate::tree::{self, Node};

/// What the author asks a part's state to become. Published is reached only by marking it published.
#[derive(Debug, Clone, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum PublicationChange {
    /// Back to being written.
    Draft,
    /// Approved: the text is locked.
    Approved,
    /// Approved and given the day it is to be delivered.
    Scheduled {
        /// The day, as `YYYY-MM-DD`.
        day: String,
    },
}

/// What changing a part's state returns.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct StateReceipt {
    /// A token for the bytes now on disk.
    pub revision: String,
    /// The state the file records now.
    pub status: BranchStatus,
    /// The day it is planned to be delivered, when it has one.
    pub planned: Option<String>,
    /// Whether its text is locked now.
    pub locked: bool,
}

/// What unlocking a part returns.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct UnlockReceipt {
    /// Whether the unlock was written to the decision log: it is never granted otherwise.
    pub recorded: bool,
}

/// One part on the calendar.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct CalendarEntry {
    /// The part's identifier.
    pub branch_id: String,
    /// Its label with its chapter, such as «Capítulo 5 · Parte (II)».
    pub label: String,
    /// The same place on one short line, as a day of the month shows it: «5 · Edith (II)», «Víspera · Kelly».
    pub short: String,
    /// Its state: approved, scheduled or published.
    pub status: BranchStatus,
    /// The day it is delivered, planned for or was published, as `YYYY-MM-DD`; an approved part
    /// without a day has none.
    pub date: Option<String>,
}

/// The approved, scheduled and published parts of a work, derived from their front matter.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Calendar {
    /// The parts, dated ones first by day and then the approved parts that have none.
    pub entries: Vec<CalendarEntry>,
}

/// The calendar of the publishable parts of a work.
pub(crate) fn calendar(nodes: &[Node], kit: &vivarium_core::Kit) -> Calendar {
    let mut entries: Vec<CalendarEntry> = nodes
        .iter()
        .enumerate()
        .filter(|(_, node)| kit.is_publishable(&node.level.id))
        .filter_map(|(at, node)| {
            let status = node.saved_status?;
            let date = match status {
                // A draft is on the calendar only when it has a day it is due.
                Status::Draft => Some(node.planned.clone()?),
                Status::Approved | Status::Scheduled => node.planned.clone(),
                Status::Stable => node.published_on.clone(),
            };
            let labels = tree::trail(nodes, at);
            let from = labels.len().saturating_sub(2);
            Some(CalendarEntry {
                branch_id: node.id.clone(),
                label: labels[from..].join(" · "),
                short: tree::short_label(nodes, at),
                status: branch_status(status),
                date,
            })
        })
        .collect();
    entries.sort_by(|a, b| {
        (a.date.is_none(), &a.date, &a.branch_id).cmp(&(b.date.is_none(), &b.date, &b.branch_id))
    });
    Calendar { entries }
}

/// The day a text of a work that comes out together was approved.
pub(crate) const APPROVED_ON: &str = "x-vivarium-approved";

/// Changes the open part's state: the front-matter lines go to disk through the store, alone, and
/// only over the bytes that were read.
///
/// # Errors
/// When the part is published, when the day is not a day, when the file changed outside since it
/// was read (nothing is written), or when the folder does not let the file be written.
pub(crate) fn change_state(
    store: &mut Store,
    open: &mut Open,
    change: &PublicationChange,
    base: &str,
    approved_on: Option<&str>,
) -> Result<StateReceipt, EngineError> {
    if open.hash != base {
        return Err(EngineError::ExternalEditConflict);
    }
    open.read_revision(base)?;
    let current = open.status();
    if current == Some(Status::Stable) {
        return Err(EngineError::Invalid(
            "a published part keeps its state".to_owned(),
        ));
    }
    let source = open.document.source();
    let marked = match change {
        PublicationChange::Draft => with_state(source, Status::Draft),
        PublicationChange::Approved => with_state(source, Status::Approved),
        PublicationChange::Scheduled { day } => {
            if !vivarium_core::is_iso_date(day) {
                return Err(EngineError::Invalid(
                    "the day is not a day written as YYYY-MM-DD".to_owned(),
                ));
            }
            with_scheduled(source, day)
        }
    }
    // Whatever she says it is now is the answer to having changed it since.
    .and_then(|marked| vivarium_core::with_front_text(&marked, crate::deliveries::REOPENED, None))
    // A work that comes out together keeps the day of each approval; no other work gets the line.
    .and_then(|marked| vivarium_core::with_front_text(&marked, APPROVED_ON, approved_on))
    .ok_or_else(|| EngineError::Invalid("the branch front matter cannot be edited".to_owned()))?;
    if current == Some(Status::Draft) && !matches!(change, PublicationChange::Draft) {
        open.approved_again();
    }
    write_front(store, open, marked, base)
}

/// Writes a source whose front matter changed, keeping the editor's block ids.
pub(crate) fn write_front(
    store: &mut Store,
    open: &mut Open,
    marked: String,
    base: &str,
) -> Result<StateReceipt, EngineError> {
    if marked != open.document.source() {
        let document = open.document.resplice(marked);
        let revision = store::hash(document.source().as_bytes());
        open.write_from(store, document.source(), base)?;
        open.document = document.into();
        open.hash = revision;
        open.stamp = Stamp::of(&open.path)?;
    }
    let info =
        vivarium_core::read_branch_header(vivarium_core::split(open.document.source()).front);
    let status = info.as_ref().and_then(|info| info.status);
    Ok(StateReceipt {
        revision: open.hash.clone(),
        status: status.map_or(BranchStatus::Draft, branch_status),
        planned: info.and_then(|info| info.planned),
        locked: !open.unlocked && status.is_some_and(Status::is_locked),
    })
}

/// The part's source with its planned day set or cleared; a scheduled part whose day is cleared is
/// approved again.
pub(crate) fn plan(source: &str, day: Option<&str>) -> Option<String> {
    with_planned_day(source, day)
}
