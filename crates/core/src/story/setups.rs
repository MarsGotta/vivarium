//! Setups and payoffs: what the story plants and what it pays back, from where the roots that carry
//! a promise (a thread, an object, a threat) are named in the scenes.
//!
//! A root that tracks return is planted where it is first named and paid where the author says it is
//! closed. Two things are worth saying, and both are about one scene standing alone:
//!
//! - a root the author closed and that the work names in a single scene only was paid off in a scene
//!   with no earlier planting;
//! - a root still open and named in a single scene only, with parts told after it, was planted and
//!   never came back.
//!
//! Everything here is plain functions over values.

use std::collections::BTreeSet;

/// Where the author says a tracked root stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Standing {
    /// Still to be paid.
    Open,
    /// Paid or closed.
    Paid,
    /// Given up: nothing is owed.
    Abandoned,
}

/// A scene of the work, by the part's position in the telling and the scene's place in the part.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct SetupSpot {
    /// The part's position among the parts, from 0.
    pub part: usize,
    /// The scene's place in its part, from 0.
    pub scene: usize,
}

/// What is wrong with a setup or a payoff.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SetupGap {
    /// Closed, and named in this scene only: nothing planted it before.
    PaidWithoutSetup,
    /// Open, and named in this scene only, with parts told after it: it never came back.
    PlantedNotPaid,
}

/// A finding about one root and the scene it stands in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SetupFinding {
    /// The position of the root in the list given.
    pub root: usize,
    /// What is wrong.
    pub gap: SetupGap,
    /// The scene that holds the only mention.
    pub at: SetupSpot,
}

/// The findings over tracked roots, each with where the work names it and where it stands. `parts` is
/// how many parts the work has, in the order they are told.
#[must_use]
pub fn setup_findings(tracked: &[(Standing, Vec<SetupSpot>)], parts: usize) -> Vec<SetupFinding> {
    let mut found = Vec::new();
    for (root, (standing, spots)) in tracked.iter().enumerate() {
        let scenes: BTreeSet<SetupSpot> = spots.iter().copied().collect();
        let mut only = scenes.iter();
        let (Some(&at), None) = (only.next(), only.next()) else {
            continue;
        };
        let gap = match standing {
            Standing::Paid => SetupGap::PaidWithoutSetup,
            Standing::Open if at.part + 1 < parts => SetupGap::PlantedNotPaid,
            Standing::Open | Standing::Abandoned => continue,
        };
        found.push(SetupFinding { root, gap, at });
    }
    found.sort_by_key(|finding| (finding.at, finding.root));
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    const fn spot(part: usize, scene: usize) -> SetupSpot {
        SetupSpot { part, scene }
    }

    #[test]
    fn a_closed_root_named_in_one_scene_was_paid_without_a_setup() {
        let tracked = [(Standing::Paid, vec![spot(2, 1), spot(2, 1)])];
        assert_eq!(
            setup_findings(&tracked, 4),
            [SetupFinding {
                root: 0,
                gap: SetupGap::PaidWithoutSetup,
                at: spot(2, 1)
            }]
        );
    }

    #[test]
    fn a_closed_root_named_in_two_scenes_was_planted_before() {
        let tracked = [(Standing::Paid, vec![spot(0, 0), spot(2, 1)])];
        assert!(setup_findings(&tracked, 4).is_empty());
    }

    #[test]
    fn two_scenes_of_one_part_are_two_scenes() {
        let tracked = [(Standing::Paid, vec![spot(1, 0), spot(1, 2)])];
        assert!(setup_findings(&tracked, 4).is_empty());
    }

    #[test]
    fn an_open_root_named_once_with_parts_after_it_was_planted_and_not_paid() {
        let tracked = [(Standing::Open, vec![spot(1, 0)])];
        assert_eq!(
            setup_findings(&tracked, 3),
            [SetupFinding {
                root: 0,
                gap: SetupGap::PlantedNotPaid,
                at: spot(1, 0)
            }]
        );
    }

    #[test]
    fn an_open_root_in_the_last_part_still_has_time() {
        let tracked = [(Standing::Open, vec![spot(2, 0)])];
        assert!(setup_findings(&tracked, 3).is_empty());
    }

    #[test]
    fn a_root_given_up_or_never_named_owes_nothing() {
        let tracked = [
            (Standing::Abandoned, vec![spot(0, 0)]),
            (Standing::Open, Vec::new()),
            (Standing::Paid, Vec::new()),
        ];
        assert!(setup_findings(&tracked, 5).is_empty());
    }

    #[test]
    fn findings_come_in_the_order_of_the_telling() {
        let tracked = [
            (Standing::Paid, vec![spot(3, 0)]),
            (Standing::Open, vec![spot(0, 1)]),
        ];
        let order: Vec<usize> = setup_findings(&tracked, 5).iter().map(|f| f.root).collect();
        assert_eq!(order, [1, 0]);
    }
}
