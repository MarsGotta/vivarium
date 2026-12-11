//! OKF metadata with source spans for edits. Unknown metadata stays in the source.

use std::fmt::Write;
use std::ops::Range;

use saphyr::{LoadableYamlNode, MarkedYaml, YamlData};

use crate::frontmatter::{field, scalar, yaml_between_fences};

mod records;

const FORMER_NAMES: &str = "x-vivarium-former-names";
const ALIASES: &str = "x-vivarium-alias";
const ORDER: &str = "x-vivarium-order";

/// The parsed mapping and the exact YAML between the Markdown fences.
pub struct RootHeader<'a> {
    yaml: &'a str,
    mapping: MarkedYaml<'a>,
    offsets: Vec<usize>,
    opening: &'a str,
    closing: &'a str,
}

impl<'a> RootHeader<'a> {
    /// Reads an OKF front matter, rejecting invalid YAML and absent or empty types.
    #[must_use]
    pub fn read(front: &'a str) -> Option<Self> {
        let yaml = yaml_between_fences(front)?;
        let start = front.find('\n')? + 1;
        let end = start + yaml.len();
        let fence = |line: &str| matches!(line, "---" | "---\n" | "---\r\n");
        if !fence(&front[..start]) || !fence(&front[end..]) {
            return None;
        }
        let mapping = read_mapping(yaml)?;
        let header = Self {
            yaml,
            mapping,
            offsets: yaml
                .char_indices()
                .map(|(at, _)| at)
                .chain([yaml.len()])
                .collect(),
            opening: &front[..start],
            closing: &front[end..],
        };
        header
            .text("type")
            .filter(|value| !value.trim().is_empty())?;
        Some(header)
    }

    /// Recognises malformed concepts while skipping Markdown without a declared concept type.
    #[must_use]
    pub fn is_candidate(source: &str) -> bool {
        let parts = crate::split(source);
        if !parts.front.is_empty() {
            if let Some(mapping) = yaml_between_fences(parts.front).and_then(read_mapping) {
                return mapping.data.as_mapping_get("type").is_some();
            }
            return field(parts.front, "type").is_some();
        }
        let body = parts.body;
        body.lines()
            .next()
            .is_some_and(|line| line.trim_end() == "---")
            && field(body, "type").is_some()
    }

