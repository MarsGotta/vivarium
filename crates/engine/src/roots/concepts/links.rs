//! The lines the author draws on the map between roots, kept in the front matter of the root they
//! start from. Only the keys named here change: every other byte of the file stays.
//!
//! A labelled link is an entry of `x-vivarium-links` (`to`, a work-relative path with a leading slash,
//! and an optional `label`). A link in the text of a root that the author does not want drawn is an
//! entry of `x-vivarium-hidden-links`, and a suggestion she turned down is an entry of
//! `x-vivarium-dismissed-links`; both are lists of work-relative paths. The text itself is never touched.

use std::path::Path;

use vivarium_core::{RootHeader, markdown_links, split};

use super::{OpenRoot, link_path, live_id, reference_path, relations};
use crate::error::EngineError;
use crate::kit::PreparationConfig;
use crate::payload::RootType;
use crate::store::{Directory, Store};

/// The key of the labelled links a root starts.
pub(crate) const LINKS: &str = "x-vivarium-links";
/// The key of the links in a root's text that the map does not draw.
pub(crate) const HIDDEN_LINKS: &str = "x-vivarium-hidden-links";
/// The key of the suggestions the author dismissed from a root.
pub(crate) const DISMISSED_LINKS: &str = "x-vivarium-dismissed-links";

const COLUMNS: [&str; 2] = ["to", "label"];
/// The longest label a link keeps.
const LABEL_LIMIT: usize = 80;

fn columns() -> Vec<String> {
    COLUMNS.iter().map(|column| (*column).to_owned()).collect()
}

fn not_found(id: &str) -> EngineError {
    EngineError::NotFound(id.to_owned())
}

/// A root of the work as its live id: it is read through the directory, so nothing outside the work
/// and no path with `..` reaches it.
fn root_id(directory: &Directory, id: &str) -> Result<String, EngineError> {
    let live = live_id(directory, id).ok_or_else(|| not_found(id))?;
    directory
        .read(Path::new(&live))
        .map_err(|_| not_found(id))?;
    Ok(live)
}

/// How a root is written in a link: work-relative, with a leading slash.
fn written(id: &str) -> String {
    format!("/{id}")
}

/// The words of a label: one line, within the limit. Blank means no label.
fn clean_label(label: &str) -> Result<Option<String>, EngineError> {
    let label = label.split_whitespace().collect::<Vec<_>>().join(" ");
    if label.chars().count() > LABEL_LIMIT {
        return Err(EngineError::Invalid("the label is too long".to_owned()));
    }
    Ok((!label.is_empty()).then_some(label))
}

/// Which entry of the labelled links goes to `to` with `label`, when it is there.
fn link_row(header: &RootHeader<'_>, owner: &str, to: &str, label: Option<&str>) -> Option<usize> {
    header
        .records(LINKS, &columns())
        .into_iter()
        .position(|row| {
            let [Some(raw), words] = row.as_slice() else {
                return false;
            };
            let words = words.map(str::trim).filter(|words| !words.is_empty());
            reference_path(owner, raw).is_some_and(|path| path == Path::new(to)) && words == label
        })
}

/// Which entry of a list of paths holds `to`.
fn path_row(header: &RootHeader<'_>, owner: &str, key: &str, to: &str) -> Option<usize> {
    header.records(key, &[]).into_iter().position(|row| {
        row.first()
            .copied()
            .flatten()
            .and_then(|raw| reference_path(owner, raw))
            .is_some_and(|path| path == Path::new(to))
    })
}

fn header_of(front: &str) -> Result<RootHeader<'_>, EngineError> {
    RootHeader::read(front).ok_or_else(unreadable)
}

fn unreadable() -> EngineError {
    EngineError::Invalid("the root's front matter cannot be edited".to_owned())
}

/// Rewrites the front matter of `owner` as it is now on disk, through the store. `edit` gets the root's
/// directory, its id and its whole text, and answers the new front matter, or none for no change.
fn edit_front(
    store: &mut Store,
    work: &Path,
    types: &[RootType],
    owner: &str,
    edit: impl FnOnce(&Directory, &str, &str) -> Result<Option<String>, EngineError>,
) -> Result<(), EngineError> {
    let directory = Directory::open(work)?;
    let mut root = OpenRoot::read(work, owner)?;
    let id = root.id().to_owned();
    let Some(changed) = edit(&directory, &id, root.source())? else {
        return Ok(());
    };
    let base = root.revision().to_owned();
    root.change_front(store, types, &base, |_| Some(changed))
        .map(|_| ())
}

