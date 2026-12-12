//! Canon: the work's transcripts and sources, as the app asks for them.

use std::io;
use std::sync::{Arc, mpsc};

use vivarium_core::CanonLine;

use super::{Engine, lock};
use crate::ai;
use crate::canon::{self, Proposal};
use crate::error::EngineError;
use crate::payload::ReviewStage;
use crate::settings::Task;
use crate::store::{self, Directory};
use crate::{CanonDocument, CanonDocumentView, CanonImport, CanonSearch, CanonSearchQuery};

/// The most lines of a document one run is asked about, so a long transcript is done in turns.
const MOST_LINES_PER_RUN: usize = 400;

impl Engine {
    fn canon_work(&self, work_id: &str) -> Result<Directory, EngineError> {
        Ok(Directory::open(&lock(&self.state).work(work_id)?)?)
    }

    /// The canon documents of the work.
    ///
    /// # Errors
    /// If the work is not there.
    pub fn canon_documents(&self, work_id: &str) -> Result<Vec<CanonDocument>, EngineError> {
        Ok(canon::documents(&self.canon_work(work_id)?))
    }

    /// One canon document with its scenes, its lines and what the AI proposed of them.
    ///
    /// # Errors
    /// If the work or the document is not there.
    pub fn canon_document(
        &self,
        work_id: &str,
        document: &str,
    ) -> Result<CanonDocumentView, EngineError> {
        canon::view(&self.canon_work(work_id)?, document)
    }

    /// Who said what to whom and where, across the work's canon.
    ///
    /// # Errors
    /// If the work is not there.
    pub fn canon_search(
        &self,
        work_id: &str,
        query: &CanonSearchQuery,
    ) -> Result<CanonSearch, EngineError> {
        canon::search(&self.canon_work(work_id)?, query, canon::MOST_HITS)
    }

    /// The canon lines of one root: where it speaks, or is spoken to, by its name or one of its aliases.
    ///
    /// # Errors
    /// If the work or the root is not there.
    pub fn root_canon(&self, work_id: &str, root_id: &str) -> Result<CanonSearch, EngineError> {
        let work = self.canon_work(work_id)?;
        let catalogue = self.list_roots(work_id)?;
        let root = catalogue
            .roots
            .iter()
            .find(|root| root.id == root_id)
            .ok_or_else(|| EngineError::NotFound(root_id.to_owned()))?;
        let names = std::iter::once(&root.name)
            .chain(&root.aliases)
            .chain(&root.former_names)
            .cloned()
            .collect::<Vec<_>>();
        canon::lines_for(&work, &names)
    }

    /// Makes a canon document of a transcript the author chose (HTML or text), keeping the original as it came.
    ///
    /// # Errors
    /// If the file is neither HTML nor UTF-8 text, or nothing can be written.
    pub fn import_canon(
        &self,
        work_id: &str,
        name: &str,
        bytes: &[u8],
    ) -> Result<CanonImport, EngineError> {
        let mut state = lock(&self.state);
        let work = Directory::open(&state.work(work_id)?)?;
        let _files = store::review::lock_at(&work)?;
        canon::import(&mut state.store, &work, name, bytes)
    }

    /// The author confirms who speaks a line and to whom; `None` takes the attribution away.
    ///
    /// # Errors
    /// If the document or line is not there, or the document changed outside Vivarium.
    pub fn confirm_canon_line(
        &self,
        work_id: &str,
        document: &str,
        line: &str,
        speaker: Option<&str>,
        addressee: Option<&str>,
    ) -> Result<CanonDocumentView, EngineError> {
        let mut state = lock(&self.state);
        let work = Directory::open(&state.work(work_id)?)?;
        let _files = store::review::lock_at(&work)?;
        canon::confirm(&mut state.store, &work, document, line, speaker, addressee)
    }

    /// The author leaves what the AI proposed of a line aside.
    ///
    /// # Errors
    /// If the document is not there.
    pub fn dismiss_canon_proposal(
        &self,
        work_id: &str,
        document: &str,
        line: &str,
    ) -> Result<CanonDocumentView, EngineError> {
        let mut state = lock(&self.state);
        let work = Directory::open(&state.work(work_id)?)?;
        let _files = store::review::lock_at(&work)?;
        canon::dismiss(&mut state.store, &work, document, line)
    }

    /// Asks Claude Code who speaks the lines nobody marks, through Vivarium's tools, and waits for the run
    /// to end. The proposals wait in the canon view for the author to confirm.
    ///
    /// # Errors
    /// If the document is not there, another editorial run is active or a worker cannot start.
    pub fn attribute_canon(
        &self,
        work_id: &str,
        document: &str,
    ) -> Result<ReviewStage, EngineError> {
        let receive = {
            let mut server = lock(&self.server);
            self.start_attribution(&mut server, work_id, document)?
        };
        let stage = receive.recv().map_err(io::Error::other)?;
        Ok(stage)
    }

    fn start_attribution(
        &self,
        server: &mut super::WorkServer,
        work_id: &str,
        document: &str,
    ) -> Result<mpsc::Receiver<ReviewStage>, EngineError> {
        if self.claude.stopping() || !server.can_start_run(work_id) {
            return Err(EngineError::Invalid(
                "an editorial run is already active or the work has closed".to_owned(),
            ));
        }
        let vivarium = server
            .vivarium
            .clone()
            .ok_or_else(|| EngineError::NotFound(work_id.to_owned()))?;
        let work = vivarium.directory().clone();
        if !canon::exists(&work, document) {
            return Err(EngineError::NotFound(document.to_owned()));
        }
        let model = self.model_for(Task::Migration)?;
        let audit = lock(&self.state).store.review_integrity(work.clone());
        let write = self.attribution_writer(&work, document);
        let (send, receive) = mpsc::channel();
        server.canon = Some(ai::canon::start(
            vivarium,
            ai::claude::Agent::new(self.claude.clone(), model),
            ai::canon::Run {
                document: document.to_owned(),
                write,
                audit,
                result: send,
            },
        )?);
        Ok(receive)
    }

    /// Keeps what the AI proposes, for the lines of the document that nobody marks.
    fn attribution_writer(&self, work: &Directory, document: &str) -> ai::canon::Writer {
        let weak = Arc::downgrade(&self.state);
        let document = document.to_owned();
        let work = work.clone();
        Box::new(move |attributions| {
            let state = weak
                .upgrade()
                .ok_or_else(|| EngineError::Invalid("the engine is closing".to_owned()))?;
            let mut state = lock(&state);
            let _files = store::review::lock_at(&work)?;
            let open: Vec<CanonLine> = canon::unattributed(&work, &document)?;
            let kept = attributions
                .into_iter()
                .filter(|found| open.iter().any(|line| line.id == found.line))
                .filter(|found| {
                    found
                        .speaker
                        .as_deref()
                        .is_some_and(|name| !name.trim().is_empty())
                })
                .map(|found| Proposal {
                    line: found.line,
                    speaker: found.speaker,
                    addressee: found.addressee,
                    reason: found.reason,
                })
                .take(MOST_LINES_PER_RUN)
                .collect::<Vec<_>>();
            canon::propose(&mut state.store, &work, &document, kept)
        })
    }
}
