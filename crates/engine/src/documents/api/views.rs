//! The Vista of the work's documents and of the practice guide (P19): what the engine reads in their text for the
//! view, and the two changes a view makes to one paragraph («Decidir», «Descartar»), each one write of the file
//! through the store over the bytes the editor was based on.

use std::path::Path;
use std::sync::Arc;

use vivarium_core::{Document, MentionNames};

use crate::base::error::EngineError;
use crate::documents::outline_views::{OutlineContext, outline_document_view};
use crate::documents::views::{
    DocumentView, DocumentViewAction, DocumentViewData, DocumentViewReceipt, Source, ViewContext,
    ViewLinks, ZeedDecisionState, ZeedView, changed_text, day_of, decided_since, generic, guide,
    links, names_of, threads, zeed,
};
use crate::engine::Engine;
use crate::kit;
use crate::kit::templates::root_types_of;
use crate::roots;
use crate::store::layout::{self, DocumentKind};
use crate::store::{self, Directory, Stamp};
use crate::tree;
use crate::writing::api::scenes;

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
    ) -> Result<DocumentViewData, EngineError> {
        let kind = layout::document_kind(document_id)
            .ok_or_else(|| EngineError::NotFound(document_id.to_owned()))?;
        let work = self.work(work_id)?;
        let source = self.view_source(&work, work_id, document_id)?;
        let kit = self.work_kit(&work);
        let words = kit::view_words(&kit);
        let catalogue = roots::catalogue(&work, &root_types_of(&work))?;
        let names = names_of(&catalogue);
        let threads = threads(&work, &kit);
        let context = ViewContext {
            words: &words,
            names: &names,
            threads: &threads,
            links: links(&work, &catalogue, &kit),
            today: day_of(&self.today()),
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
            DocumentKind::Outline => outline_document_view(
                &work,
                document,
                &OutlineContext {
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
        let state = self.state();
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
    /// decision made today, «Descartar» takes it out of the file. The file is written only over the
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
    ) -> Result<DocumentViewReceipt, EngineError> {
        let mut hold = self.hold(work_id)?;
        let (state, work) = hold.parts();
        let words = kit::view_words(&self.work_kit(work.path()));
        // On the phone a view's change is made beside the part being written, which stays open: its next save then finds
        // another file, or its own untouched.
        let beside = self.phone.then(|| {
            let good = |now: &[u8]| state.good_text(work_id, document_id, now);
            self.read_branch(work.path(), (work_id, document_id), None, good)
        });
        let mut beside = beside.transpose()?.map(|(_, open)| open);
        let (open, store) = match &mut beside {
            Some(open) => (open, &mut state.store),
            None => state.editing(work_id, document_id)?,
        };
        open.stands_at(base)?;
        let changed = changed_text(open.document(), action, &words, &self.today())?;
        let receipt = scenes::commit(store, open, work.path(), base, changed, None)?;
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
        let state = self.state();
        // On the phone a view and its change both number the file's own blocks (see `document_view_action`).
        if let Ok(open) = state.opened(work_id, document_id)
            && !self.phone
        {
            return Ok(Source {
                document: open.document().clone(),
                revision: open.hash().to_owned(),
                path: open.path().to_owned(),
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
