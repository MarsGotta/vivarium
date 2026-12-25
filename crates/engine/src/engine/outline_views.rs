//! The Escaleta's views (P19): what the Vista of the outline shows, what a move on its Tablero would do to the story's
//! chronology, and the name the author gives the outline in Ajustes de la obra, kept in the work's own settings file
//! through the store.

use std::path::Path;
use std::sync::Arc;

use vivarium_core::{Document, Kit, MentionNames, ViewWords, zeed_parts};

use super::{Engine, lock};
use crate::document_views::{DocumentView, generic_with_notes};
use crate::error::EngineError;
use crate::kit::{self, OutlineConfig};
use crate::outline_view::{self, OutlineInput, OutlineMoveCheck, OutlineNaming};
use crate::payload::{BranchMove, RootCatalogue};
use crate::store::{self, Directory};
use crate::{space, tree, work_types};

/// What the outline's Vista is read with.
pub(super) struct OutlineContext<'a> {
    pub(super) kit: &'a Kit,
    pub(super) words: &'a ViewWords,
    pub(super) names: &'a MentionNames,
    pub(super) catalogue: &'a RootCatalogue,
}

impl Engine {
    /// What the work calls its outline: the author's name for it, or its kit's. None when the kit has no outline.
    ///
    /// # Errors
    /// When the work is not there.
    pub fn outline_naming(&self, work_id: &str) -> Result<Option<OutlineNaming>, EngineError> {
        let work = self.work(work_id)?;
        Ok(naming(&work, &self.work_kit(&work)))
    }

    /// Gives the work's outline a name of the author's own, or gives it back its kit's when `name` is empty: kept in
    /// the work's settings file (`.vivarium/types.json`) through the store, beside the types she changed.
    ///
    /// # Errors
    /// When the work is not there, its kit has no outline, the name is too long, or the file cannot be written.
    pub fn set_outline_name(
        &self,
        work_id: &str,
        name: Option<&str>,
    ) -> Result<OutlineNaming, EngineError> {
        let mut state = lock(&self.state);
        let work = state.work(work_id)?;
        let directory = Directory::open(&work)?;
        let _files = store::review::lock_at(&directory)?;
        if naming(&work, &self.work_kit(&work)).is_none() {
            return Err(EngineError::Invalid(
                "the work's kit has no outline".to_owned(),
            ));
        }
        work_types::set_outline_name(&mut state.store, &directory, name)?;
        drop(state);
        naming(&work, &self.work_kit(&work))
            .ok_or_else(|| EngineError::Invalid("the work's kit has no outline".to_owned()))
    }

    /// Whether moving a unit of the work as `action` says would break the story's chronology, from the days the text
    /// already says: what the Tablero asks before a part lands. Nothing is written.
    ///
    /// # Errors
    /// When the work or the branch is not there, or the move is not one the tree allows.
    pub fn outline_move_check(
        &self,
        work_id: &str,
        branch_id: &str,
        action: &BranchMove,
    ) -> Result<OutlineMoveCheck, EngineError> {
        let work = self.work(work_id)?;
        let directory = Directory::open(&work)?;
        let kit = self.work_kit(&work);
        let placed = tree::landing(&directory, &kit, branch_id, action)?;
        let not_there = || EngineError::NotFound(branch_id.to_owned());
        let Some(config) = config_of(&work, &kit) else {
            return Err(not_there());
        };
        let words = kit::view_words(&kit);
        let catalogue = crate::roots::catalogue(&work, self.root_types_for(&work))?;
        let names = super::document_views::names_of(&catalogue);
        let document = outline_document(&work, |id, now| self.good_text(work_id, id, now));
        let input = input(&work, &kit, &config, &words, &names, &catalogue, None);
        outline_view::move_check(&document, &input, branch_id, placed).ok_or_else(not_there)
    }

    /// The Vista of the outline: its views, and the blocks they leave as notes. A work whose kit has no outline sees its
    /// recognised paragraphs as cards, as every document does.
    pub(super) fn outline_document_view(
        &self,
        work: &Path,
        document: &Document,
        context: &OutlineContext<'_>,
    ) -> Option<DocumentView> {
        let config = config_of(work, context.kit)?;
        let zeed = zeed_premise(work, context);
        let input = input(
            work,
            context.kit,
            &config,
            context.words,
            context.names,
            context.catalogue,
            zeed,
        );
        let (outline, notes) = outline_view::read(document, &input)?;
        Some(DocumentView::Outline {
            view: generic_with_notes(document, &notes),
            outline: Some(Box::new(outline)),
        })
    }
}

/// The Semilla's sentence for the work, when it has one.
fn zeed_premise(work: &Path, context: &OutlineContext<'_>) -> Option<String> {
    let id = tree::documents(work)
        .into_iter()
        .find(|document| document.kind == crate::payload::DocumentKind::Zeed)?
        .id;
    let bytes = Directory::open(work).ok()?.read(Path::new(&id)).ok()?;
    let document = Document::parse(String::from_utf8(bytes).ok()?);
    let blocks = vivarium_core::view_blocks(&document, context.words, context.names);
    zeed_parts(&blocks, context.words).premise
}

/// The work's documents, the outline with the name the work calls it.
pub(super) fn named_documents(work: &Path, kit: &Kit) -> Vec<crate::payload::WorkDocument> {
    let outline = naming(work, kit).map(|naming| naming.name);
    tree::documents(work)
        .into_iter()
        .map(|mut document| {
            if document.kind == crate::payload::DocumentKind::Outline {
                document.name.clone_from(&outline);
            }
            document
        })
        .collect()
}

/// What the work calls its outline, from its kit and its settings.
pub(crate) fn naming(work: &Path, kit: &Kit) -> Option<OutlineNaming> {
    let config = config_of(work, kit)?;
    Some(OutlineNaming {
        name: work_types::outline_name(work).unwrap_or_else(|| config.name.clone()),
        kit_name: config.name,
    })
}

fn config_of(work: &Path, kit: &Kit) -> Option<OutlineConfig> {
    kit::outline(kit, kit::work_form(work).as_deref())
}

/// The work's outline as it is on disk, or as it last could be read, or an empty one.
fn outline_document(work: &Path, good: impl Fn(&str, &[u8]) -> Option<Vec<u8>>) -> Arc<Document> {
    let source = tree::documents(work)
        .into_iter()
        .find(|document| document.kind == crate::payload::DocumentKind::Outline)
        .and_then(|document| {
            let id = document.id;
            let bytes = Directory::open(work).ok()?.read(Path::new(&id)).ok()?;
            Some(good(&id, &bytes).unwrap_or(bytes))
        })
        .and_then(|bytes| String::from_utf8(bytes).ok())
        .unwrap_or_default();
    Arc::new(Document::parse(source))
}

fn input<'a>(
    work: &'a Path,
    kit: &'a Kit,
    config: &'a OutlineConfig,
    words: &'a ViewWords,
    names: &'a MentionNames,
    catalogue: &'a RootCatalogue,
    zeed_premise: Option<String>,
) -> OutlineInput<'a> {
    OutlineInput {
        work,
        kit,
        config,
        name: work_types::outline_name(work).unwrap_or_else(|| config.name.clone()),
        title: space::summary(work, kit).map_or_else(String::new, |found| found.title),
        catalogue,
        names,
        words,
        zeed_premise,
    }
}
