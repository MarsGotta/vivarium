//! What the pages of Decisiones and Revisiones do with one action, each of them able to be taken back.

use std::path::PathBuf;

use serde::Serialize;
use ts_rs::TS;

use crate::base::error::EngineError;
use crate::engine::{Engine, State};
use crate::kit::{self, DecisionsConfig};
use crate::notebook::decisions::{self, DecisionMark};
use crate::notebook::{self, KEPT, NotebookEdit, NotebookEntry};
use crate::store::layout::NOTEBOOK;
use crate::store::undo::{Undoable, Written};
use crate::store::{self, Directory};

/// An entry as an action left it, and what takes the action back.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct MarkedEntry {
    /// The entry.
    pub entry: NotebookEntry,
    /// What takes it back.
    pub undo: Undoable,
}

/// The word a decision that holds is written with.
const HOLDS: &str = "decidida";

impl Engine {
    /// Saves an entry's changes and keeps the bytes it had, to take them back.
    ///
    /// # Errors
    /// As [`Engine::save_notebook_entry`].
    pub fn edit_notebook_entry(
        &self,
        work_id: &str,
        id: &str,
        base: &str,
        edit: &NotebookEdit,
    ) -> Result<MarkedEntry, EngineError> {
        let before = self.entry_bytes(work_id, id)?;
        let entry = self.save_notebook_entry(work_id, id, base, edit)?;
        self.kept_entry(work_id, entry, Some(before))
    }

    /// Does one of the decision's actions.
    ///
    /// # Errors
    /// When the decision is not there or changed since it was read, or cannot be written.
    pub fn mark_decision(
        &self,
        work_id: &str,
        id: &str,
        base: &str,
        mark: DecisionMark,
    ) -> Result<MarkedEntry, EngineError> {
        let edit = match mark {
            DecisionMark::Settled => return self.settle_decision(work_id, id, base),
            DecisionMark::Retired => self.retired_word(work_id)?,
            DecisionMark::Restored => HOLDS.to_owned(),
        };
        let edit = NotebookEdit {
            state: Some(edit),
            ..NotebookEdit::default()
        };
        self.edit_notebook_entry(work_id, id, base, &edit)
    }

    /// Writes down a new decision as the author wrote it.
    ///
    /// # Errors
    /// When nothing is written or the file cannot be.
    pub fn write_down_decision(
        &self,
        work_id: &str,
        text: &str,
    ) -> Result<MarkedEntry, EngineError> {
        let entry = self.create_notebook_entry(work_id, notebook::DECISION, text, None)?;
        self.kept_entry(work_id, entry, None)
    }

    fn retired_word(&self, work_id: &str) -> Result<String, EngineError> {
        let work = self.work(work_id)?;
        kit::decisions(self.kit_for(&work))
            .and_then(|config| config.retired_states.first().cloned())
            .ok_or_else(|| EngineError::Invalid("this kit retires no decision".to_owned()))
    }

    fn entry_bytes(&self, work_id: &str, id: &str) -> Result<Vec<u8>, EngineError> {
        let work = Directory::open(&self.work(work_id)?)?;
        work.read(&PathBuf::from(id))
            .map_err(|_| EngineError::ExternalEditConflict)
    }

    pub(crate) fn kept_entry(
        &self,
        work_id: &str,
        entry: NotebookEntry,
        before: Option<Vec<u8>>,
    ) -> Result<MarkedEntry, EngineError> {
        let after = self.entry_bytes(work_id, &entry.id)?;
        let work = Directory::open(&self.work(work_id)?)?;
        let written = Written {
            path: PathBuf::from(&entry.id),
            before,
            after: Some(after),
        };
        let undo = self.state().journal.keep(&work, vec![written]);
        Ok(MarkedEntry { entry, undo })
    }

    fn settle_decision(
        &self,
        work_id: &str,
        id: &str,
        base: &str,
    ) -> Result<MarkedEntry, EngineError> {
        let mut hold = self.hold(work_id)?;
        let (state, work) = hold.parts();
        let kit = self.work_kit(work.path());
        let config = kit::decisions(self.kit_for(work.path()))
            .ok_or_else(|| EngineError::Invalid("this kit has no notebook".to_owned()))?;
        let decision = decisions::plot_decision(work, &config, id)
            .ok_or_else(|| EngineError::NotFound(id.to_owned()))?;
        let mut kept = decision.kept.clone();
        for place in decisions::places(work, &kit, &config, &decision) {
            kept.extend(
                place
                    .hits
                    .iter()
                    .map(|hit| decisions::kept_key(&place.id, &hit.phrase)),
            );
        }
        kept.sort();
        kept.dedup();
        let State { store, journal, .. } = &mut *state;
        let (entry, written) = settled(store, work, &config, id, base, &kept)?;
        let undo = journal.keep(work, vec![written]);
        Ok(MarkedEntry { entry, undo })
    }
}

fn settled(
    store: &mut store::Store,
    work: &Directory,
    config: &DecisionsConfig,
    id: &str,
    base: &str,
    kept: &[String],
) -> Result<(NotebookEntry, Written), EngineError> {
    let path = PathBuf::from(id);
    let before = work.read(&path)?;
    if store::hash(&before) != base {
        return Err(EngineError::ExternalEditConflict);
    }
    let source = std::str::from_utf8(&before)
        .map_err(|_| EngineError::Invalid("the entry is not UTF-8 text".to_owned()))?;
    let parts = vivarium_core::split(source);
    let front = vivarium_core::with_list(parts.front, KEPT, kept)
        .ok_or_else(|| EngineError::Invalid("the entry cannot be edited".to_owned()))?;
    let next = format!("{}{front}{}", parts.bom, parts.body);
    store.write_inside(work, &path, next.as_bytes(), base)?;
    let kind = notebook::DECISION;
    let legacy = !id.starts_with(NOTEBOOK);
    let entry = notebook::entry_of(config, kind, id, &next, legacy)
        .ok_or_else(|| EngineError::Invalid("the entry cannot be read".to_owned()))?;
    let written = Written {
        path,
        before: Some(before),
        after: Some(next.into_bytes()),
    };
    Ok((entry, written))
}
