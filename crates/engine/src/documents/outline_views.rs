//! The Escaleta's views (P19): what the Vista of the outline shows, what a move on its Tablero would do to the story's
//! chronology, and the name the author gives the outline in Ajustes de la obra, kept in the work's own settings file
//! through the store.

use std::path::Path;
use std::sync::Arc;

use vivarium_core::{Document, Kit, MentionNames, ViewWords, zeed_parts};

use crate::documents::outline::{self, OutlineInput, OutlineNaming};
use crate::documents::views::{DocumentView, generic_with_notes};
use crate::kit::{self, OutlineConfig};
use crate::roots::payload::RootCatalogue;
use crate::store::Directory;
use crate::store::layout::DocumentKind;
use crate::tree::payload::WorkDocument;
use crate::tree::{self, types};

/// What the outline's Vista is read with.
pub(crate) struct OutlineContext<'a> {
    pub(crate) kit: &'a Kit,
    pub(crate) words: &'a ViewWords,
    pub(crate) names: &'a MentionNames,
    pub(crate) catalogue: &'a RootCatalogue,
}

/// The Semilla's sentence for the work, when it has one.
pub(crate) fn zeed_premise(work: &Path, context: &OutlineContext<'_>) -> Option<String> {
    let id = tree::documents(work)
        .into_iter()
        .find(|document| document.kind == DocumentKind::Zeed)?
        .id;
    let bytes = Directory::open(work).ok()?.read(Path::new(&id)).ok()?;
    let document = Document::parse(String::from_utf8(bytes).ok()?);
    let blocks = vivarium_core::view_blocks(&document, context.words, context.names);
    zeed_parts(&blocks, context.words).premise
}

/// The work's documents, the outline with the name the work calls it.
pub(crate) fn named_documents(work: &Path, kit: &Kit) -> Vec<WorkDocument> {
    let outline = naming(work, kit).map(|naming| naming.name);
    tree::documents(work)
        .into_iter()
        .map(|mut document| {
            if document.kind == DocumentKind::Outline {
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
        name: types::outline_name(work).unwrap_or_else(|| config.name.clone()),
        kit_name: config.name,
    })
}

pub(crate) fn config_of(work: &Path, kit: &Kit) -> Option<OutlineConfig> {
    kit::outline(kit, kit::work_form(work).as_deref())
}

/// The work's outline as it is on disk, or as it last could be read, or an empty one.
pub(crate) fn outline_document(
    work: &Path,
    good: impl Fn(&str, &[u8]) -> Option<Vec<u8>>,
) -> Arc<Document> {
    let source = tree::documents(work)
        .into_iter()
        .find(|document| document.kind == DocumentKind::Outline)
        .and_then(|document| {
            let id = document.id;
            let bytes = Directory::open(work).ok()?.read(Path::new(&id)).ok()?;
            Some(good(&id, &bytes).unwrap_or(bytes))
        })
        .and_then(|bytes| String::from_utf8(bytes).ok())
        .unwrap_or_default();
    Arc::new(Document::parse(source))
}

pub(crate) fn input<'a>(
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
        name: types::outline_name(work).unwrap_or_else(|| config.name.clone()),
        title: tree::work_title(work),
        catalogue,
        names,
        words,
        zeed_premise,
    }
}

/// The Vista of the outline: its views, and the blocks they leave as notes. A work whose kit has no outline sees its
/// recognised paragraphs as cards, as every document does.
pub(crate) fn outline_document_view(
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
    let (outline, notes) = outline::read(document, &input)?;
    Some(DocumentView::Outline {
        view: generic_with_notes(document, &notes),
        outline: Some(Box::new(outline)),
    })
}
