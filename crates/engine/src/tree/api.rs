//! The engine's calls of this domain: each one takes the lock, asks what the domain knows, writes through the store and tells the windows.

pub(crate) mod deleted;
pub(crate) mod level_undo;
pub(crate) mod levels;
#[cfg(test)]
pub(crate) mod tests;
pub(crate) mod tree_actions;

use std::path::Path;

use crate::base::error::EngineError;
use crate::engine::Engine;
use crate::store::Directory;
use crate::tree::opened::OpenedWork;

impl Engine {
    /// The work at `path` as one command reads it.
    pub(crate) fn opened_work(&self, path: &Path) -> Result<OpenedWork<'_>, EngineError> {
        Ok(OpenedWork::new(Directory::open(path)?, &self.kit))
    }
}
