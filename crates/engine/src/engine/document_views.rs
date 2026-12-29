//! The Vista of the work's documents and of the practice guide (P19): what the engine reads in their text for the
//! view, and the two changes a view makes to one paragraph («Decidir», «Descartar»), each one write of the file
//! through the store over the bytes the editor was based on.

use std::path::Path;
use std::sync::Arc;

use vivarium_core::{Day, Document, MentionNames, decide_paragraph, discard_paragraph, set_dial};

use super::{State, lock};
use crate::Engine;
use crate::document_views::{
    DocumentView, DocumentViewAction, DocumentViewData, DocumentViewReceipt, ViewContext,
    ViewLinks, ZeedDecisionState, ZeedView, decided_since, generic, guide, zeed,
};
use crate::error::EngineError;
use crate::payload::{DocumentKind, RootCatalogue};
use crate::point_of_view::Narrators;
use crate::roots::{self, RootNames};
use crate::store::{self, Directory, Stamp};
use crate::{kit, tree};

/// A document as a view reads it: its blocks with the ids the editor holds, the revision and the file.
struct Source {
    document: Arc<Document>,
    revision: String,
    path: std::path::PathBuf,
}

impl Engine {
    /// What the Vista of one of the work's documents shows, read from its text. When the document is the one open
    /// in the editor, its blocks carry the ids the editor holds, so that a card names the paragraph the editor
    /// edits. Nothing is written.
    ///
    /// # Errors
    /// When the work or the document is not there, or its file is not text.
    pub fn document_view(
        &self,
        work_id: &str,
        document_id: &str,
        today: &str,
    ) -> Result<DocumentViewData, EngineError> {
        let kind = tree::document_kind(document_id)
            .ok_or_else(|| EngineError::NotFound(document_id.to_owned()))?;
        let work = self.work(work_id)?;
        let source = self.view_source(&work, work_id, document_id)?;
        let kit = self.work_kit(&work);
        let words = kit::view_words(&kit);
        let catalogue = roots::catalogue(&work, &self.root_types_for(&work))?;
        let names = names_of(&catalogue);
        let threads = threads(&work, &kit);
        let context = ViewContext {
            words: &words,
            names: &names,
            threads: &threads,
            links: links(&work, &catalogue, &kit),
            today: day_of(today),
        };
        let document = &source.document;
        let view = match kind {
            DocumentKind::Zeed => {
                let mut view = zeed(document, context);
                self.fill_history(&mut view, &source, &words);
                DocumentView::Zeed {
                    zeed: Box::new(view),
                }
            }
            DocumentKind::Tone => self.tone_document_view(&work, document, &context, &catalogue),
            DocumentKind::Outline => self
                .outline_document_view(
                    &work,
                    document,
                    &super::outline_views::OutlineContext {
                        kit: &kit,
                        words: &words,
                        names: &names,
                        catalogue: &catalogue,
                    },
                )
                .unwrap_or_else(|| DocumentView::Outline {
                    view: generic(document, &context),
                    outline: None,
                }),
            DocumentKind::WhereWeAre => DocumentView::WhereWeAre {
                view: generic(document, &context),
            },
        };
        Ok(DocumentViewData {
            updated_at: self.updated_at(&source.path),
            revision: source.revision,
            view,
        })
    }

    /// What the Vista of the practice guide shows, read from its text with the ids the editor holds. Nothing is
    /// written.
    ///
    /// # Errors
    /// When the app was not launched on a space, or the guide cannot be read.
    pub fn guide_view(&self) -> Result<DocumentViewData, EngineError> {
        let relative = super::space_documents::guide_path(self)?;
        let state = lock(&self.state);
        let root = state.root()?.to_path_buf();
        // On the phone a view reads the file, and leaves the writing screen's blocks to it.
        let editors = state.space_open.as_ref().filter(|_| !self.phone);
        let (document, revision) = match editors.and_then(|open| open.guide()) {
            Some(opened) => opened,
            None => {
                let bytes = Directory::open(&root)?.read(&relative).unwrap_or_default();
                let source = String::from_utf8(bytes)
                    .map_err(|_| EngineError::Invalid("the file is not UTF-8 text".to_owned()))?;
                let revision = store::hash(source.as_bytes());
                (Arc::new(Document::parse(source)), revision)
            }
        };
        drop(state);
        let words = kit::view_words(&self.kit);
        let names = MentionNames::default();
        let context = ViewContext {
            words: &words,
            names: &names,
            threads: &[],
            links: ViewLinks::default(),
            today: None,
        };
        let log = self.practice_log(document.source());
        Ok(DocumentViewData {
            updated_at: self.updated_at(&root.join(relative)),
            revision,
            view: DocumentView::Guide {
                guide: Box::new(guide(&document, &context, &log)),
            },
        })
    }

