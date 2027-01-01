//! What the author can do about a finding of the project health: keep a repeated alias in one root,
//! and bring back a work document from the versions. Both write through the store.

use std::path::PathBuf;

use vivarium_core::normalize_name;

use crate::base::error::EngineError;
use crate::engine::Engine;
use crate::kit::templates::root_types_of;
use crate::phone::records::PhoneRecord;
use crate::roots::archived::{self, ArchivedReceipt};
use crate::roots::concepts::KEPT_ALIASES;
use crate::store::{self, Directory, Moment};
use crate::story::health_fix::declarations;
use crate::story::index::WORK_FILES;

impl Engine {
    /// Keeps `alias` in the root `keep` (its id, the path inside the work) and takes it out of every
    /// other root of the work that declares it. Only the alias entry of each header changes; the
    /// rest of the file keeps its bytes. A root that changed since it was read is left as it is and
    /// the whole call fails before anything is written.
    ///
    /// # Errors
    /// When the work is not there, `keep` does not declare the alias, or a header cannot be edited
    /// without rewriting more than the entry.
    pub fn resolve_alias(&self, work_id: &str, alias: &str, keep: &str) -> Result<(), EngineError> {
        let mut hold = self.hold(work_id)?;
        let (state, work) = hold.parts();
        let directory = Directory::open(work.path())?;
        let (kept, edits) = declarations(&directory, &normalize_name(alias.trim()), keep)?;
        if !kept {
            return Err(EngineError::Invalid(
                "the root that keeps the alias does not declare it".into(),
            ));
        }
        for (id, next, base) in &edits {
            state
                .store
                .write_in(&directory, id, next.as_bytes(), base)?;
        }
        let work = work.clone();
        drop(hold);
        self.refresh_mentions(work.path(), work_id);
        Ok(())
    }

    /// Takes `alias` out of every root of the work that declares it: an alias that is part of other
    /// roots' names, which the author chose to drop. Only the alias entry of each header changes.
    ///
    /// # Errors
    /// When the work is not there, no root declares the alias, or a header cannot be edited.
    pub fn drop_alias(&self, work_id: &str, alias: &str) -> Result<(), EngineError> {
        let mut hold = self.hold(work_id)?;
        let (state, work) = hold.parts();
        let directory = Directory::open(work.path())?;
        let (_, edits) = declarations(&directory, &normalize_name(alias.trim()), "")?;
        if edits.is_empty() {
            return Err(EngineError::NotFound(alias.to_owned()));
        }
        for (id, next, base) in &edits {
            state
                .store
                .write_in(&directory, id, next.as_bytes(), base)?;
        }
        let work = work.clone();
        drop(hold);
        self.refresh_mentions(work.path(), work_id);
        Ok(())
    }

    /// Keeps `alias` where it is though it is part of other roots' names: the choice goes to the work's
    /// own record, through the store, and Salud says nothing more of it. The roots are not touched.
    ///
    /// # Errors
    /// When the work is not there or its record cannot be written.
    pub fn keep_alias(&self, work_id: &str, alias: &str) -> Result<(), EngineError> {
        let mut hold = self.hold(work_id)?;
        let (state, work) = hold.parts();
        let directory = Directory::open(work.path())?;
        let mut file = store::review::read_sidecar(&directory, PathBuf::from(KEPT_ALIASES))?;
        let mut kept: Vec<String> = file.decode()?.unwrap_or_default();
        let key = normalize_name(alias.trim());
        if !kept.contains(&key) {
            kept.push(key);
            kept.sort();
            file.save(&mut state.store, &kept)?;
        }
        // A kept alias counts mentions again.
        let work = work.clone();
        drop(hold);
        self.refresh_mentions(work.path(), work_id);
        self.keep_record(PhoneRecord::KeepAlias {
            work_id: work_id.to_owned(),
            alias: alias.to_owned(),
        });
        Ok(())
    }

    /// Brings a missing work document back from the newest version that had it. The version is read,
    /// never changed, and the file is created only if it is still absent.
    ///
    /// # Errors
    /// When `path` is not one of the work's own documents, the space keeps no version of it, or the
    /// file cannot be created.
    pub fn recover_file(&self, work_id: &str, path: &str) -> Result<(), EngineError> {
        if !WORK_FILES.contains(&path) {
            return Err(EngineError::Invalid("not a document of the work".into()));
        }
        let root = self.root()?;
        let work = self.work(work_id)?;
        let file = work.join(path);
        let versions = store::list(&root, &file)
            .ok_or_else(|| EngineError::Io("the versions could not be read".into()))?;
        let bytes = versions
            .iter()
            .find_map(|version| store::bytes_of(&root, &version.id, &file))
            .filter(|bytes| !bytes.is_empty())
            .ok_or_else(|| EngineError::NotFound(path.to_owned()))?;
        let mut state = self.state();
        let _files = store::review::lock(&work)?;
        state.store.create(&file, &bytes)?;
        Ok(())
    }
}

impl Engine {
    /// Brings the notes of the archive that the kit has a root type for into the work's roots, as the author saw them proposed
    /// (`fingerprint`). Each goes to its type's folder with its bytes as they are, but its `type` named as the kit names it; a
    /// note whose place is taken stays in the archive and is said. One journalled step through the store, and a version.
    ///
    /// # Errors
    /// When the archive is not what the author saw, or the step cannot be made.
    pub fn bring_archived_roots(
        &self,
        work_id: &str,
        fingerprint: &str,
    ) -> Result<ArchivedReceipt, EngineError> {
        let receipt = {
            let mut state = self.state();
            let work = state.work(work_id)?;
            let _files = store::review::lock(&work)?;
            let directory = Directory::open(&work)?;
            archived::bring(
                &mut state.store,
                &directory,
                &root_types_of(&work),
                fingerprint,
            )?
        };
        self.version(Moment::Now);
        let work = self.work(work_id)?;
        self.refresh_mentions(&work, work_id);
        Ok(receipt)
    }

    /// Hides the proposal to bring the archive's notes in, until the archive changes.
    ///
    /// # Errors
    /// When the archive is not what the author saw, or the choice cannot be written.
    pub fn decline_archived_roots(
        &self,
        work_id: &str,
        fingerprint: &str,
    ) -> Result<(), EngineError> {
        let mut hold = self.hold(work_id)?;
        let (state, work) = hold.parts();
        let directory = Directory::open(work.path())?;
        archived::decline(
            &mut state.store,
            &directory,
            &root_types_of(work.path()),
            fingerprint,
        )
    }
}
