//! What a root's header says that gives a view of the work something to show (P28, «Las vistas salen solas»): a date of its own,
//! or who knows it.

use saphyr::MarkedYaml;

use super::RootHeader;

const PROPERTIES: &str = "x-vivarium-properties";
const KNOWN_BY: &str = "x-vivarium-known-by";
const UNKNOWN_BY: &str = "x-vivarium-unknown-by";

impl RootHeader<'_> {
    /// Whether the root says who knows it, in its property or in the lists of earlier versions.
    #[must_use]
    pub fn says_who_knows(&self) -> bool {
        self.holds_something("who-knows")
            || [KNOWN_BY, UNKNOWN_BY]
                .iter()
                .any(|key| self.items(key).is_some_and(|items| !items.is_empty()))
    }

    fn holds_something(&self, holds: &str) -> bool {
        self.items(PROPERTIES)
            .unwrap_or_default()
            .iter()
            .filter(|property| word(property, "holds") == Some(holds))
            .filter_map(|property| property.data.as_mapping_get("values"))
            .filter_map(|values| values.data.as_sequence())
            .flatten()
            .any(says_something)
    }
}

fn word<'a>(node: &'a MarkedYaml<'_>, key: &str) -> Option<&'a str> {
    node.data.as_mapping_get(key)?.data.as_str()
}

/// A value says something when it names someone, or its `value` is not blank.
fn says_something(item: &MarkedYaml<'_>) -> bool {
    ["who", "value"].iter().any(|key| {
        item.data.as_mapping_get(key).is_some_and(|node| {
            node.data.as_str().map_or_else(
                || node.data.as_integer().is_some(),
                |text| !text.trim().is_empty(),
            )
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn header(front: &str) -> Option<RootHeader<'_>> {
        RootHeader::read(front)
    }

    #[test]
    fn e167_who_knows_is_read_from_the_property_and_from_the_earlier_lists() {
        for said in [
            "---\ntype: Root\nx-vivarium-properties:\n  - { name: Quién lo sabe, holds: who-knows, values: [{ who: reader, value: knows }] }\n---\n",
            "---\ntype: Secret\nx-vivarium-known-by:\n  - { who: /roots/nora.md, since: always }\n---\n",
            "---\ntype: Secret\nx-vivarium-unknown-by:\n  - /roots/nora.md\n---\n",
        ] {
            assert!(
                header(said).is_some_and(|found| found.says_who_knows()),
                "{said}"
            );
        }
        let empty = "---\ntype: Secret\nx-vivarium-known-by: []\n---\n";
        assert!(header(empty).is_some_and(|found| !found.says_who_knows()));
    }
}