    /// Makes one change a view asks of one paragraph of the open document: «Decidir» rewrites its proposal as a
    /// decision made `today` (`YYYY-MM-DD`), «Descartar» takes it out of the file. The file is written only over the
    /// bytes the editor was based on, and every byte outside the paragraph stays.
    ///
    /// # Errors
    /// When the document is not the open one, when its file changed outside since it was read (nothing is written),
    /// when the paragraph is not there or has nothing to decide, or when the folder does not let the file be written.
    pub fn document_view_action(
        &self,
        work_id: &str,
        document_id: &str,
        base: &str,
        action: &DocumentViewAction,
        today: &str,
    ) -> Result<DocumentViewReceipt, EngineError> {
        let mut state = lock(&self.state);
        let work = state.work(work_id)?;
        let _files = store::review::lock(&work)?;
        let words = kit::view_words(&self.work_kit(&work));
        // On the phone a view's change is made beside the part being written, which stays open: its next save then finds
        // another file, or its own untouched.
        let beside = self.phone.then(|| {
            let good = |now: &[u8]| state.good_text(work_id, document_id, now);
            self.read_branch(&work, (work_id, document_id), None, good)
        });
        let mut beside = beside.transpose()?.map(|(_, open)| open);
        let State {
            open,
            reported,
            store,
            ..
        } = &mut *state;
        let open = beside
            .as_mut()
            .or(open.as_mut())
            .filter(|open| open.work_id == work_id && open.branch_id == document_id)
            .ok_or_else(|| EngineError::Invalid("the document is not the open one".to_owned()))?;
        if open.hash != base {
            return Err(EngineError::ExternalEditConflict);
        }
        open.read_revision(base)?;
        let changed = changed_text(&open.document, action, &words, today)?;
        let receipt = super::scenes::commit(store, open, &work, base, changed, None)?;
        *reported = None;
        Ok(DocumentViewReceipt {
            revision: receipt.revision,
        })
    }

    /// The document's blocks: the open one's, whose ids the editor holds, or the file's as it is on disk.
    fn view_source(
        &self,
        work: &Path,
        work_id: &str,
        document_id: &str,
    ) -> Result<Source, EngineError> {
        let state = lock(&self.state);
        // On the phone a view and its change both number the file's own blocks (see `document_view_action`).
        if let Some(open) = state
            .open
            .as_ref()
            .filter(|open| !self.phone && open.work_id == work_id && open.branch_id == document_id)
        {
            return Ok(Source {
                document: open.document.clone(),
                revision: open.hash.clone(),
                path: open.path.clone(),
            });
        }
        drop(state);
        let path = tree::resolve(work, document_id)
            .ok_or_else(|| EngineError::NotFound(document_id.to_owned()))?;
        let bytes = Directory::open(work)?.read(Path::new(document_id))?;
        let good = self.good_text(work_id, document_id, &bytes);
        let source = String::from_utf8(good.unwrap_or(bytes))
            .map_err(|_| EngineError::Invalid("the file is not UTF-8 text".to_owned()))?;
        Ok(Source {
            revision: store::hash(source.as_bytes()),
            document: Arc::new(Document::parse(source)),
            path,
        })
    }

    /// The day each decision that says no day of its own was first decided in the file's versions: one read of the
    /// versions for each revision of the file, kept under `.vivarium/cache/`.
    fn fill_history(&self, view: &mut ZeedView, source: &Source, words: &vivarium_core::ViewWords) {
        let asked: Vec<String> = view
            .decisions
            .iter()
            .filter(|card| matches!(card.state, ZeedDecisionState::Decided { on: None }))
            .map(|card| card.title.clone())
            .filter(|title| !title.is_empty())
            .collect();
        let Ok(root) = self.root() else {
            return;
        };
        let days = decided_since(&root, &source.path, &source.revision, words, &asked);
        for card in &mut view.decisions {
            if matches!(card.state, ZeedDecisionState::Decided { on: None }) {
                card.decided_in_history = days.get(&card.title).copied();
            }
        }
    }

