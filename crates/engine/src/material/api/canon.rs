//! Canon: the work's transcripts and sources, as the app asks for them.

use std::io;
use std::sync::{Arc, mpsc};

use vivarium_core::CanonLine;

use crate::base::error::EngineError;
use crate::base::locks::lock;
use crate::engine::{Engine, lock_state};
use crate::material::canon::{
    self, CanonDocument, CanonDocumentView, CanonSearch, CanonSearchQuery, Proposal,
};
use crate::store::payload::{VersionInfo, VersionList};
use crate::store::{self, Directory, Stamp};
use crate::team::assistants::Task;
use crate::team::payload::ReviewStage;
use crate::team::proposals;
use crate::team::runs::{Ending, Errand, Launch};
use crate::writing::event::WritingEvent;

/// The most lines of a document one run is asked about, so a long transcript is done in turns.
const MOST_LINES_PER_RUN: usize = 400;

impl Engine {
    fn canon_work(&self, work_id: &str) -> Result<Directory, EngineError> {
        Ok(Directory::open(&self.state().work(work_id)?)?)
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
        let mut hold = self.hold(work_id)?;
        let (state, work) = hold.parts();
        canon::confirm(&mut state.store, work, document, line, speaker, addressee)
    }

    /// The versions that changed a canon document, newest first, and when its file last changed. Nothing
    /// is written.
    ///
    /// # Errors
    /// If the work or the document is not there, or the space's repository cannot be read.
    pub fn canon_versions(
        &self,
        work_id: &str,
        document: &str,
    ) -> Result<VersionList, EngineError> {
        let file = canon::file_of(&self.canon_work(work_id)?, document)?;
        let listed = store::list(&self.root()?, &file).ok_or_else(|| {
            EngineError::Io("the versions of the document could not be read".to_owned())
        })?;
        Ok(VersionList {
            modified_at: Stamp::of(&file)?.seconds(),
            versions: listed
                .into_iter()
                .map(|version| VersionInfo {
                    id: version.id,
                    at: version.at,
                    subject: version.subject,
                    automatic: version.automatic,
                })
                .collect(),
            left_out: self.left_out(),
        })
    }

    /// The exact text a version holds of a canon document, as the author reads it before restoring it. Nothing is written.
    ///
    /// # Errors
    /// If the work, the document or the version is not there, or the version is not UTF-8 text.
    pub fn canon_version_text(
        &self,
        work_id: &str,
        document: &str,
        version_id: &str,
    ) -> Result<String, EngineError> {
        let file = canon::file_of(&self.canon_work(work_id)?, document)?;
        let bytes = store::bytes_of(&self.root()?, version_id, &file)
            .ok_or_else(|| EngineError::NotFound(version_id.to_owned()))?;
        String::from_utf8(bytes).map_err(|_| {
            EngineError::Invalid("the version of the document is not UTF-8 text".to_owned())
        })
    }

    /// Puts a version's exact bytes of a canon document back in its file, as restoring a branch does:
    /// what was saved and is in no version yet is recorded first, what the file holds now is kept in a
    /// version, and the restoring is a version of its own. The bytes are written only over the bytes
    /// the file holds, so a change made outside meanwhile is not written over.
    ///
    /// # Errors
    /// If the work, the document or the version is not there, the file changed outside, or what is in
    /// no version yet could not be put in one first. Nothing is written then.
    pub fn restore_canon_version(
        &self,
        work_id: &str,
        document: &str,
        version_id: &str,
    ) -> Result<CanonDocumentView, EngineError> {
        let _one_at_a_time = lock(&self.recording);
        let work = self.canon_work(work_id)?;
        let root = self.root()?;
        let file = canon::file_of(&work, document)?;
        let bytes = store::bytes_of(&root, version_id, &file)
            .ok_or_else(|| EngineError::NotFound(version_id.to_owned()))?;
        self.record_waiting()?;
        // Git runs with neither the state nor the files held: the bytes go back only over the ones kept in a version.
        let restored =
            canon::ready_to_restore(&root, &work, document, bytes).and_then(|recovery| {
                let mut state = self.state();
                let _files = store::review::lock_at(&work)?;
                Ok(state.store.put_back(recovery)?)
            });
        self.tell(WritingEvent::VersionsChanged);
        restored?;
        canon::view(&work, document)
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
        let mut hold = self.hold(work_id)?;
        let (state, work) = hold.parts();
        canon::dismiss(&mut state.store, work, document, line)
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
        let receive = self.start_attribution(work_id, document)?;
        let stage = receive.recv().map_err(io::Error::other)?;
        Ok(stage)
    }

    pub(crate) fn start_attribution(
        &self,
        work_id: &str,
        document: &str,
    ) -> Result<mpsc::Receiver<ReviewStage>, EngineError> {
        let mut server = self.room_for_a_run()?;
        let vivarium = server.tools(work_id)?.clone();
        let work = vivarium.directory().clone();
        if !canon::exists(&work, document) {
            return Err(EngineError::NotFound(document.to_owned()));
        }
        let model = self.model_for_work(Task::Migration, &work)?;
        let audit = self.state().store.review_integrity(work.clone());
        let assistant = self
            .assistant_for(model, &work)
            .noting(self.task_note(&work, "canon", document));
        let errand = Errand::Canon(proposals::CanonScope {
            document: document.to_owned(),
            write: self.attribution_writer(&work, document),
        });
        server.runs.start(
            vivarium,
            assistant,
            Launch {
                errand,
                audit,
                ending: Ending::Nothing,
            },
        )
    }

    /// Keeps what the AI proposes, for the lines of the document that nobody marks.
    fn attribution_writer(&self, work: &Directory, document: &str) -> proposals::CanonWriter {
        let weak = Arc::downgrade(&self.state);
        let document = document.to_owned();
        let work = work.clone();
        Box::new(move |attributions| {
            let state = weak
                .upgrade()
                .ok_or_else(|| EngineError::Invalid("the engine is closing".to_owned()))?;
            let mut state = lock_state(&state);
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
