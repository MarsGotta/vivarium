//! The skills Settings shows, and the mode the author gives each one.

use super::{Engine, lock};
use crate::error::EngineError;
use crate::skills::{self, SkillInfo, SkillMode, Skills};

/// The author's own folders for social networks and brand: outside Vivarium, so their skills are not listed.
const OUTSIDE: [&str; 2] = ["redes", "marca"];

/// Whether a skill belongs to a folder outside Vivarium: its name is `redes`, `marca` or starts with one of them.
fn is_outside(name: &str) -> bool {
    let first = name
        .split(['-', '_', '/', '.', ' '])
        .next()
        .unwrap_or_default();
    OUTSIDE
        .iter()
        .any(|folder| first.eq_ignore_ascii_case(folder))
}

impl Engine {
    /// The skills in the author space's `skills/` folder, each with the mode the author gave it. The ones
    /// of `redes/` and `marca/` are left out: those folders are outside Vivarium.
    ///
    /// # Errors
    /// When the app was not launched on a space, or its settings cannot be read.
    pub fn skills(&self) -> Result<Vec<SkillInfo>, EngineError> {
        let state = lock(&self.state);
        let skills = Skills::in_space(state.root()?)
            .map_err(|error| EngineError::Invalid(error.to_string()))?;
        let mut listed = skills.all();
        listed.retain(|skill| !is_outside(&skill.name));
        Ok(listed)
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
}
