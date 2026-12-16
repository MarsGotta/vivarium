//! The skills Settings shows, and the mode the author gives each one.

use super::{Engine, lock};
use crate::error::EngineError;
use crate::skills::{self, SkillInfo, SkillMode, Skills};

impl Engine {
    /// The skills in the author space's `skills/` folder, each with the mode the author gave it and
    /// whether she hides it (her social-media and brand skills are hidden until she shows them).
    ///
    /// # Errors
    /// When the app was not launched on a space, or its settings cannot be read.
    pub fn skills(&self) -> Result<Vec<SkillInfo>, EngineError> {
        let state = lock(&self.state);
        let skills = Skills::in_space(state.root()?)
            .map_err(|error| EngineError::Invalid(error.to_string()))?;
        Ok(skills.all())
    }

    /// Keeps the mode the author chose for a skill, in the space's settings and through the store.
    /// The skills' own folders are never written.
    ///
    /// # Errors
    /// When the app was not launched on a space, there is no such skill in it, or its settings
    /// cannot be read or written.
    pub fn set_skill_mode(&self, name: &str, mode: SkillMode) -> Result<(), EngineError> {
        let mut state = lock(&self.state);
        let root = state.root()?.to_path_buf();
        skills::choose_mode(&root, &mut state.store, name, mode)
    }

    /// Keeps whether the author hides a skill, in the space's settings and through the store.
    ///
    /// # Errors
    /// When the app was not launched on a space, there is no such skill in it, or its settings
    /// cannot be read or written.
    pub fn set_skill_hidden(&self, name: &str, hidden: bool) -> Result<(), EngineError> {
        let mut state = lock(&self.state);
        let root = state.root()?.to_path_buf();
        skills::choose_hidden(&root, &mut state.store, name, hidden)
    }
}
