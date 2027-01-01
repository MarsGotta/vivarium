//! Setting the planned delivery date of the open branch: the front-matter entry goes to disk
//! through the store, alone, and only over the bytes that were read.

use vivarium_core::is_iso_date;

use crate::base::error::EngineError;
use crate::publishing::payload::PlannedReceipt;
use crate::publishing::publication;
use crate::store::Store;
use crate::writing::open_part::Open;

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
    open.change_front(store, base, |source| publication::plan(source, planned))?;
    Ok(PlannedReceipt {
        revision: open.hash().to_owned(),
        planned: planned.map(str::to_owned),
    })
}
