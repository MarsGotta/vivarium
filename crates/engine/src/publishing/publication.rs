//! The publication state of a part and what is derived from it.
//!
//! The list of the parts that every screen of the publication reads, and each change of a part's
//! state, are here alone.
//!
//! A part's state lives in its own front matter and nowhere else: `status` says draft, approved,
//! scheduled or published, `x-vivarium-planned` holds the day a scheduled part is to be delivered
//! and `x-vivarium-published` the day it was published. The navigator, the branch header, the
//! library, the metrics, the close, the maps and the calendar all read it from the tree scan.
//! Approved and published text is locked: it changes only after the author unlocks it, and the
//! unlock is written to the decision log.

use serde::{Deserialize, Serialize};
use ts_rs::TS;
use vivarium_core::{
    Kit, Status, mark_published, read_branch_header, split, with_front_text, with_number,
    with_planned_day, with_scheduled, with_state,
};

use crate::base::error::EngineError;
use crate::store::Store;
use crate::tree::nodes::{REOPENED, branch_status};
use crate::tree::payload::BranchStatus;
use crate::tree::{self, Node};
use crate::writing::open_part::Open;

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

/// One part that is published, as every screen of the publication reads it.
pub(crate) struct Part<'a> {
    pub(crate) at: usize,
    pub(crate) node: &'a Node,
    /// A file that says no state is a draft.
    pub(crate) status: Status,
}

impl<'a> Part<'a> {
    /// The day that goes with it: the one it came out, or the one it is planned for.
    pub(crate) fn date(&self) -> Option<&'a str> {
        let day = if self.status == Status::Stable {
            &self.node.published_on
        } else {
            &self.node.planned
        };
        day.as_deref()
    }
}

/// The parts of a work that are published, in the order they are.
pub(crate) fn parts<'a>(nodes: &'a [Node], kit: &'a Kit) -> impl Iterator<Item = Part<'a>> {
    nodes
        .iter()
        .enumerate()
        .filter(|(_, node)| kit.is_publishable(&node.level.id))
        .map(|(at, node)| Part {
            at,
            node,
            status: node.saved_status.unwrap_or(Status::Draft),
        })
}

/// A part's label with what holds it, such as «Capítulo 5 · Parte (II)».
pub(crate) fn label(nodes: &[Node], at: usize) -> String {
    let labels = tree::trail(nodes, at);
    let from = labels.len().saturating_sub(2);
    labels[from..].join(" · ")
}

/// The calendar of the publishable parts of a work.
pub(crate) fn calendar(nodes: &[Node], kit: &Kit) -> Calendar {
    let mut entries: Vec<CalendarEntry> = parts(nodes, kit)
        // A draft is on the calendar only when it has a day it is due.
        .filter(|part| part.status != Status::Draft || part.date().is_some())
        .map(|part| CalendarEntry {
            branch_id: part.node.id.clone(),
            label: label(nodes, part.at),
            short: tree::short_label(nodes, part.at),
            status: branch_status(part.status),
            date: part.date().map(str::to_owned),
        })
        .collect();
    entries.sort_by(|a, b| {
        (a.date.is_none(), &a.date, &a.branch_id).cmp(&(b.date.is_none(), &b.date, &b.branch_id))
    });
    Calendar { entries }
}

/// The day a text of a work that comes out together was approved.
pub(crate) const APPROVED_ON: &str = "x-vivarium-approved";

/// The key that keeps where a part was published, when the author pasted it.
pub(crate) const LINK: &str = "x-vivarium-published-link";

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
    let was = open.status();
    if was == Some(Status::Stable) {
        return Err(EngineError::Invalid(
            "a published part keeps its state".to_owned(),
        ));
    }
    if let PublicationChange::Scheduled { day } = change
        && !vivarium_core::is_iso_date(day)
    {
        return Err(EngineError::Invalid(
            "the day is not a day written as YYYY-MM-DD".to_owned(),
        ));
    }
    // The day of an approval is the day it stopped being a draft: a delivery day given later leaves it.
    let approved_on = approved_on.filter(|_| was.is_none_or(|was| was == Status::Draft));
    open.change_front(store, base, |source| marked(source, change, approved_on))?;
    if was == Some(Status::Draft) && !matches!(change, PublicationChange::Draft) {
        open.approved_again();
    }
    Ok(state_of(open))
}

/// The part's source with the state she gives it. `approved_on` is the day of a new approval, in a work
/// that comes out together; no other work gets that line.
fn marked(source: &str, change: &PublicationChange, approved_on: Option<&str>) -> Option<String> {
    let marked = match change {
        PublicationChange::Draft => with_state(source, Status::Draft),
        PublicationChange::Approved => with_state(source, Status::Approved),
        PublicationChange::Scheduled { day } => with_scheduled(source, day),
    }?;
    // Whatever she says it is now is the answer to having changed it since.
    let settled = with_front_text(&marked, REOPENED, None)?;
    match (change, approved_on) {
        (PublicationChange::Draft, _) => with_front_text(&settled, APPROVED_ON, None),
        (_, Some(day)) => with_front_text(&settled, APPROVED_ON, Some(day)),
        (_, None) => Some(settled),
    }
}

/// The part's source approved, which is scheduled when it already has a day.
pub(crate) fn approved(source: &str, approved_on: Option<&str>) -> Option<String> {
    let day = read_branch_header(split(source).front).and_then(|info| info.planned);
    let change = day.map_or(PublicationChange::Approved, |day| {
        PublicationChange::Scheduled { day }
    });
    marked(source, &change, approved_on)
}

/// The part's source published on `day`, with where it came out when she says.
pub(crate) fn published(
    source: &str,
    day: &str,
    number: Option<u32>,
    link: Option<&str>,
) -> Option<String> {
    let marked = mark_published(source, day)?;
    // The number it is published with is the number it keeps.
    let numbered = number
        .and_then(|number| with_number(&marked, Some(number)))
        .unwrap_or(marked);
    // It is out as it reads now: it is no longer said to have changed since it was approved.
    let settled = with_front_text(&numbered, REOPENED, None)?;
    match link {
        Some(link) => with_front_text(&settled, LINK, Some(link)),
        None => Some(settled),
    }
}

/// An approved part whose text changed goes back to being written, and says since when.
pub(crate) fn reopened(source: &str, day: &str) -> Option<String> {
    let status = read_branch_header(split(source).front).and_then(|info| info.status);
    if !matches!(status, Some(Status::Approved | Status::Scheduled)) {
        return None;
    }
    let draft = with_state(source, Status::Draft)?;
    with_front_text(&draft, REOPENED, Some(day))
}

/// What the open part is now, as a change of its state answers.
pub(crate) fn state_of(open: &Open) -> StateReceipt {
    let info = read_branch_header(split(open.document().source()).front);
    let status = info.as_ref().and_then(|info| info.status);
    StateReceipt {
        revision: open.hash().to_owned(),
        status: status.map_or(BranchStatus::Draft, branch_status),
        planned: info.and_then(|info| info.planned),
        locked: open.locked(),
    }
}

/// The part's source with its planned day set or cleared; a scheduled part whose day is cleared is
/// approved again.
pub(crate) fn plan(source: &str, day: Option<&str>) -> Option<String> {
    with_planned_day(source, day)
}
