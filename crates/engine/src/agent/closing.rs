//! What closing a part looks at, with no model: the memories whose anchor moved on, and the corrections
//! the author made over and over in the part. Both are facts the files and the outcomes hold, so they are
//! found by code. Nothing here applies anything: the audit gives invalidation proposals for the tray.

use std::collections::BTreeMap;
use std::io;
use std::path::{Component, Path};

use serde::Serialize;
use vivarium_core::{RootHeader, field, split};

use super::layers::Layers;
use super::memory::{self, AgentLayer, MemoryStatus};
use super::records;
use super::tray::{self, Stored, TrayKind, TrayOperation};
use crate::roots;
use crate::store::{self, Directory};

const MOVED: &str = "La parte desde la que valía ya no está.";
const CHANGED: &str = "La parte desde la que valía ha cambiado desde que se guardó este recuerdo.";
const GONE: &str = "La raíz de la que habla este recuerdo ya no está.";
const OBSOLETE: &str = "La raíz de la que habla este recuerdo ha quedado obsoleta.";

/// One suggestion the author rejected or corrected, as the outcomes or her corrections kept it.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub(crate) struct Rejection {
    pub(crate) quote: String,
    pub(crate) proposed: String,
    /// Why she rejected it, when she said.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) reason: Option<String>,
    /// What she wrote instead, when she changed the words before accepting.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) kept: Option<String>,
}

/// The rejections of one label in a part.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub(crate) struct Group {
    pub(crate) label: String,
    pub(crate) rejected: Vec<Rejection>,
}

/// The labels the author rejected `after` times or more in `part`, with what she rejected.
pub(crate) fn rejections(work: &Directory, part: &str, after: u32) -> Vec<Group> {
    let mut by_label: BTreeMap<String, Vec<Rejection>> = BTreeMap::new();
    for line in records::outcomes(work) {
        let text = |key: &str| line[key].as_str().unwrap_or_default().to_owned();
        if line["outcome"] == "rejected" && line["part"] == part && !text("label").is_empty() {
            by_label.entry(text("label")).or_default().push(Rejection {
                quote: text("quote"),
                proposed: text("proposed"),
                ..Rejection::default()
            });
        }
    }
    by_label
        .into_iter()
        .filter(|(_, rejected)| u32::try_from(rejected.len()).is_ok_and(|count| count >= after))
        .map(|(label, rejected)| Group { label, rejected })
        .collect()
}

/// A path the work can hold: relative, with nothing above it.
fn inside(path: &str) -> bool {
    Path::new(path)
        .components()
        .all(|part| matches!(part, Component::Normal(_)))
}

/// The part a memory holds from, when it is gone or its text is not what it was.
fn part_moved(front: &str, layer: AgentLayer, work: &Directory) -> Option<&'static str> {
    if layer != AgentLayer::Work {
        return None;
    }
    let from = field(front, "valid-from").filter(|from| inside(from))?;
    match work.read(Path::new(&from)) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => Some(MOVED),
        Ok(bytes) => field(front, "valid-from-hash")
            .filter(|saved| *saved != store::hash(&bytes))
            .map(|_| CHANGED),
        Err(_) => None,
    }
}

/// The root a memory is about, when it is gone or obsolete.
fn root_gone(front: &str, sources: &[roots::RootSource]) -> Option<&'static str> {
    let root = field(front, "root")?;
    match sources.iter().find(|source| source.id == root) {
        None => Some(GONE),
        Some(source) => RootHeader::read(split(&source.source).front)
            .is_some_and(|header| header.status() == "deprecated")
            .then_some(OBSOLETE),
    }
}

/// Why a memory no longer has what it stood on, when it does not.
fn gone_stale(
    text: &str,
    layer: AgentLayer,
    work: &Directory,
    sources: &[roots::RootSource],
) -> Option<&'static str> {
    let front = split(text).front;
    part_moved(front, layer, work).or_else(|| root_gone(front, sources))
}

/// An invalidation for every accepted memory whose part changed or whose root is obsolete, unless one
/// already waits. Nothing is applied.
pub(crate) fn audit(
    layers: &Layers,
    work: &Directory,
    (branch, now): (&str, &str),
) -> Vec<(AgentLayer, Stored)> {
    let sources = roots::root_sources(work);
    let mut found = Vec::new();
    for entry in memory::entries(layers)
        .into_iter()
        .filter(|entry| entry.status == Some(MemoryStatus::Accepted))
    {
        let Ok(text) = memory::text_of(layers, entry.layer, &entry.slug) else {
            continue;
        };
        let target = format!("memory/{}", entry.slug);
        let waits = tray::waiting(layers, entry.layer)
            .iter()
            .any(|held| held.target == target && held.operation == TrayOperation::Invalidate);
        let Some(reason) = gone_stale(&text, entry.layer, work, &sources).filter(|_| !waits) else {
            continue;
        };
        found.push((
            entry.layer,
            Stored {
                id: crate::random::uuid().unwrap_or_default(),
                kind: TrayKind::Memory,
                target,
                operation: TrayOperation::Invalidate,
                title: entry.title,
                label: field(split(&text).front, "type").unwrap_or_default(),
                text: reason.to_owned(),
                source: format!("audit: the part {branch} was closed"),
                by: "engine".to_owned(),
                from_archive: false,
                created: now.to_owned(),
                valid_from: None,
                valid_from_hash: None,
                root: None,
                base: Some(store::hash(text.as_bytes())),
                offered: false,
                example: None,
            },
        ));
    }
    found
}
