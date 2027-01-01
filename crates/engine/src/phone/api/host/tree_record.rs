//! What she decided in the conversation that started a tree on a phone, written in the decision log of the Mac's copy of
//! the tree, where Claude and Codex read it.

use crate::base::error::EngineError;
use crate::engine::Engine;
use crate::kit;
use crate::library::new_tree::decision_lines;
use crate::phone::ai::{guard, refusal, remember, seen};
use crate::phone::host::ai::{AiContext, AiReply};
use crate::phone::records::TreeRecord;
use crate::store::Moment;

/// The most roots one record carries.
const MAX_ROOTS: usize = 2_000;
/// The longest date a record may give its lines.
const MAX_DATE: usize = 64;

/// Whether the date is a clock's text, as the engine gives one.
fn clock_text(date: &str) -> bool {
    !date.is_empty()
        && date.len() <= MAX_DATE
        && date
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | ':' | '.' | '+'))
}

impl Engine {
    /// Writes what she decided in the conversation of a tree she created on the phone in the work's decision log, as the Mac's own
    /// `create_tree` writes it, once for each of the phone's ids, and records a version that holds it.
    pub(crate) fn phone_record_tree(
        &self,
        context: &AiContext<'_>,
        id: &str,
        record: &TreeRecord,
    ) -> AiReply {
        let _starting = guard(&self.phone_ai.starting);
        if seen(context.folder, id).is_some() {
            return AiReply::Recorded { repeated: true };
        }
        match self.write_tree_record(record) {
            Ok(wrote) => {
                remember(context.folder, id, &record.work_id);
                if wrote {
                    self.version(Moment::Now);
                }
                AiReply::Recorded { repeated: !wrote }
            }
            Err(error) => refusal(&error),
        }
    }

    /// Appends the record's lines to the work's decision log through the store, checked against the kit the work names on the Mac;
    /// says whether it wrote them (the log may hold them already).
    fn write_tree_record(&self, record: &TreeRecord) -> Result<bool, EngineError> {
        if record.roots.len() > MAX_ROOTS || !clock_text(&record.date) {
            return Err(EngineError::Invalid(
                "not the decisions of a tree".to_owned(),
            ));
        }
        let mut hold = self.hold(&record.work_id)?;
        let (state, work) = hold.parts();
        let kinds = kit::of_work(work.path()).map_or(&[][..], |kit| kit.root_types.as_slice());
        let lines = decision_lines(&record.roots, kinds, &record.date)?;
        Ok(state.store.append_decision_lines(work.path(), &lines)?)
    }
}
