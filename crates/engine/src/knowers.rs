//! The lines of a root's `x-vivarium-known-by`: who, since where, and whether they only suspect it.
//!
//! An entry without `certainty` means they know it. A suspicion is not knowing: every reader of who
//! knows what takes its lines from here and treats [`Knower::suspects`] as not knowing.

use vivarium_core::RootHeader;

/// The key of the list of who knows a thing.
pub(crate) const KNOWN_BY: &str = "x-vivarium-known-by";
/// The optional key of an entry that says how sure they are.
pub(crate) const CERTAINTY: &str = "certainty";
/// The value of [`CERTAINTY`] for someone who only suspects it.
pub(crate) const SUSPECTS: &str = "suspects";
/// The `since` of someone who has known it from the start.
pub(crate) const ALWAYS: &str = "always";

/// The columns of one entry, in the order an entry is written.
pub(crate) fn columns() -> [String; 3] {
    ["who".to_owned(), "since".to_owned(), CERTAINTY.to_owned()]
}

/// One entry, as the file writes it.
pub(crate) struct Knower<'a> {
    pub(crate) who: &'a str,
    /// The path of the branch, or `always`; none when the entry does not say.
    pub(crate) since: Option<&'a str>,
    pub(crate) suspects: bool,
}

/// The entries of the list under `key` that say who.
pub(crate) fn entries<'a>(header: &'a RootHeader<'_>, key: &str) -> Vec<Knower<'a>> {
    header
        .records(key, &columns())
        .into_iter()
        .filter_map(|cells| {
            let [who, since, certainty] = cells.as_slice() else {
                return None;
            };
            Some(Knower {
                who: (*who)?,
                since: *since,
                suspects: certainty.is_some_and(|word| word.trim() == SUSPECTS),
            })
        })
        .collect()
}