/// Draws a labelled link from `from` to `to`; the same link twice is one.
///
/// # Errors
/// If either root is not one of the work, they are the same root, the label is too long, or the
/// front matter of `from` cannot be edited.
pub(crate) fn add_link(
    store: &mut Store,
    work: &Path,
    types: &[RootType],
    (from, to): (&str, &str),
    label: &str,
) -> Result<(), EngineError> {
    let label = clean_label(label)?;
    edit_front(store, work, types, from, |directory, owner, source| {
        let to = root_id(directory, to)?;
        if to == owner {
            return Err(EngineError::Invalid(
                "a root cannot be linked to itself".to_owned(),
            ));
        }
        let header = header_of(split(source).front)?;
        if link_row(&header, owner, &to, label.as_deref()).is_some() {
            return Ok(None);
        }
        let next = header.records(LINKS, &columns()).len();
        let cells = [Some(written(&to)), label.clone()];
        header
            .with_block_record(LINKS, next, &columns(), &cells)
            .map(Some)
            .ok_or_else(unreadable)
    })
}

/// What changes in a labelled link: the root it goes to, and its words.
pub(crate) struct LinkChange<'a> {
    pub(crate) to: Option<&'a str>,
    pub(crate) label: Option<&'a str>,
}

/// Changes the end or the words of a labelled link that `owner` starts.
///
/// # Errors
/// If the link or the new end is not found, or the front matter cannot be edited.
pub(crate) fn change_link(
    store: &mut Store,
    work: &Path,
    types: &[RootType],
    (owner, to, label): (&str, &str, &str),
    change: &LinkChange<'_>,
) -> Result<(), EngineError> {
    let label = clean_label(label)?;
    let words = change.label.map(clean_label).transpose()?;
    edit_front(store, work, types, owner, |directory, id, source| {
        let header = header_of(split(source).front)?;
        let to = root_id(directory, to)?;
        let row = link_row(&header, id, &to, label.as_deref()).ok_or_else(|| not_found(&to))?;
        let end = change
            .to
            .map(|end| root_id(directory, end))
            .transpose()?
            .filter(|end| end != id)
            .map(|end| written(&end));
        let cells = [end, words.map(Option::unwrap_or_default)];
        header
            .with_record(LINKS, row, &columns(), &cells)
            .map(Some)
            .ok_or_else(unreadable)
    })
}

/// Takes a labelled link out of the root that starts it.
///
/// # Errors
/// If the link is not there or the front matter cannot be edited.
pub(crate) fn remove_link(
    store: &mut Store,
    work: &Path,
    types: &[RootType],
    (owner, to, label): (&str, &str, &str),
) -> Result<(), EngineError> {
    let label = clean_label(label)?;
    edit_front(store, work, types, owner, |directory, id, source| {
        let header = header_of(split(source).front)?;
        let to = root_id(directory, to)?;
        let row = link_row(&header, id, &to, label.as_deref()).ok_or_else(|| not_found(&to))?;
        header
            .without_record(LINKS, row)
            .map(Some)
            .ok_or_else(unreadable)
    })
}

/// Stops the map from drawing the link in the text of `owner` that goes to `to`. The text keeps it.
///
/// # Errors
/// If the text of `owner` has no such link or the front matter cannot be edited.
pub(crate) fn hide_text_link(
    store: &mut Store,
    work: &Path,
    types: &[RootType],
    (owner, to): (&str, &str),
) -> Result<(), EngineError> {
    list_entry(store, work, types, HIDDEN_LINKS, (owner, to), true)
}

/// Remembers that the author does not want the line the scenes suggest from `owner` to `to`.
///
/// # Errors
/// If a root is not one of the work or the front matter cannot be edited.
pub(crate) fn dismiss_suggestion(
    store: &mut Store,
    work: &Path,
    types: &[RootType],
    (owner, to): (&str, &str),
) -> Result<(), EngineError> {
    list_entry(store, work, types, DISMISSED_LINKS, (owner, to), false)
}

fn list_entry(
    store: &mut Store,
    work: &Path,
    types: &[RootType],
    key: &str,
    (owner, to): (&str, &str),
    in_text: bool,
) -> Result<(), EngineError> {
    edit_front(store, work, types, owner, |directory, id, source| {
        let to = root_id(directory, to)?;
        let header = header_of(split(source).front)?;
        if in_text && !text_links_to(directory, source, id, &to) {
            return Err(EngineError::Invalid(
                "the text of this root has no such link".to_owned(),
            ));
        }
        if path_row(&header, id, key, &to).is_some() {
            return Ok(None);
        }
        let next = header.records(key, &[]).len();
        header
            .with_record(key, next, &[], &[Some(written(&to))])
            .map(Some)
            .ok_or_else(unreadable)
    })
}

