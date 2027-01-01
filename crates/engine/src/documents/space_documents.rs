//! The documents the author keeps in the space itself, outside any work: the practice guide and the
//! practice log. They open and save as plain Markdown, through the store, like any other file of the
//! author's. Where each one lives, and what a new guide holds, is the kit's.

use std::io;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use serde::{Deserialize, Serialize};
use ts_rs::TS;
use vivarium_core::{Document, practice_now, split};

use crate::base::error::EngineError;
use crate::kit::{PreparationConfig, preparation};
use crate::store::{self, Directory};
use crate::text::blocks::edit;
use crate::text::payload::{Block, BlockEdit};

/// Which document of the space the author asks for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum SpaceDocument {
    /// The guide to what the author practises, with the line about what they practise now.
    PracticeGuide,
    /// The log of what the author practised, newest first.
    PracticeLog,
}

/// A document of the space as the screen shows it.
#[derive(Clone, Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct SpaceDocumentView {
    /// Which document it is.
    pub document: SpaceDocument,
    /// Where its file is, relative to the space: what a picture copied in beside it is placed by.
    pub path: String,
    /// Whether its file exists.
    pub exists: bool,
    /// What follows its front matter: the text the author edits. Empty when the file is not there.
    pub text: String,
    /// A token for the bytes on disk, which a save must be based on.
    pub revision: String,
    /// The guide's line about what the author practises now, when it has one.
    pub now: Option<String>,
    /// Whether the practice log exists: the guide offers a way into it only then.
    pub log_exists: bool,
    /// Whether the kit has the text a new document starts with, so that one can be created.
    pub can_create: bool,
    /// The blocks the editor shows, as `open_space_document` and `peek_space_document` read them; empty from any other call.
    pub blocks: Vec<Block>,
}

/// The document the editor holds open: the blocks its edits name, and the bytes they were read from.
pub(crate) struct OpenSpaceDocument {
    pub(crate) document: SpaceDocument,
    pub(crate) parsed: Arc<Document>,
    pub(crate) hash: String,
    /// Where its file is.
    pub(crate) at: PathBuf,
}

impl OpenSpaceDocument {
    pub(crate) fn at(&self) -> &Path {
        &self.at
    }

    /// The guide's blocks with the ids the editor holds, and their revision, when the guide is the open document.
    pub(crate) fn guide(&self) -> Option<(Arc<Document>, String)> {
        (self.document == SpaceDocument::PracticeGuide)
            .then(|| (self.parsed.clone(), self.hash.clone()))
    }
}

/// What the library and the preparation read of the practice guide without opening it.
#[derive(Clone, Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct PracticeGuide {
    /// Whether the guide exists.
    pub exists: bool,
    /// What the author practises now, when the guide says.
    pub now: Option<String>,
    /// Whether the practice log exists.
    pub log_exists: bool,
}

/// Composes the edits over the blocks the editor was given and writes the result, over the bytes it was read from.
pub(crate) fn compose_and_write(
    open: &OpenSpaceDocument,
    store: &mut store::Store,
    (space, relative): (&Directory, &Path),
    edits: Vec<BlockEdit>,
    (base, keep_mine): (&str, bool),
) -> Result<Document, EngineError> {
    let source = read(space, relative)?
        .ok_or_else(|| EngineError::NotFound(relative.display().to_string()))?;
    let on_disk = store::hash(source.as_bytes());
    guard_base(&open.hash, base, &on_disk, keep_mine)?;
    let composed = open
        .parsed
        .compose(&edits.into_iter().map(edit).collect::<Vec<_>>())?;
    if composed.source() != source {
        store.write_in(space, relative, composed.source().as_bytes(), &on_disk)?;
    }
    Ok(composed)
}

/// Whether the edits may be written: they name the blocks the editor was given, and the file is as it was read unless the
/// author chose their own text over another program's.
pub(crate) fn guard_base(
    open: &str,
    base: &str,
    on_disk: &str,
    keep_mine: bool,
) -> Result<(), EngineError> {
    if open != base || (on_disk != base && !keep_mine) {
        return Err(EngineError::ExternalEditConflict);
    }
    Ok(())
}

pub(crate) fn config(kit: &vivarium_core::Kit) -> Result<PreparationConfig, EngineError> {
    preparation(kit).ok_or_else(|| EngineError::Invalid("the kit has no practice".to_owned()))
}

pub(crate) fn path(config: &PreparationConfig, document: SpaceDocument) -> PathBuf {
    PathBuf::from(match document {
        SpaceDocument::PracticeGuide => &config.practice_guide,
        SpaceDocument::PracticeLog => &config.practice_log,
    })
}

/// What a new document holds: the kit's text for the guide, and a title for the log.
pub(crate) fn seed(config: &PreparationConfig, document: SpaceDocument) -> Option<String> {
    match document {
        SpaceDocument::PracticeGuide => Some(config.practice_seed.clone()),
        SpaceDocument::PracticeLog => {
            Some(vivarium_core::new_practice_log(&config.practice_log_title))
        }
    }
}

pub(crate) fn read(space: &Directory, relative: &Path) -> Result<Option<String>, EngineError> {
    match space.read(relative) {
        Ok(bytes) => String::from_utf8(bytes)
            .map(Some)
            .map_err(|_| EngineError::Invalid("the document is not UTF-8 text".to_owned())),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error.into()),
    }
}

pub(crate) fn view(
    space: &Directory,
    config: &PreparationConfig,
    document: SpaceDocument,
) -> Result<SpaceDocumentView, EngineError> {
    let source = read(space, &path(config, document))?;
    let log_exists = read(space, &path(config, SpaceDocument::PracticeLog))?.is_some();
    Ok(SpaceDocumentView {
        document,
        path: path(config, document).to_string_lossy().into_owned(),
        exists: source.is_some(),
        text: source
            .as_deref()
            .map(|source| split(source).body.to_owned())
            .unwrap_or_default(),
        revision: source
            .as_deref()
            .map(|s| store::hash(s.as_bytes()))
            .unwrap_or_default(),
        now: source
            .as_deref()
            .filter(|_| document == SpaceDocument::PracticeGuide)
            .and_then(|source| practice_now(source, &config.practice_now)),
        log_exists,
        can_create: !seed(config, document).unwrap_or_default().is_empty(),
        blocks: Vec::new(),
    })
}
