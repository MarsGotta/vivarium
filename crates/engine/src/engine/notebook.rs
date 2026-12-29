//! The work's notebook: what the author decided, what they revised and what the kit keeps beside them.

use serde::Serialize;
use ts_rs::TS;

use super::{Engine, lock};
use crate::error::EngineError;
use crate::knowers;
use crate::notebook::{self, NotebookEdit, NotebookEntry, UnreadableNote};
use crate::roots;
use crate::store::{self, Directory, Moment, Outcome};
use crate::tree;

/// Who knows a thing from a part on, as a root declares it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct LedgerKnows {
    /// The name of the one who knows.
    pub name: String,
    /// Where it comes to be known, when the root names a part; none when it is known from the start.
    pub since: Option<String>,
}

/// A root that declares who knows what. It stays a root; the notebook only shows it, and opening it
/// edits it where it lives.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct LedgerRow {
    /// The root's id.
    pub id: String,
    /// The root's name.
    pub name: String,
    /// Who knows it.
    pub knows: Vec<LedgerKnows>,
    /// Who does not.
    pub unaware: Vec<String>,
}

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
    /// The roots that declare what the section is about, for a kind the kit keeps in roots too.
    pub ledger: Vec<LedgerRow>,
    /// The notes that are there and cannot be read; only the notes' section has any.
    pub unreadable: Vec<UnreadableNote>,
}

/// Who knows what in the work, as the Raíces view shows it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct KnowledgeView {
    /// The roots that declare who knows what or who does not, by name.
    pub rows: Vec<LedgerRow>,
    /// Old notebook entries about it, shown read-only until the author removes them.
    pub notes: Vec<NotebookEntry>,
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
        let mut notebook = self.read_notebook(&work, None);
        // What the roots' own view keeps (who knows what) is not a section here.
        let config = crate::kit::decisions(self.kit_for(work.path()));
        notebook.sections.retain(|section| {
            !config
                .as_ref()
                .and_then(|config| config.kind(&section.kind))
                .is_some_and(|kind| kind.in_roots)
        });
        Ok(notebook)
    }

    /// Who knows what, computed from the roots that declare it (their known-by and unknown-by lines), and
    /// the notes the notebook kept about it before the roots did.
    ///
    /// # Errors
    /// When the work is not there.
    pub fn knowledge_view(&self, work_id: &str) -> Result<KnowledgeView, EngineError> {
        let work = Directory::open(&self.work(work_id)?)?;
        let nodes = tree::scan_open(&work, &self.work_kit(work.path()));
        let config = crate::kit::decisions(self.kit_for(work.path()));
        let notes = config
            .as_ref()
            .and_then(|config| {
                config
                    .kinds()
                    .into_iter()
                    .find(|kind| kind.in_roots)
                    .map(|kind| self.read_notebook(&work, Some(&kind.id)))
            })
            .and_then(|notebook| notebook.sections.into_iter().next())
            .map(|section| section.entries)
            .unwrap_or_default();
        Ok(KnowledgeView {
            rows: ledger(self, &work, &nodes),
            notes,
        })
    }

    pub(crate) fn read_notebook(&self, work: &Directory, only: Option<&str>) -> Notebook {
        let Some(config) = crate::kit::decisions(self.kit_for(work.path())) else {
            return Notebook {
                sections: Vec::new(),
            };
        };
        let nodes = tree::scan_open(work, &self.work_kit(work.path()));
        let mut entries = notebook::read_entries(work, &config);
        for entry in &mut entries {
            entry.about_name = entry.about.as_deref().and_then(|about| {
                let at = nodes.iter().position(|node| node.id == about)?;
                Some(tree::trail(&nodes, at).join(" › "))
            });
        }
        let sections = config
            .kinds()
            .into_iter()
            .filter(|kind| only.is_none_or(|only| only == kind.id))
            .map(|kind| NotebookSection {
                entries: entries
                    .iter()
                    .filter(|entry| entry.kind == kind.id)
                    .cloned()
                    .collect(),
                unreadable: if kind.id == notebook::NOTE {
                    notebook::unreadable_notes(work, &config)
                } else {
                    Vec::new()
                },
                ledger: if kind.ledger {
                    ledger(self, work, &nodes)
                } else {
                    Vec::new()
                },
                kind: kind.id,
                label: kind.label,
                hint: kind.hint,
            })
            .collect();
        Notebook { sections }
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
        let mut state = lock(&self.state);
        let path = state.work(work_id)?;
        let config = crate::kit::decisions(self.kit_for(&path))
            .ok_or_else(|| EngineError::Invalid("this kit has no notebook".to_owned()))?;
        let today = self.today();
        let day = today.get(..10).unwrap_or(&today);
        let work = Directory::open(&path)?;
        let _files = store::review::lock_at(&work)?;
        let new = notebook::NewEntry {
            kind,
            title,
            date: day,
            about,
            ..Default::default()
        };
        notebook::create(&mut state.store, &work, &config, &new)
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
        self.keep_note_copy(work_id, id, base)?;
        let mut state = lock(&self.state);
        let path = state.work(work_id)?;
        let config = self.notebook_config(&path)?;
        let work = Directory::open(&path)?;
        let files = store::review::lock_at(&work)?;
        notebook::delete(&mut state.store, &work, &config, id, base)?;
        drop(files);
        drop(state);
        self.version(Moment::Now);
        Ok(())
    }

    pub(super) fn notebook_config(
        &self,
        work: &std::path::Path,
    ) -> Result<crate::kit::DecisionsConfig, EngineError> {
        crate::kit::decisions(self.kit_for(work))
            .ok_or_else(|| EngineError::Invalid("this kit has no notebook".to_owned()))
    }

    /// Puts the note, as it is saved, in a version before it is removed.
    fn keep_note_copy(&self, work_id: &str, id: &str, base: &str) -> Result<(), EngineError> {
        {
            let mut state = lock(&self.state);
            let path = state.work(work_id)?;
            let config = self.notebook_config(&path)?;
            let work = Directory::open(&path)?;
            let _files = store::review::lock_at(&work)?;
            let bytes = notebook::removal(&work, &config, id, base)?;
            if !store::keeps(state.root()?) {
                return Err(EngineError::Invalid(
                    "this space keeps no versions, so nothing is deleted".to_owned(),
                ));
            }
            state
                .store
                .keep_copies(&work, &[(std::path::PathBuf::from(id), bytes)]);
        }
        match self.version(Moment::Now) {
            Outcome::Failed => Err(EngineError::SaveFailed(
                "a copy could not be put in the history".to_owned(),
            )),
            _ => Ok(()),
        }
    }

    /// Saves the author's changes to an entry, when its file is still the one they saw.
    ///
    /// # Errors
    /// When the entry is not there, it changed outside Vivarium or its front matter cannot be edited.
    pub fn save_notebook_entry(
        &self,
        work_id: &str,
        id: &str,
        base: &str,
        edit: &NotebookEdit,
    ) -> Result<NotebookEntry, EngineError> {
        let mut state = lock(&self.state);
        let path = state.work(work_id)?;
        let config = crate::kit::decisions(self.kit_for(&path))
            .ok_or_else(|| EngineError::Invalid("this kit has no notebook".to_owned()))?;
        let work = Directory::open(&path)?;
        let _files = store::review::lock_at(&work)?;
        let now = (self.now)();
        notebook::save(&mut state.store, &work, &config, id, (base, &now), edit)
    }
}

