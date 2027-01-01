use std::fs;

use serde::Serialize;
use ts_rs::TS;

use crate::base::error::EngineError;
use crate::engine::Engine;
use crate::language::slips::{enabled_slips, norm_fixed, norm_slip};
use crate::phone::records::PhoneRecord;
use crate::store::{self, Action, Decision};
use crate::story::index::IndexedCraft;
use crate::text::payload::{NormKind, NormSlip};
use crate::writing::comments::CommentPlacement;
use crate::writing::open_part::{CommentsGo, Open};
use crate::writing::part::saved;
use crate::writing::payload::SaveReceipt;

pub(crate) fn saved_norm_report(
    open: &Open,
    disabled: &[NormKind],
    tracked: &[String],
) -> Result<NormReport, EngineError> {
    let source = fs::read_to_string(open.path())?;
    let revision = store::hash(source.as_bytes());
    let document = if revision == open.hash() {
        None
    } else {
        Some(open.document().reread(source))
    };
    let document = document.as_ref().unwrap_or(open.document());
    // Keep the editor's block ids when its document matches the file.
    let slips = enabled_slips(document, disabled);
    Ok(NormReport {
        revision,
        slips: slips.iter().map(norm_slip).collect(),
        craft: IndexedCraft::measure(document, tracked),
        recorded: false,
    })
}

impl Engine {
    /// Checks the saved text of the open branch against the typographic norms, with no model and no
    /// network, and reads its craft. Nothing is written or noted: it is what the panel shows «Al momento»
    /// and what it keeps up with as the author types.
    ///
    /// # Errors
    /// When the branch is not the open one or its saved text cannot be read.
    pub fn norm_now(&self, work_id: &str, branch_id: &str) -> Result<NormReport, EngineError> {
        let (disabled, tracked) = (self.norm_disabled()?, self.crutch_words(None)?);
        let state = self.state();
        saved_norm_report(state.opened(work_id, branch_id)?, &disabled, &tracked)
    }

    /// Checks as `norm_now` does and adds one dated entry to the work's decision log with the count of
    /// slips it found, a clean result included; no AI reading has run.
    ///
    /// # Errors
    /// When the branch is not the open one or its saved text cannot be read.
    pub fn check_norm(&self, work_id: &str, branch_id: &str) -> Result<NormReport, EngineError> {
        let date = self.today();
        let mut report = self.norm_now(work_id, branch_id)?;
        let mut state = self.state();
        let work = state.work(work_id)?;
        // The check matters more than its record, as a copy does. A decision log that cannot take the
        // entry leaves the check as it is: the author still sees the slips, and is told it was not noted.
        report.recorded = store::review::lock(&work).is_ok_and(|_files| {
            state
                .store
                .append_decision(
                    &work,
                    &Decision {
                        date: &date,
                        branch: branch_id,
                        action: Action::Check {
                            norm_warnings: report.slips.len(),
                            consistency: false,
                        },
                    },
                )
                .is_ok()
        });
        drop(state);
        if report.recorded {
            self.keep_record(PhoneRecord::Check {
                path: format!("{work_id}/{branch_id}"),
                date,
                warnings: u32::try_from(report.slips.len()).unwrap_or(u32::MAX),
            });
        }
        Ok(report)
    }

    /// Fixes every norm slip of the open branch in one change, splicing only the slips' bytes, and
    /// only over the bytes the check read. With `only`, some slips of the check as they were given, it fixes
    /// those alone, each found by its block, kind, marked range and replacements; when one is no longer among
    /// the slips (a rule was turned off since) nothing is written. Nothing is written when the file holds anything else.
    ///
    /// # Errors
    /// When the branch is not the open one, or the file changed since the check (nothing is written).
    pub fn fix_norm(
        &self,
        work_id: &str,
        branch_id: &str,
        base: &str,
        placements: Option<Vec<CommentPlacement>>,
        only: Option<&[NormSlip]>,
    ) -> Result<SaveReceipt, EngineError> {
        let disabled = self.norm_disabled()?;
        let mut hold = self.hold(work_id)?;
        let (state, work) = hold.parts();
        let (open, store) = state.editing(work_id, branch_id)?;
        open.stands_at(base)?;
        let document = norm_fixed(open.document(), &disabled, only)?;
        let comments = placements.map_or(CommentsGo::Unasked, CommentsGo::Placed);
        open.write(store, work.path(), document, base, comments)?;
        Ok(saved(open))
    }
}

/// What a norm check found: the bytes it read and the slips in them.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct NormReport {
    /// A token for the bytes the check read, opaque to the UI.
    pub revision: String,
    /// The slips, in the order the blocks hold them.
    pub slips: Vec<NormSlip>,
    /// The craft of the same bytes: rhythm, dialogue and what repeats. Computed from the text alone,
    /// so no index is written.
    pub craft: IndexedCraft,
    /// Whether the check was written to the work's decision log. The check shows either way; when
    /// it was not, the panel says so.
    pub recorded: bool,
}
