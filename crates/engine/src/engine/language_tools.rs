//! What the author tunes about language and craft: the norm rules they turn off, the words they
//! ignore in one work, the names the check finds that are not roots, and the crutch words they track.
//! Nothing here asks a model.

use std::fs;

use serde::Serialize;
use ts_rs::TS;
use vivarium_core::{Document, unknown_names};

use super::{Engine, EngineEvent, lock};
use crate::{
    error::EngineError,
    language::{self, IgnoreEdit, IgnoredWords},
    payload::NormKind,
    tree,
};

/// A capitalised word that looks like the name of a root and is not one.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct UnknownNameCard {
    /// The word as it is written.
    pub word: String,
    /// How many times it appears.
    pub count: usize,
    /// The block of its first appearance.
    pub block: usize,
    /// The root it looks like an alias of, when it abbreviates one.
    pub root_id: Option<String>,
    /// The name of that root as it is written in the text.
    pub root_name: Option<String>,
}

impl Engine {
    /// The norm rules the author turned off in Settings.
    pub(super) fn norm_disabled(&self) -> Result<Vec<NormKind>, EngineError> {
        Ok(self.spelling_settings(None)?.norm_disabled)
    }

    /// Reads the crutch words and phrases the author tracks, or replaces them through the store.
    ///
    /// # Errors
    /// When the space's settings cannot be read or written.
    pub fn crutch_words(&self, next: Option<Vec<String>>) -> Result<Vec<String>, EngineError> {
        let mut state = lock(&self.state);
        let root = state.root()?.to_path_buf();
        language::crutch_words(&root, &mut state.store, next)
    }

    /// The words and names the work's author asked to leave alone.
    ///
    /// # Errors
    /// When the work is not there or its sidecar cannot be read.
    pub fn spelling_ignored(&self, work_id: &str) -> Result<IgnoredWords, EngineError> {
        language::ignored(&self.work(work_id)?)
    }

    /// Leaves a word alone in one work, marks it again, or takes the underlines of the work away. Saved through the store as a work sidecar
    /// so it survives re-indexing; every window checks again.
    ///
    /// # Errors
    /// When the work is not there, the word is not one word, or the sidecar cannot be saved.
    pub fn ignore_spelling(
        &self,
        work_id: &str,
        edit: IgnoreEdit,
    ) -> Result<IgnoredWords, EngineError> {
        let space = self.spelling_settings(None)?.enabled;
        let mut state = lock(&self.state);
        let work = state.work(work_id)?;
        let list = language::ignore(&work, &mut state.store, edit.clone(), space)?;
        drop(state);
        let _ = self.events.send(EngineEvent::SpellingSettingsChanged);
        self.keep_record(super::PhoneRecord::Ignore {
            work_id: work_id.to_owned(),
            edit,
        });
        Ok(list)
    }

    /// The capitalised words of a branch, as saved, that look like a root's name and are not one.
    /// `flagged` holds the words the spelling check marks, which lets a repeated unknown word count.
    ///
    /// # Errors
    /// When the work or the branch is not there, or the file cannot be read.
    pub fn unknown_names(
        &self,
        work_id: &str,
        branch_id: &str,
        flagged: &[String],
    ) -> Result<Vec<UnknownNameCard>, EngineError> {
        let work = self.work(work_id)?;
        let file = tree::resolve(&work, branch_id)
            .ok_or_else(|| EngineError::NotFound(branch_id.to_owned()))?;
        let document =
            Document::parse_as(fs::read_to_string(file)?, tree::is_verse(&work, branch_id));
        let names = self.root_names(&work)?;
        let known: Vec<(&str, &str)> = names
            .entries()
            .iter()
            .map(|(id, name)| (id.as_str(), name.as_str()))
            .collect();
        let settings = self.spelling_settings(None)?;
        let ignored = language::ignored(&work)?;
        let skip: Vec<String> = settings
            .words
            .into_iter()
            .chain(ignored.names)
            .chain(ignored.words)
            .collect();
        Ok(unknown_names(&document, &known, flagged, &skip)
            .into_iter()
            .map(|found| UnknownNameCard {
                word: found.word,
                count: found.count,
                block: found.block,
                root_id: found.root.as_ref().map(|(id, _)| id.clone()),
                root_name: found.root.map(|(_, name)| name),
            })
            .collect())
    }
}
