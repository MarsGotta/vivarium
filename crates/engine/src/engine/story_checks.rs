//! What Comprobar and the scene popover ask about the scenes: the warnings about the story's time and
//! about who knows what, and the names a scene suggests for its data. Nothing here writes.

use super::Engine;
use crate::error::EngineError;
use crate::story_scenes::{self, SceneSuggestions, StoryWarning};
use crate::{store, tree};

impl Engine {
    /// The warnings the scenes of a work raise about the story's time and about who knows what, for
    /// one part: each with the words that show it, where it is and what to do. A warning about a
    /// part compares it with the others, so the whole work is read; the files are not written.
    ///
    /// # Errors
    /// When the work is not there or the branch is not one of its parts.
    pub fn story_warnings(
        &self,
        work_id: &str,
        branch_id: &str,
    ) -> Result<Vec<StoryWarning>, EngineError> {
        let work = self.work(work_id)?;
        let directory = store::Directory::open(&work)?;
        let kit = crate::kit::for_work(&self.kit, &work);
        if !tree::scan_open(&directory, &kit)
            .iter()
            .any(|node| node.id == branch_id)
        {
            return Err(EngineError::NotFound(branch_id.to_owned()));
        }
        Ok(story_scenes::warnings(
            &directory,
            &kit,
            self.root_types_for(&work),
            Some(branch_id),
        ))
    }

    /// The places and the characters a scene's prose names, for its popover.
    ///
    /// # Errors
    /// When the work is not there, or the part has no such scene.
    pub fn scene_suggestions(
        &self,
        work_id: &str,
        branch_id: &str,
        scene: u32,
    ) -> Result<SceneSuggestions, EngineError> {
        let work = self.work(work_id)?;
        let directory = store::Directory::open(&work)?;
        let kit = crate::kit::for_work(&self.kit, &work);
        story_scenes::suggestions_for(
            &directory,
            &kit,
            self.root_types_for(&work),
            branch_id,
            scene as usize,
        )
        .ok_or_else(|| EngineError::NotFound(branch_id.to_owned()))
    }
}
