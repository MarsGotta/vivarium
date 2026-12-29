//! The parts of a work as Entregas shows them, and what the author changes there: the day, the
//! approval and the publication of any part, open or not. Each change is a splice of the part's own
//! front matter; its text is never touched.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use ts_rs::TS;
use vivarium_core::{
    Document, Kit, Status, is_iso_date, mark_published, read_branch_header, split, with_front_text,
    with_planned_day, with_scheduled, with_state, word_count,
};

use crate::engine::{branch_status, reading_minutes};
use crate::error::EngineError;
use crate::payload::BranchStatus;
use crate::store::Directory;
use crate::tree::{self, Node};
use crate::undo::Written;

/// The key that says an approval was undone because the text changed after it, with the day.
pub(crate) const REOPENED: &str = "x-vivarium-reopened";
/// The key that keeps where a part was published, when the author pasted it.
pub(crate) const LINK: &str = "x-vivarium-published-link";

/// One part, as Entregas shows it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Delivery {
    /// The part's identifier.
    pub branch_id: String,
    /// Its label with its chapter.
    pub label: String,
    /// The same place on one short line.
    pub short: String,
    /// Its state.
    pub status: BranchStatus,
    /// The day it is planned for or was published.
    pub date: Option<String>,
    /// Whether it has any text.
    pub written: bool,
    /// Its reading time in minutes, when it is written.
    pub minutes: u32,
    /// Whether it was approved and its text changed afterwards.
    pub reopened: bool,
}

/// The publishable parts of a work, in the order they are published.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Deliveries {
    /// The parts.
    pub parts: Vec<Delivery>,
}

/// What the author does to one part from Entregas.
#[derive(Debug, Clone, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum DeliveryChange {
    /// Gives it a day, or takes its day away.
    Day {
        /// The day, as `YYYY-MM-DD`.
        day: Option<String>,
    },
    /// Gives it for good.
    Approve,
    /// Says it is already published.
    Publish {
        /// The day it came out.
        day: String,
        /// Where, when the author says.
        link: Option<String>,
    },
}

/// A change to one part.
#[derive(Debug, Clone, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct DeliveryMove {
    /// The part.
    pub branch_id: String,
    /// The change.
    pub change: DeliveryChange,
}

/// The publishable parts of a work with their state, day and size.
pub(crate) fn list(work: &Directory, kit: &Kit) -> Deliveries {
    let nodes = tree::scan_open(work, kit);
    let parts = nodes
        .iter()
        .enumerate()
        .filter(|(_, node)| kit.is_publishable(&node.level.id))
        .filter_map(|(at, _)| delivery(work, &nodes, at))
        .collect();
    Deliveries { parts }
}

fn delivery(work: &Directory, nodes: &[Node], at: usize) -> Option<Delivery> {
    let node = &nodes[at];
    let status = node.saved_status?;
    let source = String::from_utf8(work.read(Path::new(&node.id)).ok()?).ok()?;
    let written = word_count(split(&source).body) > 0;
    let labels = tree::trail(nodes, at);
    let from = labels.len().saturating_sub(2);
    Some(Delivery {
        branch_id: node.id.clone(),
        label: labels[from..].join(" · "),
        short: tree::short_label(nodes, at),
        status: branch_status(status),
        date: if status == Status::Stable {
            node.published_on.clone()
        } else {
            node.planned.clone()
        },
        written,
        minutes: if written {
            reading_minutes(&Document::parse(source.clone()))
        } else {
            0
        },
        reopened: status == Status::Draft && reopened_on(&source).is_some(),
    })
}

pub(crate) fn reopened_on(source: &str) -> Option<String> {
    vivarium_core::RootHeader::read(split(source).front)?
        .text(REOPENED)
        .map(str::to_owned)
}

/// The files the moves write, each with the bytes it holds now. Nothing is written here.
///
/// `approved_on` is the day a work that comes out together keeps of an approval; no other work has one.
///
/// # Errors
/// When a part is not a publishable one of the work, is published, or a day is not a day.
pub(crate) fn changed(
    work: &Directory,
    kit: &Kit,
    moves: &[DeliveryMove],
    approved_on: Option<&str>,
) -> Result<Vec<Written>, EngineError> {
    let nodes = tree::scan_open(work, kit);
    moves
        .iter()
        .map(|one| {
            let node = nodes
                .iter()
                .find(|node| node.id == one.branch_id && kit.is_publishable(&node.level.id))
                .ok_or_else(|| EngineError::NotFound(one.branch_id.clone()))?;
            let path = PathBuf::from(&node.id);
            let before = work.read(&path)?;
            let source = std::str::from_utf8(&before)
                .map_err(|_| EngineError::Invalid("the file is not UTF-8 text".to_owned()))?;
            let mut after = applied(source, &one.change, node.number)?;
            if let (DeliveryChange::Approve, Some(day)) = (&one.change, approved_on) {
                after = with_front_text(&after, crate::publication::APPROVED_ON, Some(day))
                    .ok_or_else(|| {
                        EngineError::Invalid("the branch front matter cannot be edited".to_owned())
                    })?;
            }
            Ok(Written {
                path,
                before: Some(before),
                after: Some(after.into_bytes()),
            })
        })
        .collect()
}

fn applied(
    source: &str,
    change: &DeliveryChange,
    number: Option<u32>,
) -> Result<String, EngineError> {
    let header = read_branch_header(split(source).front);
    let status = header.and_then(|info| info.status).unwrap_or(Status::Draft);
    if status == Status::Stable {
        return Err(EngineError::Invalid(
            "a published part keeps its state".to_owned(),
        ));
    }
    let next = match change {
        DeliveryChange::Day { day } => dated(source, status, day.as_deref())?,
        DeliveryChange::Approve => approved(source),
        DeliveryChange::Publish { day, link } => published(source, day, link.as_deref(), number)?,
    };
    next.ok_or_else(|| EngineError::Invalid("the branch front matter cannot be edited".to_owned()))
}

fn day_of(day: &str) -> Result<&str, EngineError> {
    is_iso_date(day).then_some(day).ok_or_else(|| {
        EngineError::Invalid("the day is not a day written as YYYY-MM-DD".to_owned())
    })
}

fn dated(source: &str, status: Status, day: Option<&str>) -> Result<Option<String>, EngineError> {
    Ok(match day {
        Some(day) if status == Status::Draft => with_planned_day(source, Some(day_of(day)?)),
        Some(day) => with_scheduled(source, day_of(day)?),
        None => with_planned_day(source, None),
    })
}

/// The source approved: with its day when it has one, and no longer said to have changed since.
pub(crate) fn approved(source: &str) -> Option<String> {
    let day = read_branch_header(split(source).front).and_then(|info| info.planned);
    let marked = match day {
        Some(day) => with_scheduled(source, &day),
        None => with_state(source, Status::Approved),
    }?;
    with_front_text(&marked, REOPENED, None)
}

fn published(
    source: &str,
    day: &str,
    link: Option<&str>,
    number: Option<u32>,
) -> Result<Option<String>, EngineError> {
    let day = day_of(day)?;
    let marked = mark_published(source, day)
        // The number it is published with is the number it keeps.
        .map(|marked| {
            number
                .and_then(|number| vivarium_core::with_number(&marked, Some(number)))
                .unwrap_or(marked)
        })
        .and_then(|marked| with_front_text(&marked, REOPENED, None));
    let link = link.map(str::trim).filter(|link| !link.is_empty());
    Ok(match link {
        Some(link) => marked.and_then(|marked| with_front_text(&marked, LINK, Some(link))),
        None => marked,
    })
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
