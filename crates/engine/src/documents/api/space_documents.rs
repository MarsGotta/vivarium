//! The documents the author keeps in the space itself, outside any work: the practice guide and the
//! practice log. They open and save as plain Markdown, through the store, like any other file of the
//! author's. Where each one lives, and what a new guide holds, is the kit's.

use std::path::PathBuf;
use std::sync::Arc;

use vivarium_core::Document;

use crate::base::error::EngineError;
use crate::documents::space_documents::{
    OpenSpaceDocument, PracticeGuide, SpaceDocument, SpaceDocumentView, compose_and_write, config,
    path, read, seed, view,
};
use crate::engine::{Engine, State};
use crate::store::{self, Directory};
use crate::text::blocks::{blocks_of, reading_minutes};
use crate::text::payload::BlockEdit;
use crate::writing::payload::SaveReceipt;

impl Engine {
    /// What the author practises now, read from the guide. Nothing is written.
    ///
    /// # Errors
    /// When the app was not launched on a space or the guide cannot be read.
    pub fn practice_guide(&self) -> Result<PracticeGuide, EngineError> {
        let state = self.state();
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
        let mut state = self.state();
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
            opened.blocks = blocks_of(&parsed);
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
        let state = self.state();
        let space = Directory::open(state.root()?)?;
        let config = config(&self.kit)?;
        let mut seen = view(&space, &config, document)?;
        if let Some(source) = read(&space, &path(&config, document))? {
            seen.blocks = blocks_of(&Document::parse(source));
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
        let mut state = self.state();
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
            status: None,
        })
    }

    /// Creates a document from what the kit says a new one holds, unless it exists already.
    ///
    /// # Errors
    /// When the kit has no starting text for it or the file cannot be created.
    pub fn create_space_document(
        &self,
        document: SpaceDocument,
    ) -> Result<SpaceDocumentView, EngineError> {
        let mut state = self.state();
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

/// Where the guide lives in the space, relative to it: what its Vista reads, and the tests that read its file.
pub(crate) fn guide_path(engine: &Engine) -> Result<PathBuf, EngineError> {
    Ok(path(&config(&engine.kit)?, SpaceDocument::PracticeGuide))
}
