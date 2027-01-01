//! The consistency and craft measurements of the open work, and what of them the author set aside.

use std::sync::Arc;

use crate::base::error::EngineError;
use crate::engine::Engine;
use crate::kit::templates::root_types_of;
use crate::roots::{self, RootNames};
use crate::store::Directory;
use crate::story::api::work_index::Work;
use crate::story::index::{Mentions, MetricsDraft, WorkMetrics};
use crate::story::metrics_aside::{self, AsideChange};
use crate::text::blocks;

impl Engine {
    /// Reads the open work's consistency and craft measurements.
    ///
    /// # Errors
    /// If the work or its root data cannot be read.
    pub fn work_metrics(
        &self,
        work_id: &str,
        draft: Option<MetricsDraft>,
    ) -> Result<WorkMetrics, EngineError> {
        let open = self.index_work(work_id)?;
        let draft = draft.and_then(|draft| self.compose_metrics_draft(work_id, draft));
        // What she is still writing is not in a file: that count is hers alone and is not kept.
        if draft.is_some() {
            return self.read_metrics(&open, draft.as_ref());
        }
        let sources = || self.work_sources(&open, Vec::new());
        open.kept
            .metrics
            .get(sources, || self.read_metrics(&open, None))
    }

    fn read_metrics(
        &self,
        open: &Work,
        draft: Option<&(String, String, vivarium_core::Document)>,
    ) -> Result<WorkMetrics, EngineError> {
        let (space, work) = (self.root()?, open.directory.path());
        let catalogue = roots::catalogue(work, &root_types_of(work))?;
        let names = Arc::new(RootNames::new(catalogue.clone()));
        let index = Mentions::read_at(open.directory.clone(), names)?;
        let overlay = draft.map(|(id, base, document)| (id.as_str(), base.as_str(), document));
        let tracked = self.crutch_words(None)?;
        let kit = self.work_kit(work);
        Ok(index.metrics(&space, &kit, catalogue, overlay, &tracked))
    }

    /// Sets aside something of Métricas, or takes it back, in the work's own file.
    ///
    /// # Errors
    /// If the work is not there or the file cannot be written.
    pub fn set_metrics_aside(&self, work_id: &str, change: AsideChange) -> Result<(), EngineError> {
        let mut state = self.state();
        let directory = Directory::open(&state.work(work_id)?)?;
        metrics_aside::change(&mut state.store, &directory, change)
    }

    fn compose_metrics_draft(
        &self,
        work_id: &str,
        draft: MetricsDraft,
    ) -> Option<(String, String, vivarium_core::Document)> {
        let document = {
            let state = self.state();
            let open = state.opened(work_id, &draft.branch_id).ok();
            let open = open.filter(|open| open.hash() == draft.base)?;
            open.document().clone()
        };
        let edits = draft
            .edits
            .into_iter()
            .map(blocks::edit)
            .collect::<Vec<_>>();
        let composed = document.compose(&edits).ok()?;
        Some((draft.branch_id, draft.base, composed))
    }
}
