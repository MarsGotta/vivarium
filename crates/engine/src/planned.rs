//! Setting the planned delivery date of the open branch: the front-matter entry goes to disk
//! through the store, alone, and only over the bytes that were read.

use vivarium_core::{is_iso_date, with_planned};

use crate::engine::Open;
use crate::error::EngineError;
use crate::payload::PlannedReceipt;
use crate::store::{self, Stamp, Store};

/// Sets the planned delivery date of the open branch to `planned`, or clears it when it is `None`.
///
/// # Errors
/// When the date is not a day written as `YYYY-MM-DD`, when the branch is not the open one, when its
/// file changed outside since it was read (nothing is written), when it has no front matter to hold
/// the date, or when the folder does not let the file be written (nothing is written).
pub(crate) fn set(
    store: &mut Store,
    open: &mut Open,
    planned: Option<&str>,
    base: &str,
) -> Result<PlannedReceipt, EngineError> {
    if planned.is_some_and(|date| !is_iso_date(date)) {
        return Err(EngineError::Invalid(
            "the planned date is not a day written as YYYY-MM-DD".to_owned(),
        ));
    }
    if open.hash != base {
        return Err(EngineError::ExternalEditConflict);
    }
    open.read_revision(base)?;
    let receipt = |revision: &str| PlannedReceipt {
        revision: revision.to_owned(),
        planned: planned.map(str::to_owned),
    };
    let marked = with_planned(open.document.source(), planned).ok_or_else(|| {
        EngineError::Invalid("the branch front matter cannot be edited".to_owned())
    })?;
    if marked == open.document.source() {
        return Ok(receipt(&open.hash));
    }
    let document = open.document.resplice(marked);
    let revision = store::hash(document.source().as_bytes());
    open.write_from(store, document.source(), base)?;
    open.document = document.into();
    open.hash.clone_from(&revision);
    open.stamp = Stamp::of(&open.path)?;
    Ok(receipt(&revision))
}
