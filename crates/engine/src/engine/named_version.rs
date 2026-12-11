//! A version the author names, from the Versions tab and the cycle menu. It is the branch as it is
//! saved, recorded beside the automatic ones: nothing about the text changes.

use std::path::Path;

use super::{Engine, EngineEvent, lock};
use crate::error::EngineError;
use crate::payload::NamedOutcome;
use crate::{store, tree};

/// The longest name a version may be given.
const NAME_LIMIT: usize = 80;

impl Engine {
    /// Records the branch as it is saved now as a version with the author's name.
    ///
    /// # Errors
    /// When the name is empty or too long, the branch is not there, or git cannot be read.
    pub fn save_named_version(
        &self,
        work_id: &str,
        branch_id: &str,
        name: &str,
    ) -> Result<NamedOutcome, EngineError> {
        let name = valid_name(name)?;
        let _recording = lock(&self.recording);
        let mut state = lock(&self.state);
        let path = state.work(work_id)?;
        let work = store::Directory::open(&path)?;
        let _files = store::review::lock_at(&work)?;
        let file = tree::resolve(&path, branch_id)
            .ok_or_else(|| EngineError::NotFound(branch_id.to_owned()))?;
        let root = state.root()?.to_path_buf();
        if let Some(refused) = refusal(&root, &file, &name)? {
            return Ok(refused);
        }
        let recorded =
            store::record_named(&root, &work, Path::new(branch_id), &name, &(self.now)());
        if recorded.is_none() {
            return Ok(NamedOutcome::Busy);
        }
        state.store.versioned_paths(&path, &[Path::new(branch_id)]);
        let _ = self.events.send(EngineEvent::VersionsChanged);
        Ok(NamedOutcome::Saved)
    }
}

/// The name the author typed with its spaces made single, when it is a name a version can have.
fn valid_name(name: &str) -> Result<String, EngineError> {
    let name = name.split_whitespace().collect::<Vec<_>>().join(" ");
    if name.is_empty() || name.chars().count() > NAME_LIMIT || name.chars().any(char::is_control) {
        return Err(EngineError::Invalid("the name of a version".to_owned()));
    }
    Ok(name)
}

/// Whether the branch's file already has a version with that name, whatever its capitals.
fn name_taken(
    root: &std::path::Path,
    file: &std::path::Path,
    name: &str,
) -> Result<bool, EngineError> {
    let subject = format!("{}{name}", store::NAMED_PREFIX).to_lowercase();
    let listed = store::list(root, file)
        .ok_or_else(|| EngineError::Io("the versions could not be read".to_owned()))?;
    Ok(listed
        .iter()
        .any(|version| version.subject.to_lowercase() == subject))
}

/// Why a version cannot be named now, when it cannot: the space keeps none, or the name is taken.
fn refusal(
    root: &std::path::Path,
    file: &std::path::Path,
    name: &str,
) -> Result<Option<NamedOutcome>, EngineError> {
    if !store::keeps(root) {
        return Ok(Some(NamedOutcome::NotKept));
    }
    Ok(name_taken(root, file, name)?.then_some(NamedOutcome::NameTaken))
}
