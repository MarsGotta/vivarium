use vivarium_core::{Document, read_branch as branch_info, split};

use crate::base::error::EngineError;
use crate::base::locks::lock;
use crate::engine::Engine;
use crate::store::payload::{VersionInfo, VersionList};
use crate::store::{self, Stamp, layout};
use crate::text::blocks::block_view;
use crate::tree;
use crate::writing::event::WritingEvent;
use crate::writing::payload::{BranchView, VersionText};

impl Engine {
    pub(crate) fn left_out(&self) -> bool {
        self.state().store.left_out()
    }

    /// What the Versions tab lists for a branch: when its file last changed, and the versions that
    /// changed it, newest first. Nothing is written.
    ///
    /// # Errors
    /// When the app was not launched on a space, the branch is not there, or the space's repository
    /// cannot be read.
    pub fn branch_versions(
        &self,
        work_id: &str,
        branch_id: &str,
    ) -> Result<VersionList, EngineError> {
        // One that is gone has its history all the same: what she eliminated is still there to open.
        let (file, gone) = match self.branch_file(work_id, branch_id) {
            Ok(file) => (file, None),
            Err(missing) => (self.gone_branch(work_id, branch_id)?, Some(missing)),
        };
        let root = self.root()?;
        let listed = store::list(&root, &file).ok_or_else(|| {
            EngineError::Io("the versions of the branch could not be read".to_owned())
        })?;
        let modified_at = match gone {
            None => Stamp::of(&file)?.seconds(),
            Some(missing) => listed.first().ok_or(missing)?.at,
        };
        Ok(VersionList {
            modified_at,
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

    /// A version of a branch as the editor's blocks show its prose: what reading a version shows.
    /// Nothing is written.
    ///
    /// # Errors
    /// When the app was not launched on a space, the branch is not there, or no version of the
    /// branch has that identifier.
    pub fn version_text(
        &self,
        work_id: &str,
        branch_id: &str,
        version_id: &str,
    ) -> Result<VersionText, EngineError> {
        let file = self.branch_file(work_id, branch_id)?;
        let root = self.root()?;
        let bytes = store::bytes_of(&root, version_id, &file)
            .ok_or_else(|| EngineError::NotFound(version_id.to_owned()))?;
        let source = String::from_utf8(bytes)
            .map_err(|_| EngineError::Invalid("the version is not UTF-8 text".to_owned()))?;
        let verse = tree::is_verse(&self.work(work_id)?, branch_id);
        let document = Document::parse_as(source, verse);
        Ok(VersionText {
            id: version_id.to_owned(),
            blocks: document
                .blocks()
                .iter()
                .map(|block| block_view(&document, block))
                .collect(),
        })
    }

    /// Puts a version's exact bytes back into the open branch's file and records the result as a new
    /// version. No version is replaced and none is lost: what was saved and is in no version yet is
    /// recorded first. The bytes are written only over the bytes the editor was based on, so a change
    /// made outside is never written over without the author choosing.
    ///
    /// # Errors
    /// When the file changed outside, when the branch is not the open one, when no version of the
    /// branch has that identifier, or when what was saved and is in no version yet could not be put
    /// into one first. Nothing is written then.
    pub fn restore_version(
        &self,
        work_id: &str,
        branch_id: &str,
        version_id: &str,
    ) -> Result<BranchView, EngineError> {
        // Nothing else is recorded from here to the new version, so what the author last saved is
        // never left out of every version by the file changing under it.
        let _one_at_a_time = lock(&self.recording);
        let file = self.branch_file(work_id, branch_id)?;
        let bytes = store::bytes_of(&self.root()?, version_id, &file)
            .ok_or_else(|| EngineError::NotFound(version_id.to_owned()))?;
        let source = String::from_utf8(bytes)
            .map_err(|_| EngineError::Invalid("the version is not UTF-8 text".to_owned()))?;
        if layout::document_kind(branch_id).is_none()
            && branch_info(split(&source).front, self.kit_for(&self.work(work_id)?)).is_none()
        {
            return Err(EngineError::Invalid(
                "the version does not contain a branch".to_owned(),
            ));
        }
        self.record_waiting()?;
        let result = self.write_back(work_id, branch_id, source);
        self.tell(WritingEvent::VersionsChanged);
        result
    }
}
