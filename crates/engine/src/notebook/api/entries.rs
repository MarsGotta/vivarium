//! The work's notebook: what the author decided, what they revised and what the kit keeps beside them.

use serde::Serialize;
use ts_rs::TS;

use crate::base::error::EngineError;
use crate::engine::Engine;
use crate::kit::{self, DecisionsConfig};
use crate::notebook::{self, NotebookEdit, NotebookEntry, UnreadableNote};
use crate::store::{Directory, Moment};
use crate::tree;

/// The entries of one kind.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct NotebookSection {
    /// The kind: `decision`, `revision`, `note` or one the kit adds.
    pub kind: String,
    /// The name the kit gives the section; the interface names those every work has.
    pub label: Option<String>,
    /// What the section keeps, in a line, when the kit says.
    pub hint: Option<String>,
    /// Its entries, newest first.
    pub entries: Vec<NotebookEntry>,
    /// The notes that are there and cannot be read; only the notes' section has any.
    pub unreadable: Vec<UnreadableNote>,
}

/// The work's notebook, one section per kind.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Notebook {
    /// The sections, in the order the interface shows them.
    pub sections: Vec<NotebookSection>,
}

impl Engine {
    /// The notebook of a work, with the entries of both places: the files under `notebook/` and the
    /// decisions the author recorded as roots.
    ///
    /// # Errors
    /// When the work is not there.
    pub fn notebook(&self, work_id: &str) -> Result<Notebook, EngineError> {
        let work = Directory::open(&self.work(work_id)?)?;
        let Some(config) = kit::decisions(self.kit_for(work.path())) else {
            return Ok(Notebook {
                sections: Vec::new(),
            });
        };
        let nodes = tree::scan_open(&work, &self.work_kit(work.path()));
        let mut entries = notebook::read_entries(&work, &config);
        name_what_they_are_about(&mut entries, &nodes);
        // What the roots' own view keeps (who knows what) is not a section here.
        let sections = config
            .kinds()
            .into_iter()
            .filter(|kind| !kind.in_roots)
            .map(|kind| NotebookSection {
                entries: entries
                    .iter()
                    .filter(|entry| entry.kind == kind.id)
                    .cloned()
                    .collect(),
                unreadable: if kind.id == notebook::NOTE {
                    notebook::unreadable_notes(&work, &config)
                } else {
                    Vec::new()
                },
                kind: kind.id,
                label: kind.label,
                hint: kind.hint,
            })
            .collect();
        Ok(Notebook { sections })
    }

    /// The notes the notebook kept about who knows what before the roots declared it, shown read-only until the author
    /// removes them.
    ///
    /// # Errors
    /// When the work is not there.
    pub fn knowledge_view(&self, work_id: &str) -> Result<Vec<NotebookEntry>, EngineError> {
        let work = Directory::open(&self.work(work_id)?)?;
        let nodes = tree::scan_open(&work, &self.work_kit(work.path()));
        Ok(self.old_notes(&work, &nodes))
    }

    /// The notes kept in roots as the list of who knows what shows them, each with where it is about.
    pub(crate) fn old_notes(&self, work: &Directory, nodes: &[tree::Node]) -> Vec<NotebookEntry> {
        let mut notes = self.notes_kept_in_roots(work);
        name_what_they_are_about(&mut notes, nodes);
        notes
    }

    /// The old entries of the kind the kit now keeps in roots, newest first.
    pub(crate) fn notes_kept_in_roots(&self, work: &Directory) -> Vec<NotebookEntry> {
        let Some(config) = kit::decisions(self.kit_for(work.path())) else {
            return Vec::new();
        };
        let kind = config.kinds().into_iter().find(|kind| kind.in_roots);
        let mut notes = kind.map_or_else(Vec::new, |kind| notebook::filed(work, &config, &kind));
        notebook::newest_first(&mut notes);
        notes
    }

    /// Starts an entry of a kind: a file under `notebook/`, with the day and the branch it is about.
    ///
    /// # Errors
    /// When the kind is unknown, the title is empty or the file cannot be written.
    pub fn create_notebook_entry(
        &self,
        work_id: &str,
        kind: &str,
        title: &str,
        about: Option<&str>,
    ) -> Result<NotebookEntry, EngineError> {
        let mut hold = self.hold(work_id)?;
        let (state, work) = hold.parts();
        let config = kit::decisions(self.kit_for(work.path()))
            .ok_or_else(|| EngineError::Invalid("this kit has no notebook".to_owned()))?;
        let today = self.today();
        let day = today.get(..10).unwrap_or(&today);
        let new = notebook::NewEntry {
            kind,
            title,
            date: day,
            about,
            ..Default::default()
        };
        notebook::create(&mut state.store, work, &config, &new)
    }

    /// Takes an old note out of the notebook: its file goes and a copy stays in the versions, the way a
    /// root's does. What it was saved as is put in a version first, and the removal is a version of its own.
    ///
    /// # Errors
    /// If the note changed since the author saw it, is not a file of the notebook, the space keeps no
    /// versions, or the store cannot complete it. Nothing is removed then.
    pub fn delete_notebook_entry(
        &self,
        work_id: &str,
        id: &str,
        base: &str,
    ) -> Result<(), EngineError> {
        self.keep_before_deleting(work_id, |_, work| {
            let config = self.notebook_config(work.path())?;
            let bytes = notebook::removal(work, &config, id, base)?;
            Ok(vec![(std::path::PathBuf::from(id), bytes)])
        })?;
        let mut hold = self.hold(work_id)?;
        let (state, work) = hold.parts();
        let config = self.notebook_config(work.path())?;
        notebook::delete(&mut state.store, work, &config, id, base)?;
        drop(hold);
        self.version(Moment::Now);
        Ok(())
    }

    pub(crate) fn notebook_config(
        &self,
        work: &std::path::Path,
    ) -> Result<DecisionsConfig, EngineError> {
        kit::decisions(self.kit_for(work))
            .ok_or_else(|| EngineError::Invalid("this kit has no notebook".to_owned()))
    }

    /// Saves the author's changes to an entry, when its file is still the one they saw.
    ///
    /// # Errors
    /// When the entry is not there, it changed outside Vivarium or its front matter cannot be edited.
    pub(crate) fn save_notebook_entry(
        &self,
        work_id: &str,
        id: &str,
        base: &str,
        edit: &NotebookEdit,
    ) -> Result<NotebookEntry, EngineError> {
        let mut hold = self.hold(work_id)?;
        let (state, work) = hold.parts();
        let config = kit::decisions(self.kit_for(work.path()))
            .ok_or_else(|| EngineError::Invalid("this kit has no notebook".to_owned()))?;
        let now = (self.now)();
        notebook::save(&mut state.store, work, &config, id, (base, &now), edit)
    }
}

/// Gives each entry the name, with where it is, of the branch it is about.
fn name_what_they_are_about(entries: &mut [NotebookEntry], nodes: &[tree::Node]) {
    for entry in entries {
        entry.about_name = entry.about.as_deref().and_then(|about| {
            let at = nodes.iter().position(|node| node.id == about)?;
            Some(tree::trail(nodes, at).join(" › "))
        });
    }
}
