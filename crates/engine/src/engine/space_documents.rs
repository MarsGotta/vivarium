//! The documents the author keeps in the space itself, outside any work: the practice guide and the
//! practice log. They open and save as plain Markdown, through the store, like any other file of the
//! author's. Where each one lives, and what a new guide holds, is the kit's.

use std::io;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use ts_rs::TS;
use vivarium_core::{practice_now, split};

use super::{Engine, lock};
use crate::error::EngineError;
use crate::kit::{PreparationConfig, preparation};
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
        let view = self.open_space_document(SpaceDocument::PracticeGuide)?;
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
        let state = lock(&self.state);
        let space = Directory::open(state.root()?)?;
        let config = config(&self.kit)?;
        view(&space, &config, document)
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

fn config(kit: &vivarium_core::Kit) -> Result<PreparationConfig, EngineError> {
    preparation(kit).ok_or_else(|| EngineError::Invalid("the kit has no practice".to_owned()))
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
