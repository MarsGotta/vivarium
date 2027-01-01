//! The parts of a work as Entregas shows them, and what the author changes there: the day, the
//! approval and the publication of any part, open or not. Each change is a splice of the part's own
//! front matter; its text is never touched.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use ts_rs::TS;
use vivarium_core::{
    Kit, Status, is_iso_date, read_branch_header, split, with_planned_day, with_scheduled,
    word_count,
};

use crate::base::error::EngineError;
use crate::publishing::publication::{self, Part};
use crate::store::Directory;
use crate::store::undo::Written;
use crate::text::blocks::reading_minutes;
use crate::tree::nodes::{branch_status, reopened_on};
use crate::tree::payload::BranchStatus;
use crate::tree::{self, Node};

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
    let parts = publication::parts(&nodes, kit)
        .filter_map(|part| delivery(work, &nodes, &part))
        .collect();
    Deliveries { parts }
}

fn delivery(work: &Directory, nodes: &[Node], part: &Part<'_>) -> Option<Delivery> {
    let node = part.node;
    let source = String::from_utf8(work.read(Path::new(&node.id)).ok()?).ok()?;
    let written = word_count(split(&source).body) > 0;
    Some(Delivery {
        branch_id: node.id.clone(),
        label: publication::label(nodes, part.at),
        short: tree::short_label(nodes, part.at),
        status: branch_status(part.status),
        date: part.date().map(str::to_owned),
        written,
        minutes: if written {
            reading_minutes(&node.document(source.clone()))
        } else {
            0
        },
        reopened: part.status == Status::Draft && reopened_on(&source).is_some(),
    })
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
            let after = applied(source, &one.change, node.number, approved_on)?;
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
    approved_on: Option<&str>,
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
        DeliveryChange::Approve => publication::approved(source, approved_on),
        DeliveryChange::Publish { day, link } => {
            let link = link
                .as_deref()
                .map(str::trim)
                .filter(|link| !link.is_empty());
            publication::published(source, day_of(day)?, number, link)
        }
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
