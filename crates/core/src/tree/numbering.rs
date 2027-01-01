//! The numbers a type gives its nodes, worked out from where the nodes stand and never read back
//! from a label.

use std::collections::HashMap;

use crate::kit::NumberingMode;

/// What numbering needs to know about one node, listed in reading order.
#[derive(Debug, Clone, Copy)]
pub struct NumberingInput<'a> {
    /// The index, in the same list, of the node that holds this one.
    pub parent: Option<usize>,
    /// The identifier of its type.
    pub kind: &'a str,
    /// What its type's number counts.
    pub mode: NumberingMode,
    /// The number it kept when it was published, which wins over the count.
    pub frozen: Option<u32>,
}

/// The number of each node: the count of its type before it in the whole work (`Work`) or among the
/// siblings that hold it (`Siblings`), starting at one. A type that does not number gives `None`. A
/// frozen number is kept as it is, and the count goes on as if the node had been counted.
#[must_use]
pub fn numbers(nodes: &[NumberingInput<'_>]) -> Vec<Option<u32>> {
    let mut in_work: HashMap<&str, u32> = HashMap::new();
    let mut in_parent: HashMap<(Option<usize>, &str), u32> = HashMap::new();
    nodes
        .iter()
        .map(|node| {
            let count = match node.mode {
                NumberingMode::None => return None,
                NumberingMode::Work => in_work.entry(node.kind).or_insert(0),
                NumberingMode::Siblings => in_parent.entry((node.parent, node.kind)).or_insert(0),
            };
            *count = node.frozen.unwrap_or(*count + 1);
            Some(*count)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(parent: Option<usize>, kind: &str, mode: NumberingMode) -> NumberingInput<'_> {
        NumberingInput {
            parent,
            kind,
            mode,
            frozen: None,
        }
    }

    #[test]
    fn work_numbering_counts_across_containers_and_sibling_numbering_within_one() {
        use crate::kit::NumberingMode::{None, Siblings, Work};
        let nodes = [
            item(Option::None, "episode", Work),
            item(Some(0), "eve", None),
            item(Some(0), "chapter", Work),
            item(Some(2), "part", Siblings),
            item(Some(2), "part", Siblings),
            item(Option::None, "episode", Work),
            item(Some(5), "chapter", Work),
            item(Some(6), "part", Siblings),
        ];
        assert_eq!(
            numbers(&nodes),
            [
                Some(1),
                Option::None,
                Some(1),
                Some(1),
                Some(2),
                Some(2),
                Some(2),
                Some(1)
            ]
        );
    }

    #[test]
    fn an_eve_between_the_parts_does_not_shift_them() {
        use crate::kit::NumberingMode::{None, Siblings};
        let nodes = [
            item(Option::None, "chapter", Siblings),
            item(Some(0), "eve", None),
            item(Some(0), "part", Siblings),
        ];
        assert_eq!(numbers(&nodes)[2], Some(1));
    }

    #[test]
    fn a_frozen_number_stays_and_the_count_goes_on_from_it() {
        let mut nodes = [
            item(Option::None, "chapter", NumberingMode::Work),
            item(Option::None, "chapter", NumberingMode::Work),
        ];
        nodes[0].frozen = Some(7);
        assert_eq!(numbers(&nodes), [Some(7), Some(8)]);
    }
}
