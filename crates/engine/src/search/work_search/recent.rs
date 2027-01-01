//! The last searches of each tree. They are this computer's alone: a file beside the app's own settings,
//! outside the author's folder, that never travels.

use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

use vivarium_core::Phrase;

use crate::base::error::EngineError;
use crate::store;

const FILE: &str = "recent-searches.json";
const KEPT: usize = 5;
/// Longer than any sentence she would type: what goes past it is not kept.
const LONGEST: usize = 200;

/// The searches remembered, by tree.
#[derive(Default)]
pub(crate) struct Recent {
    /// The folder the app keeps its own files in, when it says one apart from its settings.
    pub(crate) folder: Option<PathBuf>,
    /// What is remembered while there is no folder to keep it in.
    unkept: BTreeMap<String, Vec<String>>,
}

impl Recent {
    fn read(&self, settings: Option<&PathBuf>) -> BTreeMap<String, Vec<String>> {
        let Some(folder) = self.folder.as_ref().or(settings) else {
            return self.unkept.clone();
        };
        fs::read(folder.join(FILE))
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default()
    }

    fn write(
        &mut self,
        settings: Option<&PathBuf>,
        all: BTreeMap<String, Vec<String>>,
    ) -> Result<(), EngineError> {
        let Some(folder) = self.folder.as_ref().or(settings) else {
            self.unkept = all;
            return Ok(());
        };
        let bytes = serde_json::to_vec(&all).map_err(|error| EngineError::Io(error.to_string()))?;
        store::creation::save_app_setting(&folder.join(FILE), &bytes)?;
        Ok(())
    }

    /// The last searches of a tree, the newest first.
    pub(crate) fn of(&self, settings: Option<&PathBuf>, tree: &str) -> Vec<String> {
        self.read(settings).remove(tree).unwrap_or_default()
    }

    /// Puts `asked` first; the same words asked before are not kept twice.
    pub(crate) fn remember(
        &mut self,
        settings: Option<&PathBuf>,
        tree: &str,
        asked: &str,
    ) -> Result<Vec<String>, EngineError> {
        let mut all = self.read(settings);
        let mut last = all.remove(tree).unwrap_or_default();
        let asked = asked.trim();
        let phrase = Phrase::parse(asked);
        if phrase.is_some() && asked.chars().count() <= LONGEST {
            last.retain(|one| Phrase::parse(one) != phrase);
            last.insert(0, asked.to_owned());
            last.truncate(KEPT);
        }
        all.insert(tree.to_owned(), last.clone());
        self.write(settings, all)?;
        Ok(last)
    }

    pub(crate) fn forget(
        &mut self,
        settings: Option<&PathBuf>,
        tree: &str,
    ) -> Result<(), EngineError> {
        let mut all = self.read(settings);
        if all.remove(tree).is_some() {
            self.write(settings, all)?;
        }
        Ok(())
    }
}
