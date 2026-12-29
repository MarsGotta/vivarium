//! «Vistas» in one call: which views the open work has, and what it remembers of them on this device.

use std::path::Path;

use super::{Engine, lock};
use crate::error::EngineError;
use crate::settings::{self, ViewsMemory};
use crate::store::Directory;
use crate::views::{self, ViewKind, ViewNews, WorkViews};

impl Engine {
    /// The views that have something to show in a work, cheap enough to ask whenever its tree or its roots change.
    ///
    /// # Errors
    /// When the work is not there or the space's settings cannot be read or written.
    pub fn work_views(&self, work_id: &str) -> Result<WorkViews, EngineError> {
        let path = self.work(work_id)?;
        let work = Directory::open(&path)?;
        let kit = self.work_kit(&path);
        let mut found = views::read(&work, &kit);
        // Old notes about who knows what are read in Descubrimientos: they are something to show too.
        found.knowers = found.knowers || self.keeps_knowledge_notes(&work);
        let shown = found.shown();
        let memory = looked(self.remembered(&path, work_id)?, &shown);
        lock(&self.views_seen).insert(path.clone(), memory.clone());
        let news = news(&memory, &shown).map(|view| ViewNews {
            view,
            dated: (view == ViewKind::Chronology)
                .then(|| found.dated.clone())
                .flatten(),
        });
        let (material_name, material_count) = views::material_words(&work, &kit, found.material);
        Ok(WorkViews {
            shown,
            material_name,
            material_count,
            dated_roots: found.counts.0,
            knowing_roots: found.counts.1,
            open: memory.open,
            route: memory.route,
            news,
        })
    }

    /// Keeps whether «Vistas» stands open in a work, and that she was told of the view that appeared.
    ///
    /// # Errors
    /// When the work is not there or the space's settings cannot be read or written.
    pub fn remember_views(
        &self,
        work_id: &str,
        open: Option<bool>,
        told: bool,
    ) -> Result<(), EngineError> {
        let path = self.work(work_id)?;
        let mut memory = self.remembered(&path, work_id)?.unwrap_or_default();
        memory.open = open.unwrap_or(memory.open);
        if told {
            memory.told = true;
            memory.seen.clear();
        }
        self.keep_views(path, work_id, memory)
    }

    /// Keeps whether Descubrimientos was last looked at as «Recorrido» in a work.
    ///
    /// # Errors
    /// When the work is not there or the space's settings cannot be read or written.
    pub fn remember_route(&self, work_id: &str, route: bool) -> Result<(), EngineError> {
        let path = self.work(work_id)?;
        let mut memory = self.remembered(&path, work_id)?.unwrap_or_default();
        memory.route = route;
        self.keep_views(path, work_id, memory)
    }

    fn keep_views(
        &self,
        path: std::path::PathBuf,
        work_id: &str,
        memory: ViewsMemory,
    ) -> Result<(), EngineError> {
        let mut state = lock(&self.state);
        let root = state.root()?.to_path_buf();
        settings::keep_views_memory(&root, &mut state.store, work_id, &memory)?;
        lock(&self.views_seen).insert(path, memory);
        Ok(())
    }

    /// What this run has seen of a work's views, or else what the space kept.
    fn remembered(&self, path: &Path, work_id: &str) -> Result<Option<ViewsMemory>, EngineError> {
        if let Some(memory) = lock(&self.views_seen).get(path) {
            return Ok(Some(memory.clone()));
        }
        let root = lock(&self.state).root()?.to_path_buf();
        settings::views_memory(&root, work_id)
    }

    fn keeps_knowledge_notes(&self, work: &Directory) -> bool {
        let kind = crate::kit::decisions(self.kit_for(work.path()))
            .and_then(|config| config.kinds().into_iter().find(|kind| kind.in_roots));
        kind.is_some_and(|kind| {
            self.read_notebook(work, Some(&kind.id))
                .sections
                .iter()
                .any(|section| !section.entries.is_empty())
        })
    }
}

/// What is remembered after looking: until she has been told of a view, the ones the work has already had. The first look
/// takes what is there as known, and a view that is new stays out of `seen` until it is told.
fn looked(before: Option<ViewsMemory>, shown: &[ViewKind]) -> ViewsMemory {
    let Some(mut memory) = before else {
        return ViewsMemory {
            open: false,
            told: false,
            seen: shown.to_vec(),
            route: false,
        };
    };
    if !memory.told && news(&memory, shown).is_none() {
        memory.seen = shown.to_vec();
    }
    memory
}

fn news(memory: &ViewsMemory, shown: &[ViewKind]) -> Option<ViewKind> {
    (!memory.told)
        .then(|| {
            shown
                .iter()
                .find(|view| !memory.seen.contains(view))
                .copied()
        })
        .flatten()
}