/// Whether the text of `source` links to the root `to`, however the link names it.
fn text_links_to(directory: &Directory, source: &str, owner: &str, to: &str) -> bool {
    markdown_links(split(source).body)
        .filter_map(link_path)
        .filter_map(|path| reference_path(owner, &path))
        .filter_map(|path| live_id(directory, path.to_str()?))
        .any(|id| id == to)
}

/// Puts another root in place of one of the two a relationship joins, writing the new member the way
/// the file writes the others (relative to its folder).
///
/// # Errors
/// If the relationship does not join `old`, `new` cannot be one of its members, the pair already has
/// a relationship, or the front matter cannot be edited.
pub(crate) fn change_relation_end(
    store: &mut Store,
    work: &Path,
    types: &[RootType],
    config: &PreparationConfig,
    (relation, old, new): (&str, &str, &str),
) -> Result<(), EngineError> {
    let key = config.relationship_members.as_str();
    edit_front(store, work, types, relation, |directory, id, source| {
        let header = header_of(split(source).front)?;
        let (old, new) = (root_id(directory, old)?, root_id(directory, new)?);
        let members = member_paths(&header, id, key);
        let row = members
            .iter()
            .position(|member| *member == Some(old.clone()))
            .ok_or_else(|| not_found(&old))?;
        let other = members
            .iter()
            .enumerate()
            .find_map(|(at, member)| member.clone().filter(|_| at != row))
            .ok_or_else(unreadable)?;
        let joined = Pair {
            directory,
            types,
            config,
        };
        joined.check_new_end(id, &new, &other)?;
        let folder = Path::new(id).parent().unwrap_or(Path::new(""));
        let cell = relations::relative(folder, &new);
        header
            .with_record(key, row, &[], &[Some(cell)])
            .map(Some)
            .ok_or_else(unreadable)
    })
}

/// The roots a relationship's member list names, as ids, in the order it lists them.
fn member_paths(header: &RootHeader<'_>, id: &str, key: &str) -> Vec<Option<String>> {
    header
        .records(key, &[])
        .into_iter()
        .map(|row| {
            let raw = row.first().copied().flatten()?;
            reference_path(id, raw)?.to_str().map(str::to_owned)
        })
        .collect()
}

/// What a relationship needs to know to take another root as a member.
struct Pair<'a> {
    directory: &'a Directory,
    types: &'a [RootType],
    config: &'a PreparationConfig,
}

impl Pair<'_> {
    /// Whether `new` can take the place of an end of the relationship `id`, whose other end is `other`.
    fn check_new_end(&self, id: &str, new: &str, other: &str) -> Result<(), EngineError> {
        if new == other || new == id {
            return Err(EngineError::Invalid(
                "a root cannot be related to itself".to_owned(),
            ));
        }
        let kind = self
            .types
            .iter()
            .find(|kind| kind.relation)
            .ok_or_else(unreadable)?;
        let found = read_type(self.directory, new);
        let allowed = self
            .types
            .iter()
            .any(|kind| kind.relation_member && found.as_deref() == Some(kind.id.as_str()));
        if !allowed {
            return Err(EngineError::Invalid(
                "this root cannot be part of a relationship".to_owned(),
            ));
        }
        if relations::existing(self.directory, kind, self.config, new, other).is_some() {
            return Err(EngineError::Invalid(
                "this pair already has a relationship".to_owned(),
            ));
        }
        Ok(())
    }
}

fn read_type(directory: &Directory, id: &str) -> Option<String> {
    let source = String::from_utf8(directory.read(Path::new(id)).ok()?).ok()?;
    RootHeader::read(split(&source).front)?
        .text("type")
        .map(str::to_owned)
}

/// Changes the words on a relationship: the label field of its front matter, and nothing else.
///
/// # Errors
/// If the label is too long or has a line break, or the front matter cannot be edited.
pub(crate) fn change_relation_label(
    store: &mut Store,
    work: &Path,
    types: &[RootType],
    config: &PreparationConfig,
    (relation, label): (&str, &str),
) -> Result<(), EngineError> {
    let label = clean_label(label)?.unwrap_or_default();
    edit_front(store, work, types, relation, |_, _, source| {
        header_of(split(source).front)?
            .with_text(&config.relationship_label, &label)
            .map(Some)
            .ok_or_else(unreadable)
    })
}
