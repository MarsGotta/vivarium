use saphyr::{MarkedYaml, Scalar, YamlData};

use super::{RootHeader, quote, read_mapping};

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
        if values.len() != columns.len().max(1) {
            return None;
        }
        let items = self.items(key).unwrap_or_default();
        if row == items.len() {
            return self.append_record(key, columns, values, items);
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

    pub(super) fn items(&self, key: &str) -> Option<&[MarkedYaml<'_>]> {
        self.node(key)?.data.as_sequence().map(Vec::as_slice)
    }

    fn append_record(
        &self,
        key: &str,
        columns: &[String],
        values: &[Option<String>],
        items: &[MarkedYaml<'_>],
    ) -> Option<String> {
        let item = if columns.is_empty() {
            quote(values.first()?.as_deref()?)
        } else {
            let entries = columns
                .iter()
                .zip(values)
                .filter_map(|(column, value)| {
                    Some(format!("{}: {}", quote(column), quote(value.as_deref()?)))
                })
                .collect::<Vec<_>>();
            if entries.is_empty() {
                return None;
            }
            format!("{{{}}}", entries.join(", "))
        };
        let expected = read_mapping(&item)?;
        self.append_item(key, &item, |header| {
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
}
