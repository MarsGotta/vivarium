//! What the story's checks say about the work, for the screens: the function of the characters and the
//! setups and payoffs. Both are read from the author's files, again only when one of them changes; nothing is written.

use crate::base::error::EngineError;
use crate::engine::Engine;
use crate::story::functions::{self, StoryFunctions};
use crate::story::setups::{self, StorySetups};

impl Engine {
    /// What each character moves part by part, the arcs the story announced and the warnings that
    /// come from both.
    ///
    /// # Errors
    /// When the work is not there or cannot be read.
    pub fn story_functions(&self, work_id: &str) -> Result<StoryFunctions, EngineError> {
        let read = || self.read_functions(work_id);
        let Ok(open) = self.index_work(work_id) else {
            return read();
        };
        let sources = || self.work_sources(&open, Vec::new());
        open.kept.functions.get(sources, read)
    }

    fn read_functions(&self, work_id: &str) -> Result<StoryFunctions, EngineError> {
        let path = self.work(work_id)?;
        Ok(functions::read(&self.opened_work(&path)?))
    }

    /// The setups the story planted and has not paid, and the payoffs nothing planted, each with the
    /// quote and the place of its scene.
    ///
    /// # Errors
    /// When the work is not there or cannot be read.
    pub fn story_setups(&self, work_id: &str) -> Result<StorySetups, EngineError> {
        let read = || self.read_setups(work_id);
        let Ok(open) = self.index_work(work_id) else {
            return read();
        };
        let sources = || self.work_sources(&open, Vec::new());
        open.kept.setups.get(sources, read)
    }

    fn read_setups(&self, work_id: &str) -> Result<StorySetups, EngineError> {
        let path = self.work(work_id)?;
        let work = self.opened_work(&path)?;
        Ok(setups::read(&work, work.root_types()))
    }
}
