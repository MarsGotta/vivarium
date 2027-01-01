//! The line a root gives in a list, and the name it goes by when its header cannot be used.

use std::path::Path;

use vivarium_core::{RootHeader, field, split};

use super::groups;
use crate::kit::payload::RootType;
use crate::roots::payload::{RootContext, RootSummary};

pub(super) fn summary(
    id: &str,
    header: Option<&RootHeader<'_>>,
    types: &[RootType],
    revision: String,
) -> RootSummary {
    let path = Path::new(id);
    let fallback_type = path.components().nth(1).and_then(|part| {
        types
            .iter()
            .find(|kind| part.as_os_str() == Path::new(&kind.folder).as_os_str())
            .map(|kind| kind.id.as_str())
    });
    let text = |key| header.and_then(|header| header.text(key));
    RootSummary {
        id: id.to_owned(),
        revision,
        type_id: text("type")
            .or(fallback_type)
            .unwrap_or_default()
            .to_owned(),
        name: displayed_name(id, header).to_owned(),
        aliases: header.map_or_else(Vec::new, RootHeader::aliases),
        former_names: header.map_or_else(Vec::new, RootHeader::former_names),
        uncounted_aliases: Vec::new(),
        group_id: groups::membership(path),
        order: header.and_then(RootHeader::order),
        malformed: header.is_none(),
        deprecated: header.is_some_and(|header| header.status() == "deprecated"),
        picture: header.and_then(|header| header.picture().map(str::to_owned)),
        context: header.map_or(RootContext::Detected, |header| {
            RootContext::of(header.context())
        }),
    }
}

pub(super) fn displayed_name<'a>(id: &'a str, header: Option<&'a RootHeader<'_>>) -> &'a str {
    header
        .and_then(|header| header.text("title"))
        .filter(|name| !name.trim().is_empty())
        .or_else(|| Path::new(id).file_stem().and_then(|stem| stem.to_str()))
        .unwrap_or(id)
}

/// The title a root whose header cannot be used as one still says, read line by line, in place of its file name.
pub(super) fn named(stem: &str, source: &str) -> String {
    let front = split(source).front;
    let readable = RootHeader::fault(front) == Some(vivarium_core::HeaderFault::MissingType);
    field(front, "title")
        .filter(|title| readable && !title.trim().is_empty())
        .unwrap_or_else(|| stem.to_owned())
}
