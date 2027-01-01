//! The health of a work: what is missing, broken or behind in its files.

use std::path::Path;

use crate::base::error::EngineError;
use crate::base::locks::lock;
use crate::engine::Engine;
use crate::kit;
use crate::notebook;
use crate::store;
use crate::store::index::Cache;
use crate::store::layout::PlaceKind;
use crate::store::stamps::file_stamp;
use crate::story::api::work_index::Work;
use crate::story::continuity;
use crate::story::index::{HealthFinding, HealthIndex};
use crate::tree;
use crate::tree::opened::OpenedWork;
use crate::writing::api::part_cover;

/// The header images that branches name and that are not there.
fn missing_covers(work: &OpenedWork<'_>) -> impl Iterator<Item = HealthFinding> {
    let missing = |node: &&tree::Node| {
        let source = work.text(&node.id);
        source
            .is_some_and(|source| part_cover::cover_is_missing(work.directory(), &node.id, source))
    };
    work.nodes()
        .iter()
        .filter(missing)
        .map(|node| HealthFinding::MissingCover {
            branch_id: node.id.clone(),
            title: node.label.clone(),
        })
}

/// The notes of the notebook that cannot be read, which no index keeps.
fn unreadable_notes(work: &OpenedWork<'_>) -> impl Iterator<Item = HealthFinding> {
    kit::decisions(work.named_kit())
        .map(|config| notebook::unreadable_notes(work.directory(), &config))
        .unwrap_or_default()
        .into_iter()
        .map(|note| HealthFinding::Unreadable {
            place: PlaceKind::Entry,
            id: note.id,
            title: note.title,
        })
}

impl Engine {
    /// Reads the current health findings for the open work.
    ///
    /// # Errors
    /// If the work or its root index cannot be read.
    pub fn project_health(&self, work_id: &str) -> Result<Vec<HealthFinding>, EngineError> {
        let mut findings = self.work_health(work_id)?;
        if self.state().store.refused() {
            findings.insert(0, HealthFinding::VersionsRefused);
        }
        Ok(findings)
    }

    /// What the files say, kept while none of them changes, and what another program left unreadable.
    fn work_health(&self, work_id: &str) -> Result<Vec<HealthFinding>, EngineError> {
        let findings = match self.index_work(work_id) {
            Ok(open) => {
                // What the index holds decides whether it is behind the files.
                let sources = || self.work_sources(&open, Cache::state(&open.directory));
                let read = || self.read_health(work_id);
                open.kept.findings.get(sources, read)?
            }
            Err(_) => self.read_health(work_id)?,
        };
        Ok(self.with_unreadable(work_id, findings))
    }

    fn read_health(&self, work_id: &str) -> Result<Vec<HealthFinding>, EngineError> {
        let work = self.opened_work(&self.work(work_id)?)?;
        let mut findings = match self.index_work(work_id) {
            Ok(open) => {
                let mut findings = lock(&open.health).query(&open.directory, work.root_types())?;
                let stale = self.stale_branches(&open, |branch| work.text(branch));
                if !stale.is_empty() {
                    findings.push(HealthFinding::IndexStale {
                        branches: u32::try_from(stale.len()).unwrap_or(u32::MAX),
                    });
                }
                findings
            }
            // A tree that is not open is read as it is on disk: its cache is only read while it is open.
            Err(_) => HealthIndex::default().query(work.directory(), work.root_types())?,
        };
        let links = self.links_nowhere(work_id, &work, &findings)?;
        findings.extend(links);
        findings.extend(missing_covers(&work));
        findings.extend(unreadable_notes(&work));
        Ok(findings)
    }

    /// The files of a work whose links lead nowhere, each said once: a root whose links the checks of its
    /// fields and text already name is not said again.
    fn links_nowhere(
        &self,
        work_id: &str,
        work: &OpenedWork<'_>,
        found: &[HealthFinding],
    ) -> Result<Vec<HealthFinding>, EngineError> {
        let root = self.root()?;
        let space = store::Directory::open(&root)?;
        let files = continuity::work_files(&space, work_id);
        let stamps: Vec<_> = files
            .iter()
            .map(|file| {
                let stamp = space
                    .open_regular(file)
                    .and_then(|opened| opened.metadata());
                (file.clone(), stamp.ok().map(|meta| file_stamp(&meta)))
            })
            .collect();
        let read = || continuity::links_of(&space, &root, &files);
        let linked = match self.index_work(work_id) {
            Ok(open) => open.links(stamps, read),
            Err(_) => read(),
        };
        let named: Vec<&str> = found
            .iter()
            .filter_map(|finding| match finding {
                HealthFinding::BrokenLink { root_id, .. } => Some(root_id.as_str()),
                _ => None,
            })
            .collect();
        // The tree is scanned only if a branch is among them: what the editor can open.
        let in_tree = |id: &str| work.nodes().iter().any(|node| node.id == id);
        Ok(linked
            .into_iter()
            .filter(|file| !named.contains(&file.id.as_str()))
            .map(|file| HealthFinding::LinksNowhere {
                opens: file.kind != PlaceKind::Branch || in_tree(&file.id),
                place: file.kind,
                id: file.id,
                title: file.title,
                links: u32::try_from(file.problems.len()).unwrap_or(u32::MAX),
            })
            .collect())
    }

    /// Rebuilds what the index kept of the branches that changed since: its rows are forgotten and
    /// the next read makes them again from the files. Nothing of the author's is written.
    ///
    /// # Errors
    /// If the work is not the open one.
    pub fn rebuild_index(&self, work_id: &str) -> Result<(), EngineError> {
        let open = self.index_work(work_id)?;
        let stale = self.stale_branches(&open, |_| None);
        if !stale.is_empty()
            && let Some(cache) = Cache::open(&self.root()?, &open.directory)
        {
            cache.forget(&stale);
        }
        Ok(())
    }

    /// The branches another program changed since the index read them. What Vivarium wrote itself is no news: the next reading
    /// takes it. `held` is what a file held when this command already read it.
    fn stale_branches<'a>(
        &self,
        open: &Work,
        held: impl Fn(&str) -> Option<&'a str>,
    ) -> Vec<String> {
        let bytes = |branch: &str| {
            let held = held(branch).map(|text| text.as_bytes().to_vec());
            held.or_else(|| open.directory.read(Path::new(branch)).ok())
        };
        // Asking must not make a cache that is not there, nor ask git about it.
        let cache = Cache::peek(&open.directory);
        let mut stale = cache.map_or_else(Vec::new, |cache| cache.stale_branches(&bytes));
        if !stale.is_empty() {
            let state = self.state();
            stale.retain(|branch| {
                let path = open.directory.path().join(branch);
                !bytes(branch).is_some_and(|bytes| state.store.wrote_these(&path, &bytes))
            });
        }
        stale
    }
}