    fn node(&self, key: &str) -> Option<&MarkedYaml<'a>> {
        self.mapping.data.as_mapping_get(key)
    }

    /// The decoded string at a top-level key.
    #[must_use]
    pub fn text(&self, key: &str) -> Option<&str> {
        self.node(key)?.data.as_str()
    }

    /// The status value, with OKF's default only when the key is absent.
    #[must_use]
    pub fn status(&self) -> &str {
        self.node("status")
            .map_or("stable", |node| node.data.as_str().unwrap_or(""))
    }

    /// The position among this root's siblings, when the author has ordered it.
    #[must_use]
    pub fn order(&self) -> Option<u32> {
        let value = &self.node(ORDER)?.data;
        value
            .as_integer()
            .and_then(|order| u32::try_from(order).ok())
            .or_else(|| value.as_str()?.parse().ok())
    }

    /// Changes only the root's position.
    #[must_use]
    pub fn with_order(&self, order: u32) -> Option<String> {
        if self.order() == Some(order) {
            return Some(self.unchanged());
        }
        let value = order.to_string();
        let yaml = match self.node(ORDER) {
            Some(node) if node.data.is_string() => self.replace_text(node, &value)?,
            Some(node) if node.data.as_integer().is_some() => {
                self.splice(self.scalar_span(node)?, &value)
            }
            Some(_) => return None,
            None => self.insertion(&format!("{ORDER}: {order}"))?,
        };
        self.check(ORDER, &yaml, |header| header.order() == Some(order))
    }

    /// The aliases, in source order.
    #[must_use]
    pub fn aliases(&self) -> Vec<String> {
        self.values(ALIASES)
    }

    /// Whether the alias list accepts another item.
    #[must_use]
    pub fn can_append_alias(&self) -> bool {
        self.can_append(ALIASES)
    }

    /// The string values of a field, including nested values of a structured field.
    #[must_use]
    pub fn values(&self, key: &str) -> Vec<String> {
        let mut values = Vec::new();
        if let Some(node) = self.node(key) {
            collect_text(node, &mut values);
        }
        values
    }

    /// The decoded strings in the header, including nested field values.
    #[must_use]
    pub fn field_values(&self) -> Vec<String> {
        let mut values = Vec::new();
        collect_text(&self.mapping, &mut values);
        values
    }

    /// Strings from declared fields, excluding fields with their own interpretation in the graph.
    #[must_use]
    pub fn field_values_except(&self, excluded: &[&str]) -> Vec<String> {
        let mut values = Vec::new();
        if let Some(fields) = self.mapping.data.as_mapping() {
            for (key, value) in fields {
                if key
                    .data
                    .as_str()
                    .is_some_and(|key| !excluded.contains(&key))
                {
                    collect_text(value, &mut values);
                }
            }
        }
        values
    }

    /// Path values declared by OKF, following the schema of each field.
    #[must_use]
    pub fn path_values(&self) -> Vec<&str> {
        ["resource", "computation", "superseded_by"]
            .into_iter()
            .filter_map(|key| self.text(key))
            .chain(["executor", "attester"].into_iter().filter_map(|key| {
                self.node(key)?
                    .data
                    .as_mapping_get("resource")?
                    .data
                    .as_str()
            }))
            .chain(
                self.items("sources")
                    .unwrap_or_default()
                    .iter()
                    .filter_map(|item| item.data.as_mapping_get("resource")?.data.as_str()),
            )
            .collect()
    }

    /// Whether a string can be edited without touching anchors, comments or other fields.
    #[must_use]
    pub fn can_edit_text(&self, key: &str) -> bool {
        match self.node(key) {
            None => self.insertion("").is_some(),
            Some(node) => self.can_replace_text(node),
        }
    }

    fn can_replace_text(&self, node: &MarkedYaml<'_>) -> bool {
        node.data.as_str().is_some_and(|text| !text.contains('\r'))
            && self.scalar_span(node).is_some()
    }

    fn range(&self, node: &MarkedYaml<'_>) -> Option<Range<usize>> {
        let start = *self.offsets.get(node.span.start.index())?;
        let end = *self.offsets.get(node.span.end.index())?;
        (start <= end).then_some(start..end)
    }

    fn scalar_span(&self, node: &MarkedYaml<'_>) -> Option<Range<usize>> {
        let span = self.range(node)?;
        let raw = &self.yaml[span.clone()];
        let source = if raw.starts_with(['"', '\'']) {
            scalar(raw).1
        } else {
            raw
        };
        if source.is_empty()
            || source.contains(['\n', '\r'])
            || source.starts_with(['&', '*', '!', '>', '|'])
        {
            return None;
        }
        Some(span.start..span.start + source.len())
    }

    fn replace_text(&self, node: &MarkedYaml<'_>, value: &str) -> Option<String> {
        let span = self.scalar_span(node).filter(|_| node.data.is_string())?;
        let replacement =
            if self.yaml[span.clone()].starts_with('\'') && !value.chars().any(char::is_control) {
                format!("'{}'", value.replace('\'', "''"))
            } else {
                quote(value)
            };
        Some(self.splice(span, &replacement))
    }

    /// Changes only the value of a scalar, or inserts a new field.
    #[must_use]
    pub fn with_text(&self, key: &str, value: &str) -> Option<String> {
        if self.text(key) == Some(value) || self.node(key).is_none() && value.is_empty() {
            return Some(self.unchanged());
        }
        let yaml = if let Some(node) = self.node(key) {
            self.replace_text(node, value)?
        } else {
            self.insertion(&format!("{key}: {}", quote(value)))?
        };
        self.check(key, &yaml, |header| header.text(key) == Some(value))
    }

    /// Appends a string to the alias sequence, keeping each existing entry and its formatting.
    #[must_use]
    pub fn with_alias(&self, alias: &str) -> Option<String> {
        let mut wanted = self.aliases();
        if wanted.iter().any(|name| name == alias) {
            return Some(self.unchanged());
        }
        let quoted = quote(alias);
        wanted.push(alias.to_owned());
        self.append_item(ALIASES, &quoted, |header| header.aliases() == wanted)
    }

    /// The titles this root held before its current name.
    #[must_use]
    pub fn former_names(&self) -> Vec<String> {
        self.values(FORMER_NAMES)
    }

    /// Changes the title and records the previous displayed name, splicing only the two fields.
    #[must_use]
    pub fn renamed(&self, name: &str, old: &str) -> Option<String> {
        if old == name {
            return self.with_text("title", name);
        }
        let mut wanted = self.former_names();
        let front = if wanted.iter().any(|name| name == old) {
            self.unchanged()
        } else {
            wanted.push(old.to_owned());
            self.append_item(FORMER_NAMES, &quote(old), |header| {
                header.former_names() == wanted
            })?
        };
        RootHeader::read(&front)?.with_text("title", name)
    }

    /// Rewrites only the path values a caller identifies, preserving scalar quoting and layout.
    #[must_use]
    pub fn rewrite_paths(
        &self,
        field: &str,
        columns: &[&str],
        rebase: impl Fn(&str) -> Option<String>,
    ) -> Option<String> {
        let Some(node) = self.node(field) else {
            return Some(self.unchanged());
        };
        let mut edits = Vec::new();
        self.path_edits(node, columns, &rebase, &mut edits)?;
        let mut yaml = self.yaml.to_owned();
        edits.sort_by_key(|(span, _)| std::cmp::Reverse(span.start));
        let mut previous = yaml.len();
        for (span, value) in edits {
            if span.end > previous {
                return None;
            }
            previous = span.start;
            yaml.replace_range(span, &value);
        }
        self.check(field, &yaml, |_| true)
    }

    fn path_edits(
        &self,
        node: &MarkedYaml<'_>,
        columns: &[&str],
        rebase: &impl Fn(&str) -> Option<String>,
        edits: &mut Vec<(Range<usize>, String)>,
    ) -> Option<()> {
        if let Some(items) = node.data.as_sequence() {
            for item in items {
                self.path_edits(item, columns, rebase, edits)?;
            }
        } else if let Some(mapping) = node.data.as_mapping() {
            for (key, value) in mapping {
                if key.data.as_str().is_some_and(|key| columns.contains(&key)) {
                    self.path_edits(value, columns, rebase, edits)?;
                }
            }
        } else if let Some(new) = node.data.as_str().and_then(rebase) {
            edits.push(self.path_edit(node, &new)?);
        }
        Some(())
    }

    fn path_edit(&self, node: &MarkedYaml<'_>, new: &str) -> Option<(Range<usize>, String)> {
        let span = self.scalar_span(node)?;
        let raw = &self.yaml[span.clone()];
        let original = node.data.as_str()?;
        let value = match raw.find(original) {
            Some(at) => format!("{}{new}{}", &raw[..at], &raw[at + original.len()..]),
            None => quote(new),
        };
        Some((span, value))
    }

    fn append_item(
        &self,
        key: &str,
        item: &str,
        changed: impl Fn(&RootHeader<'_>) -> bool,
    ) -> Option<String> {
        let Some(node) = self.node(key) else {
            return self.check(key, &self.insertion(&format!("{key}: [{item}]"))?, changed);
        };
        let span = self.range(node)?;
        let has_items = !node.data.as_sequence()?.is_empty();
        if self.yaml[span.start..].starts_with('[') && self.yaml[span.end..].starts_with(']') {
            let at = span.end;
            let separate = || self.check(key, &self.splice(at..at, &format!(", {item}")), &changed);
            return has_items
                .then(separate)
                .flatten()
                .or_else(|| self.check(key, &self.splice(at..at, item), changed));
        }
        let line = self.line_start(span.start);
        let indent = self.yaml[line..].find('-')?;
        let at = self.line_start(span.end);
        let entry = format!("{}- {item}{}", " ".repeat(indent), self.eol());
        self.check(key, &self.splice(at..at, &entry), changed)
    }

    fn line_start(&self, at: usize) -> usize {
        self.yaml[..at].rfind('\n').map_or(0, |end| end + 1)
    }

    fn eol(&self) -> &str {
        if self.opening.ends_with("\r\n") {
            "\r\n"
        } else {
            "\n"
        }
    }

    fn insertion(&self, line: &str) -> Option<String> {
        let at = self.range(&self.mapping)?.start;
        if self.yaml[at..].starts_with('{') {
            return Some(self.splice(at + 1..at + 1, &format!("{line}, ")));
        }
        let line_start = self.yaml[..at].rfind('\n').map_or(0, |end| end + 1);
        let indent = self.yaml.get(line_start..at)?;
        indent
            .chars()
            .all(|c| c == ' ')
            .then(|| format!("{}{indent}{line}{}", self.yaml, self.eol()))
    }

    fn splice(&self, range: Range<usize>, value: &str) -> String {
        format!(
            "{}{value}{}",
            &self.yaml[..range.start],
            &self.yaml[range.end..]
        )
    }

    fn unchanged(&self) -> String {
        format!("{}{}{}", self.opening, self.yaml, self.closing)
    }

    /// Safeguards against edits to a referenced anchor or syntax with ambiguous spans.
    fn check(
        &self,
        key: &str,
        yaml: &str,
        changed: impl FnOnce(&RootHeader<'_>) -> bool,
    ) -> Option<String> {
        let source = format!("{}{yaml}{}", self.opening, self.closing);
        let next = RootHeader::read(&source)?;
        let unchanged = |node: &MarkedYaml<'_>| node.data.as_str() != Some(key);
        let before = self
            .mapping
            .data
            .as_mapping()?
            .iter()
            .filter(|(k, _)| unchanged(k));
        let after = next
            .mapping
            .data
            .as_mapping()?
            .iter()
            .filter(|(k, _)| unchanged(k));
        let valid = before.eq(after) && changed(&next);
        drop(next);
        valid.then_some(source)
    }
}

fn read_mapping(yaml: &str) -> Option<MarkedYaml<'_>> {
    let mut documents = MarkedYaml::load_from_str(yaml).ok()?;
    (documents.len() == 1).then(|| documents.pop()).flatten()
}