    /// When the file's last saved version was made, or, with none, when the file last changed.
    fn updated_at(&self, path: &Path) -> u32 {
        let saved = self
            .root()
            .ok()
            .and_then(|root| store::list(&root, path))
            .and_then(|versions| versions.first().map(|version| version.at));
        saved.unwrap_or_else(|| Stamp::of(path).map_or(0, |stamp| stamp.seconds()))
    }
}

/// The document's text after the change a view asks of one of its paragraphs, found by the id the editor gave it.
fn changed_text(
    document: &Document,
    action: &DocumentViewAction,
    words: &vivarium_core::ViewWords,
    today: &str,
) -> Result<String, EngineError> {
    // A paragraph the editor no longer names was changed since the view read it: the author sees it again first.
    let index = document
        .blocks()
        .iter()
        .position(|block| block.id == action.block_id())
        .ok_or(EngineError::ExternalEditConflict)?;
    let changed = match action {
        DocumentViewAction::Decide { .. } => {
            let today = day_of(today).ok_or_else(|| EngineError::Invalid("today".to_owned()))?;
            decide_paragraph(document, index, words, today)
        }
        DocumentViewAction::Discard { .. } => discard_paragraph(document, index),
        DocumentViewAction::Dial { value, .. } => set_dial(document, index, *value, words),
    };
    changed.map_err(|error| EngineError::Invalid(error.to_string()))
}

/// The names and counted aliases of the work's roots.
pub(super) fn names_of(catalogue: &RootCatalogue) -> MentionNames {
    let names = RootNames::from_roots(catalogue.roots.clone());
    MentionNames::new(
        names
            .entries()
            .iter()
            .map(|(id, name)| (id.as_str(), name.as_str())),
    )
}

/// The roots that tell some of the work, in the order of the tree: their place gives them their thread tone.
fn threads(work: &Path, kit: &vivarium_core::Kit) -> Vec<String> {
    let Ok(directory) = Directory::open(work) else {
        return Vec::new();
    };
    let nodes = tree::scan_open(&directory, kit);
    let narrators = Narrators::read(&directory, &nodes);
    let mut told: Vec<String> = Vec::new();
    for index in 0..nodes.len() {
        if let Some(root) = narrators.own(index)
            && !told.iter().any(|known| known == root)
        {
            told.push(root.to_owned());
        }
    }
    told
}

/// Where the Semilla leads: the Escaleta and the Tono when the work has them, and how many people it has.
fn links(work: &Path, catalogue: &RootCatalogue, kit: &vivarium_core::Kit) -> ViewLinks {
    let documents = tree::documents(work);
    let find = |kind: DocumentKind| {
        documents
            .iter()
            .find(|document| document.kind == kind)
            .map(|document| document.id.clone())
    };
    let people: Vec<_> = catalogue
        .types
        .iter()
        .filter(|kind| kind.scene_role.as_deref() == Some("present"))
        .collect();
    let count = catalogue
        .roots
        .iter()
        .filter(|root| !root.malformed && !root.deprecated)
        .filter(|root| people.iter().any(|kind| kind.id == root.type_id))
        .count();
    ViewLinks {
        outline: find(DocumentKind::Outline),
        tone: find(DocumentKind::Tone),
        people: u32::try_from(count).unwrap_or(u32::MAX),
        people_label: people.first().map(|kind| kind.plural.clone()),
        people_icon: people.first().map(|kind| kind.icon.clone()),
        people_root: catalogue
            .roots
            .iter()
            .filter(|root| !root.malformed && !root.deprecated)
            .find(|root| people.iter().any(|kind| kind.id == root.type_id))
            .map(|root| root.id.clone()),
        watches_decisions: kit::decisions(kit).is_some(),
    }
}

/// A day written `YYYY-MM-DD`.
pub(super) fn day_of(text: &str) -> Option<Day> {
    let mut parts = text.trim().splitn(3, '-');
    let year = parts.next()?.parse().ok()?;
    let month = parts.next()?.parse().ok()?;
    let day = parts.next()?.parse().ok()?;
    Some(Day {
        year: Some(year),
        month,
        day,
    })
}
