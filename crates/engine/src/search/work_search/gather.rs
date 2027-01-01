//! Every file of a work the search looks at, in the order its results are shown, each as the passages it
//! says.

mod conversations;
mod documents;
mod material;
mod parts;
mod roots;

use std::path::Path;
use std::sync::Arc;

use vivarium_core::{Document, Findable, Kit};

use super::lines::lines_of;
use super::types::{SearchArea, SearchGroup, SearchPlace, SearchSpot, SearchUnread};
use super::{Memory, Turn};
use crate::kit::DecisionsConfig;
use crate::kit::payload::RootType;
use crate::store::Directory;
use crate::tree::payload::WorkDocument;

/// One stretch of text a file says.
pub(crate) struct Passage {
    pub(crate) spot: SearchSpot,
    /// A name or a title: it gives a result only when nothing else in its file says it.
    pub(crate) head: bool,
    pub(crate) section: Option<String>,
    pub(crate) text: Findable,
}

impl Passage {
    pub(crate) fn new(spot: SearchSpot, text: String) -> Self {
        Self {
            spot,
            head: false,
            section: None,
            text: Findable::new(text),
        }
    }

    pub(crate) fn head(spot: SearchSpot, text: String) -> Self {
        Self {
            head: true,
            ..Self::new(spot, text)
        }
    }
}

/// The passages of the blocks of a Markdown text.
pub(super) fn block_passages(source: String, verse: bool) -> Vec<Passage> {
    lines_of(&Document::parse_as(source, verse))
        .into_iter()
        .map(|line| Passage {
            section: line.section,
            ..Passage::new(
                SearchSpot::Block {
                    id: line.id,
                    index: line.index,
                    offset: line.offset,
                },
                line.text,
            )
        })
        .collect()
}

/// What a file holds, as it is kept while the file does not change.
#[derive(Clone)]
pub(crate) struct Parsed {
    /// The place, for a file that says it all by itself.
    pub(crate) place: Option<SearchPlace>,
    pub(crate) passages: Arc<Vec<Passage>>,
}

impl Parsed {
    pub(super) fn of(place: Option<SearchPlace>, passages: Vec<Passage>) -> Self {
        Self {
            place,
            passages: Arc::new(passages),
        }
    }
}

/// One file of the work.
pub(crate) struct Doc {
    pub(crate) place: SearchPlace,
    /// The group it folds under, when its place folds.
    pub(crate) group: Option<SearchGroup>,
    pub(crate) passages: Arc<Vec<Passage>>,
}

/// Everything there is to search, and what could not be read.
#[derive(Default)]
pub(crate) struct Gathered {
    pub(crate) docs: Vec<Doc>,
    pub(crate) unread: Vec<SearchUnread>,
}

impl Gathered {
    pub(super) fn add(&mut self, place: SearchPlace, parsed: Parsed) {
        self.docs.push(Doc {
            place,
            group: None,
            passages: parsed.passages,
        });
    }

    pub(super) fn missed(&mut self, area: SearchArea, id: &str, label: String) {
        self.unread.push(SearchUnread {
            area,
            id: id.to_owned(),
            label,
            parent_label: None,
        });
    }
}

/// What a reading of a work needs to know about it.
pub(crate) struct Reading<'a> {
    pub(crate) memory: &'a Memory,
    pub(crate) space: &'a Path,
    pub(crate) work: Directory,
    pub(crate) kit: &'a Kit,
    pub(crate) types: &'a [RootType],
    pub(crate) notebook: Option<DecisionsConfig>,
    pub(crate) documents: Vec<WorkDocument>,
}

/// Reads the whole work, place by place; none when a newer search started meanwhile.
pub(crate) fn gather(reading: &Reading<'_>, turn: Option<&Turn<'_>>) -> Option<Gathered> {
    let steps: [fn(&Reading<'_>, &mut Gathered); 5] = [
        parts::read,
        roots::read,
        documents::read,
        material::read,
        conversations::read,
    ];
    let mut gathered = Gathered::default();
    for step in steps {
        step(reading, &mut gathered);
        if turn.is_some_and(Turn::is_over) {
            return None;
        }
    }
    // The roots' walk also reads the notebook, so its entries are put after the documents here.
    gathered.docs.sort_by_key(|doc| {
        SearchArea::ALL
            .iter()
            .position(|area| *area == doc.place.area())
    });
    Some(gathered)
}

/// The name a file gives itself, read as well as it can be, else the file's own.
pub(super) fn said_name(work: &Directory, file: &Path) -> String {
    let bytes = work.read(file).unwrap_or_default();
    let source = String::from_utf8_lossy(&bytes);
    let front = vivarium_core::split(&source).front;
    vivarium_core::yaml_text(front, "title")
        .filter(|title| !title.trim().is_empty())
        .unwrap_or_else(|| {
            file.file_stem()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned()
        })
}
