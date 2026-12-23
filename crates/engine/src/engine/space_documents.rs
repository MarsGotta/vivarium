//! The documents the author keeps in the space itself, outside any work: the practice guide and the
//! practice log. They open and save as plain Markdown, through the store, like any other file of the
//! author's. Where each one lives, and what a new guide holds, is the kit's.

use std::io;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use serde::{Deserialize, Serialize};
use ts_rs::TS;
use vivarium_core::{Document, practice_now, split};

use super::{Engine, State, document_blocks_of, edit, lock, reading_minutes};
use crate::error::EngineError;
use crate::kit::{PreparationConfig, preparation};
use crate::payload::{Block, BlockEdit, SaveReceipt};
use crate::store::{self, Directory};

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
    document: SpaceDocument,
    parsed: Arc<Document>,
    hash: String,
    /// Where its file is.
    at: PathBuf,
}

impl OpenSpaceDocument {
    pub(super) fn at(&self) -> &Path {
        &self.at
    }

    /// The guide's blocks with the ids the editor holds, and their revision, when the guide is the open document.
    pub(super) fn guide(&self) -> Option<(Arc<Document>, String)> {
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

impl Engine {
    /// What the author practises now, read from the guide. Nothing is written.
    ///
    /// # Errors
    /// When the app was not launched on a space or the guide cannot be read.
    pub fn practice_guide(&self) -> Result<PracticeGuide, EngineError> {
        let state = lock(&self.state);
        let space = Directory::open(state.root()?)?;
        let view = view(&space, &config(&self.kit)?, SpaceDocument::PracticeGuide)?;
        Ok(PracticeGuide {
            exists: view.exists,
            now: view.now,
            log_exists: view.log_exists,
        })
    }

    /// Reads a document of the space. Nothing is written.
    ///
    /// # Errors
    /// When the app was not launched on a space, the kit names no such document, or it cannot be read.
    pub fn open_space_document(
        &self,
        document: SpaceDocument,
    ) -> Result<SpaceDocumentView, EngineError> {
        let mut state = lock(&self.state);
        let space = Directory::open(state.root()?)?;
        let config = config(&self.kit)?;
        let mut opened = view(&space, &config, document)?;
        let source = read(&space, &path(&config, document))?;
        state.space_open = source.map(|source| {
            let hash = store::hash(source.as_bytes());
            // The same bytes keep the numbering the editor already holds.
            let parsed = state
                .space_open
                .as_ref()
                .filter(|open| open.document == document && open.hash == hash)
                .map_or_else(
                    || Arc::new(Document::parse(source)),
                    |open| open.parsed.clone(),
                );
            opened.blocks = document_blocks_of(&parsed);
            OpenSpaceDocument {
                document,
                parsed,
                hash,
                at: space.path().join(path(&config, document)),
            }
        });
        Ok(opened)
    }

    /// Reads a document of the space as the file holds it now, without making it the open one: what a file that changed outside
    /// Vivarium says while the author's own version is still waiting. Nothing is written.
    ///
    /// # Errors
    /// When the app was not launched on a space, the kit names no such document, or it cannot be read.
    pub fn peek_space_document(
        &self,
        document: SpaceDocument,
    ) -> Result<SpaceDocumentView, EngineError> {
        let state = lock(&self.state);
        let space = Directory::open(state.root()?)?;
        let config = config(&self.kit)?;
        let mut seen = view(&space, &config, document)?;
        if let Some(source) = read(&space, &path(&config, document))? {
            seen.blocks = document_blocks_of(&Document::parse(source));
        }
        Ok(seen)
    }

    /// Saves what the editor holds for the open document of the space, composed over the blocks it was read as, so that every
    /// byte the author did not touch stays. The file is written only over the bytes it was read from, unless `keep_mine`
    /// says the author chose theirs over what another program wrote.
    ///
    /// # Errors
    /// When the file changed outside (nothing is written), the document is not the open one, or the folder does not let it be written.
    pub fn save_space_document_edits(
        &self,
        document: SpaceDocument,
        edits: Vec<BlockEdit>,
        base: &str,
        keep_mine: bool,
    ) -> Result<SaveReceipt, EngineError> {
        let mut state = lock(&self.state);
        let space = Directory::open(state.root()?)?;
        let config = config(&self.kit)?;
        let relative = path(&config, document);
        let _files = store::review::lock_at(&space)?;
        let State {
            space_open, store, ..
        } = &mut *state;
        let open = space_open
            .as_ref()
            .filter(|open| open.document == document)
            .ok_or_else(|| EngineError::Invalid("the document is not the open one".to_owned()))?;
        let composed =
            compose_and_write(open, store, (&space, &relative), edits, (base, keep_mine))?;
        let revision = store::hash(composed.source().as_bytes());
        let minutes = reading_minutes(&composed);
        state.space_open = Some(OpenSpaceDocument {
            document,
            parsed: Arc::new(composed),
            hash: revision.clone(),
            at: space.path().join(&relative),
        });
        Ok(SaveReceipt {
            revision,
            reading_minutes: minutes,
        })
    }

    /// Writes the text the author typed over a document, only over the bytes it was read from. The
    /// front matter stays as it was.
    ///
    /// # Errors
    /// When the file changed since it was read, nothing is written; or when the folder does not let
    /// it be written.
    pub fn save_space_document(
        &self,
        document: SpaceDocument,
        text: &str,
        base: &str,
    ) -> Result<SpaceDocumentView, EngineError> {
        let mut state = lock(&self.state);
        let space = Directory::open(state.root()?)?;
        let config = config(&self.kit)?;
        let _files = store::review::lock_at(&space)?;
        write_text(
            &mut state.store,
            &space,
            &path(&config, document),
            text,
            base,
        )?;
        drop(_files);
        view(&space, &config, document)
    }

    /// Creates a document from what the kit says a new one holds, unless it exists already.
    ///
    /// # Errors
    /// When the kit has no starting text for it or the file cannot be created.
    pub fn create_space_document(
        &self,
        document: SpaceDocument,
    ) -> Result<SpaceDocumentView, EngineError> {
        let mut state = lock(&self.state);
        let space = Directory::open(state.root()?)?;
        let config = config(&self.kit)?;
        let relative = path(&config, document);
        let _files = store::review::lock_at(&space)?;
        if space.read(&relative).is_err() {
            let seed = seed(&config, document)
                .ok_or_else(|| EngineError::Invalid("the kit has no text for it".to_owned()))?;
            state
                .store
                .create_inside(&space, &relative, seed.as_bytes(), true)?;
        }
        drop(_files);
        view(&space, &config, document)
    }
}

/// Composes the edits over the blocks the editor was given and writes the result, over the bytes it was read from.
fn compose_and_write(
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
fn guard_base(open: &str, base: &str, on_disk: &str, keep_mine: bool) -> Result<(), EngineError> {
    if open != base || (on_disk != base && !keep_mine) {
        return Err(EngineError::ExternalEditConflict);
    }
    Ok(())
}

fn config(kit: &vivarium_core::Kit) -> Result<PreparationConfig, EngineError> {
    preparation(kit).ok_or_else(|| EngineError::Invalid("the kit has no practice".to_owned()))
}

/// Where the guide lives in the space, relative to it: what its Vista reads, and the tests that read its file.
pub(super) fn guide_path(engine: &Engine) -> Result<PathBuf, EngineError> {
    Ok(path(&config(&engine.kit)?, SpaceDocument::PracticeGuide))
}

fn path(config: &PreparationConfig, document: SpaceDocument) -> PathBuf {
    PathBuf::from(match document {
        SpaceDocument::PracticeGuide => &config.practice_guide,
        SpaceDocument::PracticeLog => &config.practice_log,
    })
}

/// What a new document holds: the kit's text for the guide, and a title for the log.
fn seed(config: &PreparationConfig, document: SpaceDocument) -> Option<String> {
    match document {
        SpaceDocument::PracticeGuide => Some(config.practice_seed.clone()),
        SpaceDocument::PracticeLog => {
            Some(vivarium_core::new_practice_log(&config.practice_log_title))
        }
    }
}

fn read(space: &Directory, relative: &Path) -> Result<Option<String>, EngineError> {
    match space.read(relative) {
        Ok(bytes) => String::from_utf8(bytes)
            .map(Some)
            .map_err(|_| EngineError::Invalid("the document is not UTF-8 text".to_owned())),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error.into()),
    }
}

fn view(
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

/// Writes the author's text after the front matter the file has, only over the bytes it was read from; creates the file when
/// there is none.
fn write_text(
    store: &mut store::Store,
    space: &Directory,
    relative: &Path,
    text: &str,
    base: &str,
) -> Result<(), EngineError> {
    let Some(source) = read(space, relative)? else {
        return Ok(store.create_inside(space, relative, text.as_bytes(), true)?);
    };
    if store::hash(source.as_bytes()) != base {
        return Err(EngineError::ExternalEditConflict);
    }
    let parts = split(&source);
    let next = format!("{}{}{text}", parts.bom, parts.front);
    if next != source {
        store.write_in(space, relative, next.as_bytes(), base)?;
    }
    Ok(())
}
