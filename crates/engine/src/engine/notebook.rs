//! The work's notebook: what the author decided, what they revised and what the kit keeps beside them.

use serde::Serialize;
use ts_rs::TS;

use super::{Engine, lock};
use crate::error::EngineError;
use crate::notebook::{self, NotebookEdit, NotebookEntry};
use crate::roots;
use crate::store::{self, Directory};
use crate::tree;

/// Who knows a thing from a part on, as a root declares it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct LedgerKnows {
    /// The name of the one who knows.
    pub name: String,
    /// Where it comes to be known, when the root says.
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
    /// The kind: `decision`, `revision` or one the kit adds.
    pub kind: String,
    /// The name the kit gives the section; the interface names the two every work has.
    pub label: Option<String>,
    /// What the section keeps, in a line, when the kit says.
    pub hint: Option<String>,
    /// Its entries, newest first.
    pub entries: Vec<NotebookEntry>,
    /// The roots that declare what the section is about, for a kind the kit keeps in roots too.
    pub ledger: Vec<LedgerRow>,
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
        Ok(self.read_notebook(&work, None))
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
        notebook::create(&mut state.store, &work, &config, kind, title, day, about)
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
        notebook::save(&mut state.store, &work, &config, id, base, edit)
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

/// The roots that declare who knows what, with who and since where, as the kit's keys say.
fn ledger(engine: &Engine, work: &Directory, nodes: &[tree::Node]) -> Vec<LedgerRow> {
    let Some(config) = crate::kit::preparation(engine.kit_for(work.path())) else {
        return Vec::new();
    };
    let columns = &config.knowledge_columns;
    let mut rows: Vec<LedgerRow> = roots::root_sources(work)
        .into_iter()
        .filter_map(|root| {
            let source = vivarium_core::split(&root.source);
            let header = vivarium_core::RootHeader::read(source.front)?;
            let knows: Vec<LedgerKnows> = header
                .records(&config.knowledge, columns)
                .into_iter()
                .filter_map(|cells| {
                    let who = cells.first().copied().flatten()?;
                    let since = cells.get(1).copied().flatten();
                    Some(LedgerKnows {
                        name: named(work, &root.id, who, nodes).0,
                        since: since.map(|since| named(work, &root.id, since, nodes).0),
                    })
                })
                .collect();
            let unaware: Vec<String> = header
                .records(&config.unaware, &[])
                .into_iter()
                .filter_map(|cells| cells.first().copied().flatten())
                .map(|who| named(work, &root.id, who, nodes).0)
                .collect();
            (!knows.is_empty() || !unaware.is_empty()).then_some(LedgerRow {
                id: root.id,
                name: root.name,
                knows,
                unaware,
            })
        })
        .collect();
    rows.sort_by_key(|row| row.name.to_lowercase());
    rows
}
