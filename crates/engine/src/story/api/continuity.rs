//! The check of the author's own links, for the whole space. It only reads.

use crate::base::error::EngineError;
use crate::engine::Engine;
use crate::store::Directory;
use crate::story::continuity::{self, LinkFile};

impl Engine {
    /// Every file of the space with a link to a file that is not there, or to a heading the file no
    /// longer has, by path. The archive and the versions made for reading are not looked at.
    ///
    /// # Errors
    /// When the app was not launched on a space.
    pub fn broken_links(&self) -> Result<Vec<LinkFile>, EngineError> {
        let root = self.root()?;
        let space = Directory::open(&root)?;
        Ok(continuity::broken_links(&space, &root))
    }
}
