use std::ops::Range;

use saphyr::{MarkedYaml, Scalar, YamlData};

use super::{RootHeader, read_mapping};
use crate::front::frontmatter::quote;

impl RootHeader<'_> {
    /// Reads the declared columns of each list item in source order. A scalar list has one cell.
    #[must_use]
    pub fn records(&self, key: &str, columns: &[String]) -> Vec<Vec<Option<&str>>> {
        self.items(key)
            .unwrap_or_default()
            .iter()
            .map(|item| {
                if columns.is_empty() {
                    vec![item.data.as_str()]
                } else {
                    columns
                        .iter()
                        .map(|column| item.data.as_mapping_get(column)?.data.as_str())
                        .collect()
                }
            })
            .collect()
    }

    /// Whether this field holds an editable list or can be inserted as one.
    #[must_use]
    pub fn can_append(&self, key: &str) -> bool {
        self.node(key).map_or_else(
            || self.insertion("").is_some(),
            |node| self.items(key).is_some() && self.range(node).is_some(),
        )
    }

    /// Whether the named cell can be edited without replacing any other data.
    #[must_use]
    pub fn can_edit_cell(&self, key: &str, row: usize, column: Option<&str>) -> bool {
        let Some(item) = self.items(key).and_then(|items| items.get(row)) else {
            return false;
        };
        column.map_or_else(
            || self.can_replace_text(item),
            |column| match item.data.as_mapping_get(column) {
                Some(node) => self.can_replace_text(node),
                None => self.insert_column(item, column, "").is_some(),
            },
        )
    }

    /// Updates the selected cells of one list item, or appends an item at the end of the sequence.
    #[must_use]
    pub fn with_record(
        &self,
        key: &str,
        row: usize,
        columns: &[String],
        values: &[Option<String>],
    ) -> Option<String> {
        self.record_at(key, row, columns, values, false)
    }

    /// Like [`Self::with_record`], but a new item of a block list is written as a block mapping, one
    /// line for each column, the way a file that keeps its records in block form already has them.
    #[must_use]
    pub fn with_block_record(
        &self,
        key: &str,
        row: usize,
        columns: &[String],
        values: &[Option<String>],
    ) -> Option<String> {
        self.record_at(key, row, columns, values, true)
    }

    fn record_at(
        &self,
        key: &str,
        row: usize,
        columns: &[String],
        values: &[Option<String>],
        block_form: bool,
    ) -> Option<String> {
        if values.len() != columns.len().max(1) {
            return None;
        }
        let items = self.items(key).unwrap_or_default();
        if row == items.len() {
            return self.append_record(key, columns, values, (items, block_form));
        }
        let mut next = self.unchanged();
        for (index, value) in values.iter().enumerate() {
            if let Some(value) = value {
                let column = columns.get(index).map(String::as_str);
                let updated = RootHeader::read(&next)?.with_cell(key, row, column, value)?;
                next = updated;
            }
        }
        Some(next)
    }

    /// Takes one item out of a list field, keeping every other byte. A block list that loses its last
    /// item loses its key too; a flow list is left empty. `None` when the item cannot be told apart
    /// safely from what is around it.
    #[must_use]
    pub fn without_record(&self, key: &str, row: usize) -> Option<String> {
        let items = self.items(key)?;
        let cut = self.record_cut(key, items, row)?;
        let mut yaml = self.yaml.to_owned();
        yaml.replace_range(cut, "");
        let wanted = items.len() - 1;
        self.check(key, &yaml, |header| {
            header.items(key).map_or(0, <[_]>::len) == wanted
        })
    }

    /// The bytes that hold one item of a list, with the line or the comma that goes with it.
    fn record_cut(&self, key: &str, items: &[MarkedYaml<'_>], row: usize) -> Option<Range<usize>> {
        let item = items.get(row)?;
        let span = self.range(item)?;
        let list = self.range(self.node(key)?)?;
        if self.yaml[list.start..].starts_with('[') {
            Some(self.flow_cut(&self.flow_item(item, span)?))
        } else if items.len() == 1 {
            self.whole_key_cut(key, item)
        } else {
            self.item_line_cut(item, &span)
        }
    }

    /// Where a flow item stands, closing brace included: its own span can run past it.
    fn flow_item(&self, item: &MarkedYaml<'_>, span: Range<usize>) -> Option<Range<usize>> {
        if !self.yaml[span.start..].starts_with('{') {
            return Some(span);
        }
        let last = self.content_end(item)?;
        let close = last + self.yaml[last..].find('}')? + 1;
        Some(span.start..close)
    }

    fn flow_cut(&self, span: &Range<usize>) -> Range<usize> {
        let after = self.yaml[span.end..].trim_start();
        if let Some(rest) = after.strip_prefix(',') {
            return span.start..self.yaml.len() - rest.trim_start().len();
        }
        let before = self.yaml[..span.start].trim_end();
        before
            .strip_suffix(',')
            .map_or(span.clone(), |kept| kept.len()..span.end)
    }

    fn item_line_cut(&self, item: &MarkedYaml<'_>, span: &Range<usize>) -> Option<Range<usize>> {
        let line = self.line_start(span.start);
        (self.yaml[line..span.start].trim() == "-").then_some(())?;
        Some(line..self.line_end(self.content_end(item)?))
    }

    fn whole_key_cut(&self, key: &str, item: &MarkedYaml<'_>) -> Option<Range<usize>> {
        let (name, _) = self
            .mapping
            .data
            .as_mapping()?
            .iter()
            .find(|(name, _)| name.data.as_str() == Some(key))?;
        let start = self.line_start(self.range(name)?.start);
        Some(start..self.line_end(self.content_end(item)?))
    }

    /// Where the last scalar inside a node ends: a block mapping's own span runs on to the next item.
    fn content_end(&self, node: &MarkedYaml<'_>) -> Option<usize> {
        match &node.data {
            YamlData::Mapping(fields) => fields
                .values()
                .map(|value| self.content_end(value))
                .max()
                .flatten(),
            YamlData::Sequence(items) => items
                .iter()
                .map(|value| self.content_end(value))
                .max()
                .flatten(),
            _ => self.range(node).map(|span| span.end),
        }
    }

    fn line_end(&self, at: usize) -> usize {
        if self.yaml[..at].ends_with('\n') {
            return at;
        }
        self.yaml[at..]
            .find('\n')
            .map_or(self.yaml.len(), |end| at + end + 1)
    }

    pub(super) fn items(&self, key: &str) -> Option<&[MarkedYaml<'_>]> {
        self.node(key)?.data.as_sequence().map(Vec::as_slice)
    }

    fn append_record(
        &self,
        key: &str,
        columns: &[String],
        values: &[Option<String>],
        (items, block_form): (&[MarkedYaml<'_>], bool),
    ) -> Option<String> {
        let (item, rows) = if columns.is_empty() {
            (quote(values.first()?.as_deref()?), None)
        } else {
            let cells = columns
                .iter()
                .zip(values)
                .filter_map(|(column, value)| Some((column, quote(value.as_deref()?))))
                .collect::<Vec<_>>();
            if cells.is_empty() {
                return None;
            }
            let flow = cells
                .iter()
                .map(|(column, value)| format!("{}: {value}", quote(column)))
                .collect::<Vec<_>>();
            let block = cells
                .iter()
                .map(|(column, value)| format!("{column}: {value}"))
                .collect::<Vec<_>>();
            (
                format!("{{{}}}", flow.join(", ")),
                block_form.then_some(block),
            )
        };
        let expected = read_mapping(&item)?;
        self.append_item(key, (&item, rows.as_deref()), |header| {
            header.items(key).and_then(<[_]>::split_last) == Some((&expected, items))
        })
    }

    fn with_cell(
        &self,
        key: &str,
        row: usize,
        column: Option<&str>,
        value: &str,
    ) -> Option<String> {
        let items = self.items(key)?;
        let original = items.get(row)?;
        let mut edited = original.clone();
        let replacement = YamlData::Value(Scalar::String(value.to_owned().into())).into();
        let yaml = if let Some(column) = column {
            let fields = edited.data.as_mapping_mut()?;
            let key = MarkedYaml::value_from_str(column);
            if let Some(cell) = fields.get_mut(&key) {
                *cell = replacement;
            } else {
                fields.insert(key, replacement);
            }
            self.change_column(original, column, value)?
        } else {
            if original.data.as_str() == Some(value) {
                return Some(self.unchanged());
            }
            edited = replacement;
            self.replace_text(original, value)?
        };
        let mut expected = items.to_vec();
        expected[row] = edited;
        self.check(key, &yaml, |header| header.items(key) == Some(&expected))
    }

    fn change_column(&self, item: &MarkedYaml<'_>, column: &str, value: &str) -> Option<String> {
        match item.data.as_mapping_get(column) {
            Some(node) if node.data.as_str() == Some(value) => Some(self.yaml.to_owned()),
            Some(node) => self.replace_text(node, value),
            None => self.insert_column(item, column, value),
        }
    }

    fn insert_column(&self, item: &MarkedYaml<'_>, column: &str, value: &str) -> Option<String> {
        let fields = item.data.as_mapping()?;
        let span = self.range(item)?;
        let pair = format!("{}: {}", quote(column), quote(value));
        if self.yaml[span.start..].starts_with('{') {
            let at = span.start + 1;
            let separator = if fields.is_empty() { "" } else { ", " };
            let addition = format!("{pair}{separator}");
            return Some(self.splice(at..at, &addition));
        }
        let at = self.line_start(span.end);
        let first = self.range(fields.keys().next()?)?.start;
        let indent = first - self.line_start(first);
        Some(self.splice(
            at..at,
            &format!("{}{pair}{}", " ".repeat(indent), self.eol()),
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn changing_one_cell_keeps_the_other_cells_and_comments() {
        let front = "---\r\ntype: Concept\r\npeople:\r\n  - who: 'Inés' # note\r\n    since: yesterday\r\n    extra: [1, true]\r\n  - who: Nora\r\nnext: keep\r\n---\r\n";
        let columns = ["who".to_owned(), "since".to_owned()];
        let change = |row, values: &[Option<String>]| {
            RootHeader::read(front)
                .and_then(|header| header.with_record("people", row, &columns, values))
        };
        assert_eq!(
            change(0, &[None, Some("today".into())]),
            Some(front.replace("yesterday", "\"today\""))
        );
        assert_eq!(
            change(1, &[None, Some("today".into())]),
            Some(front.replace("next:", "    \"since\": \"today\"\r\nnext:"))
        );
    }

    #[test]
    fn a_new_item_is_appended_to_empty_and_populated_lists() {
        let front = "---\ntype: Concept\npeople: []\n---\n";
        let columns = ["who".to_owned(), "since".to_owned()];
        let change = |front, row, name: &str| {
            RootHeader::read(front).and_then(|header| {
                header.with_record("people", row, &columns, &[Some(name.to_owned()), None])
            })
        };
        let first = front.replace("[]", "[{\"who\": \"Inés\"}]");
        assert_eq!(change(front, 0, "Inés").as_deref(), Some(first.as_str()));
        assert_eq!(
            change(&first, 1, "Nora"),
            Some(first.replace(']', ", {\"who\": \"Nora\"}]"))
        );
    }

    fn cut(front: &str, key: &str, row: usize) -> Option<String> {
        RootHeader::read(front).and_then(|header| header.without_record(key, row))
    }

    const BLOCK: &str = "---\ntype: Place\n# keep\nx-vivarium-links:\n  - to: \"/a.md\"\n    label: \"uno\"\n  - to: \"/b.md\" # note\n    label: \"dos\"\nnext: keep\n---\n";

    #[test]
    fn an_item_leaves_a_block_list_and_every_other_byte_stays() {
        assert_eq!(
            cut(BLOCK, "x-vivarium-links", 0).as_deref(),
            Some(
                "---\ntype: Place\n# keep\nx-vivarium-links:\n  - to: \"/b.md\" # note\n    label: \"dos\"\nnext: keep\n---\n"
            )
        );
        assert_eq!(
            cut(BLOCK, "x-vivarium-links", 1).as_deref(),
            Some(
                "---\ntype: Place\n# keep\nx-vivarium-links:\n  - to: \"/a.md\"\n    label: \"uno\"\nnext: keep\n---\n"
            )
        );
    }

    #[test]
    fn the_last_item_of_a_block_list_takes_its_key_with_it() {
        let one = "---\ntype: Place\nx-vivarium-links:\n  - to: \"/a.md\"\n    label: \"uno\"\nnext: keep\n---\n";
        assert_eq!(
            cut(one, "x-vivarium-links", 0).as_deref(),
            Some("---\ntype: Place\nnext: keep\n---\n")
        );
        let last =
            "---\ntype: Place\nx-vivarium-links:\n  - to: \"/a.md\"\n    label: \"uno\"\n---\n";
        assert_eq!(
            cut(last, "x-vivarium-links", 0).as_deref(),
            Some("---\ntype: Place\n---\n")
        );
    }

    #[test]
    fn an_item_leaves_a_flow_list_of_strings() {
        let flow =
            "---\ntype: Place\nx-vivarium-hidden-links: [\"/a.md\", \"/b.md\"]\nnext: keep\n---\n";
        let key = "x-vivarium-hidden-links";
        assert_eq!(
            cut(flow, key, 0).as_deref(),
            Some("---\ntype: Place\nx-vivarium-hidden-links: [\"/b.md\"]\nnext: keep\n---\n")
        );
        assert_eq!(
            cut(flow, key, 1).as_deref(),
            Some("---\ntype: Place\nx-vivarium-hidden-links: [\"/a.md\"]\nnext: keep\n---\n")
        );
    }

    #[test]
    fn a_new_link_is_appended_to_a_block_list() {
        let columns = ["to".to_owned(), "label".to_owned()];
        let cells = [Some("/c.md".to_owned()), Some("tres".to_owned())];
        let appended = RootHeader::read(BLOCK)
            .and_then(|header| header.with_record("x-vivarium-links", 2, &columns, &cells))
            .unwrap_or_default();
        assert!(
            appended.contains("next: keep") && appended.contains("/c.md"),
            "{appended}"
        );
    }

    #[test]
    fn a_flow_item_changes_one_cell() {
        let front =
            "---\ntype: Place\nx-vivarium-links: [{\"to\": \"/a.md\", \"label\": \"uno\"}]\n---\n";
        let columns = ["to".to_owned(), "label".to_owned()];
        let change = |cells: &[Option<String>]| {
            RootHeader::read(front)
                .and_then(|header| header.with_record("x-vivarium-links", 0, &columns, cells))
        };
        assert_eq!(
            change(&[None, Some("dos tres".to_owned())]).as_deref(),
            Some(
                "---\ntype: Place\nx-vivarium-links: [{\"to\": \"/a.md\", \"label\": \"dos tres\"}]\n---\n"
            )
        );
        assert_eq!(
            change(&[Some("/b.md".to_owned()), None]).as_deref(),
            Some(
                "---\ntype: Place\nx-vivarium-links: [{\"to\": \"/b.md\", \"label\": \"uno\"}]\n---\n"
            )
        );
    }

    #[test]
    fn a_flow_item_leaves_a_list_of_flow_items() {
        let front = "---\ntype: Place\nx-vivarium-links: [{\"to\": \"/a.md\", \"label\": \"uno\"}, {\"to\": \"/b.md\"}]\nnext: 1\n---\n";
        let cut = |row| {
            RootHeader::read(front)
                .and_then(|header| header.without_record("x-vivarium-links", row))
        };
        assert_eq!(
            cut(0).as_deref(),
            Some("---\ntype: Place\nx-vivarium-links: [{\"to\": \"/b.md\"}]\nnext: 1\n---\n")
        );
        assert_eq!(
            cut(1).as_deref(),
            Some(
                "---\ntype: Place\nx-vivarium-links: [{\"to\": \"/a.md\", \"label\": \"uno\"}]\nnext: 1\n---\n"
            )
        );
        let one = "---\ntype: Place\nx-vivarium-links: [{\"to\": \"/a.md\"}]\n---\n";
        let only =
            RootHeader::read(one).and_then(|header| header.without_record("x-vivarium-links", 0));
        assert_eq!(
            only.as_deref(),
            Some("---\ntype: Place\nx-vivarium-links: []\n---\n")
        );
    }

    const BRING_IN: &str = "---\ntype: Place\nx-vivarium-links:\n  - to: \"/roots/characters/a.md\"\n    label: \"vive aquí\"\nnext: keep\n---\n";

    fn links(front: &str, row: usize, cells: &[Option<String>]) -> Option<String> {
        let columns = ["to".to_owned(), "label".to_owned()];
        RootHeader::read(front)
            .and_then(|header| header.with_block_record("x-vivarium-links", row, &columns, cells))
    }

    #[test]
    fn a_block_list_grows_edits_and_shrinks_in_block_form() {
        let added = links(
            BRING_IN,
            1,
            &[
                Some("/roots/characters/b.md".to_owned()),
                Some("la visita".to_owned()),
            ],
        );
        assert_eq!(
            added.as_deref(),
            Some(
                "---\ntype: Place\nx-vivarium-links:\n  - to: \"/roots/characters/a.md\"\n    label: \"vive aquí\"\n  - to: \"/roots/characters/b.md\"\n    label: \"la visita\"\nnext: keep\n---\n"
            )
        );
        let words = links(BRING_IN, 0, &[None, Some("la visita".to_owned())]);
        assert_eq!(
            words.as_deref(),
            Some(BRING_IN.replace("vive aquí", "la visita").as_str())
        );
        assert_eq!(
            cut(added.as_deref().unwrap_or_default(), "x-vivarium-links", 0).as_deref(),
            Some(
                "---\ntype: Place\nx-vivarium-links:\n  - to: \"/roots/characters/b.md\"\n    label: \"la visita\"\nnext: keep\n---\n"
            )
        );
    }

    #[test]
    fn a_block_list_at_the_end_of_the_front_matter_grows_in_block_form() {
        let front =
            "---\ntype: Place\nx-vivarium-links:\n  - to: \"/a.md\"\n    label: \"uno\"\n---\n";
        assert_eq!(
            links(front, 1, &[Some("/b.md".to_owned()), None]).as_deref(),
            Some(
                "---\ntype: Place\nx-vivarium-links:\n  - to: \"/a.md\"\n    label: \"uno\"\n  - to: \"/b.md\"\n---\n"
            )
        );
    }
}
