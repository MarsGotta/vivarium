//! Which value holds where (P6, «Desde cuándo»). The order of the branches is all that is needed.

use super::{Labelled, PropertyValue};

/// Something said from a branch on.
pub trait Dated {
    /// The branch it holds from; none means since always.
    fn since(&self) -> Option<&str>;

    /// What it is a value of, when a property says several things at once: one per person, or one
    /// per root.
    fn subject(&self) -> (Option<&str>, Option<&str>) {
        (None, None)
    }
}

impl Dated for PropertyValue {
    fn since(&self) -> Option<&str> {
        self.since.as_deref()
    }

    fn subject(&self) -> (Option<&str>, Option<&str>) {
        (self.who.as_deref(), self.of.as_deref())
    }
}

impl Dated for Labelled {
    fn since(&self) -> Option<&str> {
        self.since.as_deref()
    }
}

/// What holds at a branch, and what held before it.
#[derive(Debug, PartialEq, Eq)]
pub struct Holding<'a, T> {
    /// The value in force.
    pub now: &'a T,
    /// The one it took over from.
    pub before: Option<&'a T>,
}

/// For each subject, the values in order of the branch they hold from.
fn ranked<'a, T: Dated>(
    values: &'a [T],
    rank: impl Fn(&T) -> Option<usize>,
) -> Vec<Holding<'a, T>> {
    let mut found: Vec<(usize, &T)> = values
        .iter()
        .filter_map(|value| Some((rank(value)?, value)))
        .collect();
    // A stable sort: of two values from the same branch, the later of the file wins.
    found.sort_by_key(|(rank, _)| *rank);
    let mut held: Vec<Holding<'a, T>> = Vec::new();
    for (_, value) in found {
        match held
            .iter_mut()
            .find(|one| one.now.subject() == value.subject())
        {
            Some(one) => {
                *one = Holding {
                    now: value,
                    before: Some(one.now),
                }
            }
            None => held.push(Holding {
                now: value,
                before: None,
            }),
        }
    }
    held
}

/// What holds at the branch in position `branch` of the telling. `position` places a `since`; a
/// branch it cannot place (it was deleted) holds nowhere, and Vivarium chooses nothing for it.
#[must_use]
pub fn holding<T: Dated>(
    values: &[T],
    branch: usize,
    position: impl Fn(&str) -> Option<usize>,
) -> Vec<Holding<'_, T>> {
    ranked(values, |value| match value.since() {
        None => Some(0),
        Some(since) => position(since).filter(|at| *at <= branch).map(|at| at + 1),
    })
}

/// [`holding`] with the branches in the order of the telling and the one asked about. A branch that
/// is not in the order gets what holds since always.
#[must_use]
pub fn holding_at<'a, T: Dated>(
    values: &'a [T],
    order: &[&str],
    branch: &str,
    resolve: impl Fn(&str) -> Option<String>,
) -> Vec<Holding<'a, T>> {
    let place = |since: &str| {
        let id = resolve(since)?;
        order.iter().position(|one| *one == id)
    };
    match order.iter().position(|one| *one == branch) {
        Some(at) => holding(values, at, place),
        None => ranked(values, |value| value.since().is_none().then_some(0)),
    }
}

/// What the card shows: the last value of each subject. One whose branch is gone is still the last
/// thing said, so it is shown, for the author to choose.
#[must_use]
pub fn latest<T: Dated>(
    values: &[T],
    position: impl Fn(&str) -> Option<usize>,
) -> Vec<Holding<'_, T>> {
    ranked(values, |value| match value.since() {
        None => Some(0),
        Some(since) => Some(position(since).map_or(usize::MAX, |at| at + 1)),
    })
}