/// The name a reference in a root's list gives: the root it points to, or the file's own name.
fn named(
    work: &Directory,
    from: &str,
    value: &str,
    nodes: &[tree::Node],
) -> (String, Option<String>) {
    let target = roots::reference_path(from, value)
        .map(|path| path.to_string_lossy().into_owned())
        .unwrap_or_default();
    let name = roots::root_sources(work)
        .into_iter()
        .find(|root| root.id == target)
        .map(|root| root.name);
    let branch = nodes
        .iter()
        .position(|node| node.id == target)
        .map(|at| tree::trail(nodes, at).join(" › "));
    let stem = std::path::Path::new(value)
        .file_stem()
        .and_then(|stem| stem.to_str())
        .unwrap_or(value)
        .to_owned();
    (name.or_else(|| branch.clone()).unwrap_or(stem), branch)
}

/// The kinds of root that are about who knows what: those whose fields hold the kit's list of who knows.
fn knowledge_kinds(work: &Directory, key: &str) -> Vec<&'static str> {
    crate::kit::of_work(work.path())
        .or_else(|| crate::kit::registry().first())
        .map_or_else(Vec::new, |data| {
            data.root_types
                .iter()
                .filter(|kind| kind.fields.iter().any(|field| field.key == key))
                .map(|kind| kind.id.as_str())
                .collect()
        })
}

/// The roots that declare who knows what, with who and since where, as the kit's keys say, and every root of a
/// kind that is about it (a secret) even while nobody is recorded.
fn ledger(engine: &Engine, work: &Directory, nodes: &[tree::Node]) -> Vec<LedgerRow> {
    let Some(config) = crate::kit::preparation(engine.kit_for(work.path())) else {
        return Vec::new();
    };
    let kinds = knowledge_kinds(work, &config.knowledge);
    let mut rows: Vec<LedgerRow> = roots::root_sources(work)
        .into_iter()
        .filter_map(|root| {
            let source = vivarium_core::split(root.seen());
            let header = vivarium_core::RootHeader::read(source.front)?;
            // A suspicion is not knowing.
            let knows: Vec<LedgerKnows> = knowers::entries(&header, &config.knowledge)
                .into_iter()
                .filter(|line| !line.suspects)
                .map(|line| {
                    let since = line
                        .since
                        .filter(|since| !since.trim().is_empty() && *since != knowers::ALWAYS);
                    LedgerKnows {
                        name: named(work, &root.id, line.who, nodes).0,
                        since: since.map(|since| named(work, &root.id, since, nodes).0),
                    }
                })
                .collect();
            let unaware: Vec<String> = header
                .records(&config.unaware, &[])
                .into_iter()
                .filter_map(|cells| cells.first().copied().flatten())
                .map(|who| named(work, &root.id, who, nodes).0)
                .collect();
            let about = header
                .text("type")
                .is_some_and(|kind| kinds.contains(&kind));
            (about || !knows.is_empty() || !unaware.is_empty()).then_some(LedgerRow {
                id: root.id.clone(),
                name: root.name.clone(),
                knows,
                unaware,
            })
        })
        .collect();
    rows.sort_by_key(|row| row.name.to_lowercase());
    rows
}
