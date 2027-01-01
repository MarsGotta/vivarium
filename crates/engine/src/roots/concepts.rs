//! One root held open, as it was read from its file, and the names the rest of the engine asks of the roots.

mod aliases;
mod card;
mod files;
mod graph;
mod groups;
mod links;
mod listing;
mod order;
mod paths;
mod preparation;
mod relations;
mod retire;
mod saving;
mod sources;
mod summary;
mod words;

pub(crate) use aliases::KEPT_ALIASES;
pub(crate) use aliases::kept_aliases;
pub(crate) use card::OWN_FIELDS;
pub(crate) use card::sheet_pair;
pub(crate) use files::create;
pub(crate) use files::create_text;
pub(crate) use files::delete;
pub(crate) use files::proposed_root;
pub(crate) use files::removal;
pub(crate) use files::root_slug;
pub(crate) use files::template;
pub(crate) use graph::{RootGraph, TEXT_LINK, link_path, mentioned_ids};
pub(crate) use groups::{create_group, index_files, membership, move_to_group, points_to};
pub(crate) use links::{
    DISMISSED_LINKS, HIDDEN_LINKS, LINKS, LinkChange, add_link, change_link, change_relation_end,
    change_relation_label, dismiss_suggestion, hide_text_link, remove_link, repair_link,
};
pub(crate) use listing::Searched;
pub(crate) use listing::catalogue;
pub(crate) use listing::root_files;
pub(crate) use listing::root_texts;
pub(crate) use listing::search_files;
pub(crate) use order::reorder;
pub(crate) use paths::linked_now;
pub(crate) use paths::live_id;
pub(crate) use paths::reference_path;
pub(crate) use preparation::preparation_roots;
pub(crate) use relations::{create_relation, relation_pairs, relative};
pub(crate) use retire::stamp_verified;
pub(crate) use saving::edit_text;
pub(crate) use sources::RootSource;
pub(crate) use sources::agent_read;
pub(crate) use sources::agent_root;
pub(crate) use sources::kept_back;
pub(crate) use sources::kept_from_team;
pub(crate) use sources::root_sources;
pub(crate) use sources::withheld;
pub(crate) use words::Said;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use card::own_fields;
use files::no_filename;
use paths::{root_path, supersession};
use sources::read_root_source;
use summary::summary;
use vivarium_core::{Document, RootHeader};

use crate::base::error::EngineError;
use crate::store;

/// The names of what the roots of one reading of the whole work point at, by path, so that a root that many name is read once.
type ReferenceNames = Arc<Mutex<BTreeMap<PathBuf, Option<String>>>>;

#[derive(Clone)]
pub(crate) struct OpenRoot {
    work: PathBuf,
    id: String,
    document: Document,
    revision: String,
    /// The revision its text was read or last saved at, which the page that shows it says when it saves.
    given: String,
    invalid_utf8: bool,
    /// Shared with the other roots of a reading of the whole work; none for a root read alone.
    names: Option<ReferenceNames>,
}

impl OpenRoot {
    /// The file it is.
    pub(crate) fn path(&self) -> PathBuf {
        self.work.join(&self.id)
    }

    pub(crate) fn id(&self) -> &str {
        &self.id
    }

    pub(crate) fn read(work: &Path, id: &str) -> Result<Self, EngineError> {
        let directory = store::Directory::open(work)?;
        let id = live_id(&directory, id).ok_or_else(|| EngineError::NotFound(id.to_owned()))?;
        let path = root_path(work, &id)?;
        let bytes = directory.read(path.strip_prefix(work).map_err(std::io::Error::other)?)?;
        Ok(Self::holding(work, id, &bytes))
    }

    fn holding(work: &Path, id: String, bytes: &[u8]) -> Self {
        let text = String::from_utf8_lossy(bytes);
        let invalid_utf8 = matches!(text, std::borrow::Cow::Owned(_));
        let revision = store::hash(bytes);
        Self {
            work: work.to_owned(),
            id,
            document: Document::parse(text.into_owned()),
            given: revision.clone(),
            revision,
            invalid_utf8,
            names: None,
        }
    }

    /// This reading with its text as `open` holds it, whose page knows its blocks so: a reading names them by their place. None
    /// when it is another root or its text is another.
    pub(crate) fn named_as(&self, open: &Self) -> Option<Self> {
        if !self.matches(&open.work, &open.id) {
            return None;
        }
        let document = open.document.clone().with_front(self.document.front());
        (document.source() == self.source()).then(|| Self {
            document,
            given: open.given.clone(),
            ..self.clone()
        })
    }

    /// This root, held for its page, as `read` finds the same bytes: in its file, or where another program moved it. Its blocks
    /// keep the names the page knows them by. None for any other reading.
    pub(crate) fn kept_as(self, read: &Self) -> Option<Self> {
        (self.work == read.work && self.revision == read.revision).then(|| Self {
            id: read.id.clone(),
            ..self
        })
    }

    /// The root as it last could be read, when what its file holds now cannot: `good` says so from its place and its bytes.
    pub(crate) fn or_good(self, good: impl Fn(&str, &[u8]) -> Option<Vec<u8>>) -> Self {
        let bytes = store::Directory::open(&self.work)
            .and_then(|work| work.read(Path::new(&self.id)))
            .unwrap_or_default();
        match good(&self.id, &bytes) {
            Some(good) => Self::holding(&self.work, self.id, &good),
            None => self,
        }
    }

    pub(crate) fn revision(&self) -> &str {
        &self.revision
    }

    pub(crate) fn source(&self) -> &str {
        self.document.source()
    }

    fn header(&self) -> Option<RootHeader<'_>> {
        (!self.invalid_utf8)
            .then(|| RootHeader::read(self.document.front()))
            .flatten()
    }

    fn header_of<'a>(&self, front: &'a str) -> Option<RootHeader<'a>> {
        (!self.invalid_utf8)
            .then(|| RootHeader::read(front))
            .flatten()
    }

    pub(crate) fn matches(&self, work: &Path, id: &str) -> bool {
        self.work == work && self.id == id
    }
}

fn unreadable() -> EngineError {
    EngineError::Invalid("the root has unreadable front matter".to_owned())
}
