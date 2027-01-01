//! What the interface is told of this domain: the types it receives and sends.

use std::collections::BTreeMap;

use serde::Serialize;
use ts_rs::{Config, TS};

use crate::roots::property_views::PropertyView;

pub(crate) fn declarations(config: &Config) -> [String; 5] {
    [
        DatePart::decl(config),
        Understanding::decl(config),
        RootMoments::decl(config),
        MomentRoot::decl(config),
        FirstMention::decl(config),
    ]
}

/// E162 · what the words of a moment are understood to say, shown before they are saved.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase", tag = "kind")]
pub enum Understanding {
    /// A day, month, year, century or span, with whether it is only rough.
    Date {
        from: DatePart,
        to: DatePart,
        approximate: bool,
        /// How a year before the era is written, «a. C.».
        era: String,
        /// A whole stretch of time was named, a century, rather than a date in it.
        epoch: bool,
    },
    /// The story's own time, «día 3», which the Chronology already places.
    Story,
    /// Not understood: kept as text, and left out of the Chronology.
    Text,
}

/// As much of a date as was said.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct DatePart {
    pub year: Option<u32>,
    pub before_era: bool,
    pub month: Option<u8>,
    pub day: Option<u8>,
}

/// E162 · what the chronology of a work with no days of its own reads of its roots.
#[derive(Debug, Clone, Default, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct RootMoments {
    /// The roots that hold a moment, each with those properties.
    pub roots: Vec<MomentRoot>,
    /// What the words of each moment are understood to say, by the words.
    #[ts(type = "Record<string, Understanding>")]
    pub understood: BTreeMap<String, Understanding>,
}

/// The properties of a root that hold a moment.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct MomentRoot {
    pub id: String,
    pub properties: Vec<PropertyView>,
}

/// Where a root is first named, reading the work in its order.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct FirstMention {
    pub root_id: String,
    pub branch_id: String,
    /// The position of its paragraph in the branch.
    pub paragraph: usize,
}
