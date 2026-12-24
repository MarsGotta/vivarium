//! Walking the links of a work: who is within reach of a root, and the shortest way between two. A
//! link is walked either way, since «Nora guards the letters» also says something of the letters.

use std::collections::{BTreeMap, VecDeque};

/// One step of a path: which link, and whether it is walked from where it starts to where it goes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Step {
    pub link: usize,
    pub forward: bool,
}

type Neighbours<'a> = BTreeMap<&'a str, Vec<(&'a str, Step)>>;

fn neighbours<'a>(links: &[(&'a str, &'a str)]) -> Neighbours<'a> {
    let mut found: Neighbours<'a> = BTreeMap::new();
    for (link, (from, to)) in links.iter().enumerate() {
        let forward = Step {
            link,
            forward: true,
        };
        let back = Step {
            link,
            forward: false,
        };
        found.entry(from).or_default().push((to, forward));
        found.entry(to).or_default().push((from, back));
    }
    found
}

/// Each node reached, and the step that first reached it.
struct Reached<'a> {
    order: Vec<(&'a str, usize)>,
    came: BTreeMap<&'a str, (&'a str, Step)>,
}

/// How each node within `depth` links of `start` was first reached, nearest first.
fn reach<'a>(near: &Neighbours<'a>, start: &'a str, depth: usize) -> Reached<'a> {
    let mut order = vec![(start, 0)];
    let mut came = BTreeMap::new();
    let mut waiting = VecDeque::from([(start, 0)]);
    while let Some((node, far)) = waiting.pop_front() {
        if far == depth {
            continue;
        }
        for (next, step) in near.get(node).into_iter().flatten() {
            if *next != start && !came.contains_key(next) {
                came.insert(*next, (node, *step));
                order.push((*next, far + 1));
                waiting.push_back((*next, far + 1));
            }
        }
    }
    Reached { order, came }
}

/// The nodes within `depth` links of `start`, each with how many links away, nearest first.
#[must_use]
pub fn within<'a>(
    links: &[(&'a str, &'a str)],
    start: &'a str,
    depth: usize,
) -> Vec<(&'a str, usize)> {
    reach(&neighbours(links), start, depth).order
}

/// The fewest links from `from` to `to`, walked either way; none when nothing joins them.
#[must_use]
pub fn shortest_path<'a>(
    links: &[(&'a str, &'a str)],
    from: &'a str,
    to: &'a str,
) -> Option<Vec<Step>> {
    let came = reach(&neighbours(links), from, usize::MAX).came;
    let mut steps = Vec::new();
    let mut node = to;
    while node != from {
        let (before, step) = came.get(node)?;
        steps.push(*step);
        node = before;
    }
    steps.reverse();
    Some(steps)
}

#[cfg(test)]
mod tests {
    use super::*;

    const LINKS: [(&str, &str); 5] = [
        ("nora", "cartas"),
        ("faro", "cartas"),
        ("faro", "iris"),
        ("nora", "theo"),
        ("lena", "muelle"),
    ];

    #[test]
    fn the_shortest_way_walks_links_in_either_direction_and_says_which() {
        let path = shortest_path(&LINKS, "nora", "iris");
        let steps: Vec<_> = path
            .iter()
            .flatten()
            .map(|step| (step.link, step.forward))
            .collect();
        assert_eq!(steps, [(0, true), (1, false), (2, true)]);
    }

    #[test]
    fn there_is_no_way_between_what_nothing_joins() {
        assert_eq!(shortest_path(&LINKS, "nora", "muelle"), None);
        assert_eq!(shortest_path(&LINKS, "nora", "nadie"), None);
        assert_eq!(shortest_path(&LINKS, "nora", "nora"), Some(Vec::new()));
    }

    #[test]
    fn the_shorter_of_two_ways_wins() {
        let links = [("a", "b"), ("b", "c"), ("c", "d"), ("d", "a")];
        let path = shortest_path(&links, "a", "d");
        assert_eq!(path.map(|steps| steps.len()), Some(1));
    }

    #[test]
    fn reach_stops_at_the_depth_asked_for() {
        assert_eq!(
            within(&LINKS, "nora", 1),
            [("nora", 0), ("cartas", 1), ("theo", 1)]
        );
        assert_eq!(
            within(&LINKS, "nora", 2),
            [("nora", 0), ("cartas", 1), ("theo", 1), ("faro", 2)]
        );
    }
}
