//! The roots as they are read to go to the team, and the ones that never go to it.

use std::path::{Component, Path};

use serde::Serialize;
use vivarium_core::{RootHeader, split};

use super::paths::{is_assets_folder, live_id, succession, supersession};
use super::summary::summary;
use crate::roots::payload::RootSummary;
use crate::store;
use crate::store::layout::{DIRECTORY, concept, visible_component};

#[derive(Serialize)]
pub(crate) struct RootSource {
    pub(crate) id: String,
    pub(crate) name: String,
    pub(crate) source: String,
    #[serde(skip)]
    pub(super) aliases: Vec<String>,
    /// The file with its properties said as the old fields, when it has them.
    #[serde(skip)]
    seen: Option<String>,
}

impl RootSource {
    pub(crate) fn aliases(&self) -> impl Iterator<Item = &str> {
        self.aliases.iter().map(String::as_str)
    }

    /// Turns what is read into what holds at `telling`'s branch.
    pub(crate) fn tell(&mut self, telling: &crate::roots::Telling<'_>) {
        let parts = split(&self.source);
        self.seen = Some(format!(
            "{}{}{}",
            parts.bom,
            telling.seen(&self.id, parts.front),
            parts.body
        ));
    }

    /// The text to read from: never the one to write over.
    pub(crate) fn seen(&self) -> &str {
        self.seen.as_deref().unwrap_or(&self.source)
    }

    pub(crate) fn summary(&self, header: &RootHeader<'_>) -> RootSummary {
        summary(
            &self.id,
            Some(header),
            &[],
            store::hash(self.source.as_bytes()),
        )
    }
}

/// Whether the author set the root to never go to the team, asked of its file as it is saved. A header
/// that cannot be read cannot say it may go, so it does not.
pub(crate) fn withheld(source: &str) -> bool {
    RootHeader::read(split(source).front).is_none_or(|header| header.context() == "never")
}

/// Whether `id` names a root that does not go to the team, or one that cannot be read to know it may.
/// A root that was replaced is still what it was: it does not go if it, or any that came after, does not.
pub(crate) fn kept_from_team(work: &store::Directory, id: &str) -> bool {
    let id = id.trim_start_matches('/');
    Path::new(id).starts_with(DIRECTORY)
        && succession(work, id).is_none_or(|roots| {
            roots.iter().any(|root| {
                let source = work.read(Path::new(root)).ok();
                source
                    .and_then(|source| String::from_utf8(source).ok())
                    .is_none_or(|source| withheld(&source))
            })
        })
}

pub(crate) fn agent_root(work: &store::Directory, id: &str) -> Option<String> {
    agent_read(work, id).map(|(_, source)| source)
}

/// The root that `id` names now, with its file: the two are resolved at once, so that what the file
/// says relatively is read from where it is.
pub(crate) fn agent_read(work: &store::Directory, id: &str) -> Option<(String, String)> {
    let live = live_id(work, id)?;
    read_root_source(work, &live).map(|root| (live, root.source))
}

pub(super) fn read_root_source(work: &store::Directory, id: &str) -> Option<RootSource> {
    let path = Path::new(id);
    if !path.starts_with(DIRECTORY) || !concept(path) || !path.components().all(visible_component) {
        return None;
    }
    if path.ancestors().skip(1).any(is_assets_folder) {
        return None;
    }
    let source = String::from_utf8(work.read(path).ok()?).ok()?;
    let header = RootHeader::read(split(&source).front)?;
    if supersession(&header).is_some() {
        return None;
    }
    let root = summary(id, Some(&header), &[], String::new());
    drop(header);
    let seen = match crate::roots::seen_file(&source) {
        std::borrow::Cow::Borrowed(_) => None,
        std::borrow::Cow::Owned(seen) => Some(seen),
    };
    work.is_current().then_some(RootSource {
        id: root.id,
        name: root.name,
        source,
        aliases: root.aliases,
        seen,
    })
}

/// The id and the name of every root that does not go to the team, by the rule of [`kept_from_team`]: the
/// replaced ones and the ones that cannot be read are here too, though no list of roots shows them.
pub(crate) fn kept_back(work: &store::Directory) -> Vec<(String, String)> {
    let mut found = Vec::new();
    scan_kept_back(work, Path::new(DIRECTORY), &mut found);
    found
}

fn scan_kept_back(work: &store::Directory, folder: &Path, found: &mut Vec<(String, String)>) {
    for (name, directory) in work.entries(folder).unwrap_or_default() {
        if !visible_component(Component::Normal(&name)) {
            continue;
        }
        let path = folder.join(name);
        if directory {
            scan_kept_back(work, &path, found);
        } else if let Some(id) = path.to_str().filter(|_| concept(&path))
            && kept_from_team(work, id)
        {
            found.push((id.to_owned(), name_of(work, id)));
        }
    }
}

/// What a root file is called, whatever its state.
fn name_of(work: &store::Directory, id: &str) -> String {
    let source = work.read(Path::new(id)).ok();
    let source = source.and_then(|source| String::from_utf8(source).ok());
    let source = source.unwrap_or_default();
    let header = RootHeader::read(split(&source).front);
    summary(id, header.as_ref(), &[], String::new()).name
}

pub(crate) fn root_sources(work: &store::Directory) -> Vec<RootSource> {
    let mut roots = Vec::new();
    scan_root_sources(work, Path::new(DIRECTORY), &mut roots);
    roots.sort_by(|left, right| left.id.cmp(&right.id));
    roots
}

fn scan_root_sources(work: &store::Directory, folder: &Path, roots: &mut Vec<RootSource>) {
    for (name, directory) in work.entries(folder).unwrap_or_default() {
        if !visible_component(Component::Normal(&name)) {
            continue;
        }
        let path = folder.join(name);
        if directory && !is_assets_folder(&path) {
            scan_root_sources(work, &path, roots);
        } else if let Some(id) = path.to_str()
            && let Some(root) = read_root_source(work, id)
        {
            roots.push(root);
        }
    }
}
