//! What the author decided about the plot, and where the replaced version is still told. Nothing
//! here asks a model; the proposals that change those places live in `propagation`.

use crate::base::error::EngineError;
use crate::engine::Engine;
use crate::kit;
use crate::notebook::decisions::{self, DecisionReport, Recorded, RetiredFinding, RetiredPlace};
use crate::store::Directory;
use crate::tree;

impl Engine {
    /// The decisions the author recorded, with the phrases that told what each one replaced: what the tests read after a change.
    #[cfg(test)]
    pub(crate) fn plot_decisions(
        &self,
        work_id: &str,
    ) -> Result<Vec<decisions::PlotDecision>, EngineError> {
        let work = Directory::open(&self.work(work_id)?)?;
        Ok(kit::decisions(self.kit_for(work.path()))
            .map(|config| decisions::plot_decisions(&work, &config))
            .unwrap_or_default())
    }

    /// One decision and every place of the work that still tells what it replaced, with the quote.
    ///
    /// # Errors
    /// When the work or the decision is not there.
    pub fn decision_report(
        &self,
        work_id: &str,
        decision_id: &str,
    ) -> Result<DecisionReport, EngineError> {
        let work = Directory::open(&self.work(work_id)?)?;
        let kit = &self.work_kit(work.path());
        kit::decisions(kit)
            .and_then(|config| decisions::report(&work, kit, &config, decision_id))
            .ok_or_else(|| EngineError::NotFound(decision_id.to_owned()))
    }

    /// The sentences of a branch, as saved, that tell a version some decision replaced.
    ///
    /// # Errors
    /// When the work or the branch is not there.
    pub fn branch_retired(
        &self,
        work_id: &str,
        branch_id: &str,
    ) -> Result<Vec<RetiredFinding>, EngineError> {
        let work = Directory::open(&self.work(work_id)?)?;
        if tree::resolve(work.path(), branch_id).is_none() {
            return Err(EngineError::NotFound(branch_id.to_owned()));
        }
        Ok(kit::decisions(self.kit_for(work.path()))
            .map(|config| decisions::findings_in(&work, &config, branch_id))
            .unwrap_or_default())
    }

    /// Every text of the work the team reads that still tells a version a decision replaced, by
    /// document, with each sentence. Nothing asks a model and nothing is written.
    ///
    /// # Errors
    /// When the work is not there.
    pub fn retired_everywhere(&self, work_id: &str) -> Result<Vec<RetiredPlace>, EngineError> {
        let work = Directory::open(&self.work(work_id)?)?;
        let kit = &self.work_kit(work.path());
        Ok(kit::decisions(kit)
            .map(|config| decisions::everywhere(&work, kit, &Recorded::read(&work, &config)))
            .unwrap_or_default())
    }
}