fn collect_text(node: &MarkedYaml<'_>, out: &mut Vec<String>) {
    match &node.data {
        YamlData::Sequence(items) => items.iter().for_each(|item| collect_text(item, out)),
        YamlData::Mapping(fields) => fields.values().for_each(|item| collect_text(item, out)),
        _ => out.extend(node.data.as_str().map(str::to_owned)),
    }
}

/// A YAML string with no plain-scalar type ambiguity.
#[must_use]
pub fn quote(value: &str) -> String {
    let mut out = String::from("\"");
    for c in value.chars() {
        match c {
            '"' | '\\' => {
                out.push('\\');
                out.push(c);
            }
            c if c.is_control() || matches!(c, '\u{2028}' | '\u{2029}') => {
                let _ = write!(out, "\\u{:04X}", u32::from(c));
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_edited_scalar_changes() {
        let front = "---\r\ntype: Character\r\ntitle: 'Inés'\r\n'x-vivarium-role': 'Vigía' # comment\r\nextra: {nested: [1, 'sí']}\r\n---";
        let header = RootHeader::read(front);
        assert!(header.is_some());
        assert_eq!(
            header.and_then(|header| header.with_text("x-vivarium-role", "Cuidó el puerto")),
            Some(front.replace("'Vigía'", "'Cuidó el puerto'"))
        );
    }

    #[test]
    fn appending_an_alias_keeps_sequence_entries_comments_and_line_endings() {
        let flow = "---\ntype: Character\nx-vivarium-alias: [Inés] # comment\n---\n";
        let block = "---\r\ntype: Character\r\nx-vivarium-alias:\r\n  - 'Inés' # comment\r\nnext: [2]\r\n---\r\n";
        for (front, expected) in [
            (flow, flow.replace("[Inés]", "[Inés, \"La vigía\"]")),
            (block, block.replace("next:", "  - \"La vigía\"\r\nnext:")),
        ] {
            assert_eq!(
                RootHeader::read(front).and_then(|header| header.with_alias("La vigía")),
                Some(expected)
            );
        }
    }

    #[test]
    fn appending_an_alias_keeps_the_folded_last_item_verbatim() {
        let block = "---\r\ntype: Character\r\nx-vivarium-alias:\r\n  - 'La\r\n    vigía' # comment\r\nother: keep\r\n---\r\n";
        let flow =
            "---\ntype: Character\nx-vivarium-alias: [\"La\n  vigía\", # comment\n  ]\n---\n";
        for (front, expected) in [
            (block, block.replace("other:", "  - \"Inés\"\r\nother:")),
            (flow, flow.replace("  ]", "  \"Inés\"]")),
        ] {
            assert_eq!(
                RootHeader::read(front).and_then(|header| header.with_alias("Inés")),
                Some(expected)
            );
        }
    }

    #[test]
    fn concepts_require_exact_fences_and_a_type() {
        for closing in ["...", "--- "] {
            let source = format!("---\ntype: Place\n{closing}\n\nText.\n");
            assert!(RootHeader::is_candidate(&source));
            assert!(RootHeader::read(crate::split(&source).front).is_none());
        }
        assert!(!RootHeader::is_candidate("# README\n"));
        assert!(!RootHeader::is_candidate("---\ntitle: README\n---\n"));
    }

    #[test]
    fn ambiguous_yaml_and_anchor_side_effects_are_refused() {
        let duplicate = "---\ntype: Unknown\nother: {a: 1, 'a': 2}\n---\n";
        let anchor = "---\ntype: Unknown\ntitle: &name 'Old name'\nother: *name\n---\n";
        assert!(RootHeader::read(duplicate).is_none());
        let header = RootHeader::read(anchor);
        assert!(header.is_some());
        assert_eq!(
            header.and_then(|header| header.with_text("title", "New name")),
            None
        );
    }
}
