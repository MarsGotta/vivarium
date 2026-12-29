//! OKF metadata with source spans for edits. Unknown metadata stays in the source.

use std::fmt::Write;
use std::ops::Range;

use saphyr::{LoadableYamlNode, MarkedYaml, YamlData};

use crate::frontmatter::{field, scalar, yaml_between_fences};

mod media;
mod records;
mod views;

pub use media::RootMediaEntry;

const FORMER_NAMES: &str = "x-vivarium-former-names";
const ALIASES: &str = "x-vivarium-alias";
const ORDER: &str = "x-vivarium-order";
const PREVIOUS_STATUS: &str = "x-vivarium-previous-status";
const CONTEXT: &str = "x-vivarium-context";
const VERIFIED: &str = "verified";
const AUTHOR: &str = "human:author";
const DEPRECATED: &str = "deprecated";
const NO_STATUS: &str = "absent";

/// What is wrong with a header that cannot be used as a root's.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HeaderFault {
    /// The YAML reads, but it names no type.
    MissingType,
    /// The YAML does not read.
    Unreadable,
}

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
        Self::parse(front).filter(Self::type_is_set)
    }

    /// Whether a header keeps its file from the team, for a file that need not be a root, as an
    /// entry of the notebook. In doubt it does: the key with a value that is not one of the known
    /// ones, or a header that cannot be read and mentions it.
    #[must_use]
    pub fn keeps_back(front: &str) -> bool {
        match RootHeader::parse(front) {
            Some(header) => header
                .node(CONTEXT)
                .is_some_and(|node| !matches!(node.data.as_str(), Some("always" | "detected"))),
            None => front.contains(CONTEXT),
        }
    }

    /// Why a header that `read` refuses cannot be used, or none when it can.
    #[must_use]
    pub fn fault(front: &str) -> Option<HeaderFault> {
        match RootHeader::parse(front) {
            None => Some(HeaderFault::Unreadable),
            Some(header) if !header.type_is_set() => Some(HeaderFault::MissingType),
            Some(_) => None,
        }
    }

    fn type_is_set(&self) -> bool {
        self.text("type")
            .is_some_and(|value| !value.trim().is_empty())
    }

    /// Reads a header whose YAML is valid, whether or not it names a type.
    fn parse(front: &'a str) -> Option<Self> {
        let yaml = yaml_between_fences(front)?;
        let start = front.find('\n')? + 1;
        let end = start + yaml.len();
        let fence = |line: &str| matches!(line, "---" | "---\n" | "---\r\n");
        if !fence(&front[..start]) || !fence(&front[end..]) {
            return None;
        }
        let mapping = read_mapping(yaml)?;
        Some(Self {
            yaml,
            mapping,
            offsets: yaml
                .char_indices()
                .map(|(at, _)| at)
                .chain([yaml.len()])
                .collect(),
            opening: &front[..start],
            closing: &front[end..],
        })
    }

    /// Recognises malformed concepts while skipping Markdown without a declared concept type.
    #[must_use]
    pub fn is_candidate(source: &str) -> bool {
        let parts = crate::split(source);
        if !parts.front.is_empty() {
            if let Some(mapping) = yaml_between_fences(parts.front).and_then(read_mapping) {
                return mapping.data.as_mapping_get("type").is_some();
            }
            return field(parts.front, "type").is_some() || indented_type(parts.front);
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

    /// A whole number written at a top-level key, as a number or as digits in text.
    #[must_use]
    pub fn integer(&self, key: &str) -> Option<i64> {
        let value = &self.node(key)?.data;
        value
            .as_integer()
            .or_else(|| value.as_str()?.trim().parse().ok())
    }

    /// Changes only the whole number at `key`, or inserts the field.
    #[must_use]
    pub fn with_integer(&self, key: &str, number: i64) -> Option<String> {
        if self.integer(key) == Some(number) {
            return Some(self.unchanged());
        }
        let value = number.to_string();
        let yaml = match self.node(key) {
            Some(node) if node.data.is_string() => self.replace_text(node, &value)?,
            Some(node) if node.data.as_integer().is_some() => {
                self.splice(self.scalar_span(node)?, &value)
            }
            Some(_) => return None,
            None => self.insertion(&format!("{key}: {value}"))?,
        };
        self.check(key, &yaml, |header| header.integer(key) == Some(number))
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

    /// The keys of the header, in source order.
    #[must_use]
    pub fn keys(&self) -> Vec<&str> {
        self.mapping
            .data
            .as_mapping()
            .into_iter()
            .flatten()
            .filter_map(|(key, _)| key.data.as_str())
            .collect()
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
        self.append_item(ALIASES, (&quoted, None), |header| {
            header.aliases() == wanted
        })
    }

    /// Drops every entry equal to `alias` from the alias sequence, keeping each other entry and its
    /// formatting. `None` when the list is written in a way whose spans cannot be told apart safely.
    #[must_use]
    pub fn without_alias(&self, alias: &str) -> Option<String> {
        let current = self.aliases();
        let wanted: Vec<String> = current
            .iter()
            .filter(|name| *name != alias)
            .cloned()
            .collect();
        if wanted.len() == current.len() {
            return Some(self.unchanged());
        }
        let node = self.node(ALIASES)?;
        let flow = self.yaml[self.range(node)?.start..].starts_with('[');
        let mut yaml = self.yaml.to_owned();
        for item in node
            .data
            .as_sequence()?
            .iter()
            .rev()
            .filter(|item| item.data.as_str() == Some(alias))
        {
            let span = self.range(item)?;
            let cut = if flow {
                let after = yaml[span.end..].trim_start();
                if let Some(rest) = after.strip_prefix(',') {
                    span.start..yaml.len() - rest.trim_start().len()
                } else {
                    let before = yaml[..span.start].trim_end();
                    before
                        .strip_suffix(',')
                        .map_or(span.clone(), |kept| kept.len()..span.end)
                }
            } else {
                let line = self.line_start(span.start);
                if yaml[line..span.start].trim() != "-" {
                    return None;
                }
                let end = yaml[span.end..]
                    .find('\n')
                    .map_or(yaml.len(), |at| span.end + at + 1);
                line..end
            };
            yaml.replace_range(cut, "");
        }
        self.check(ALIASES, &yaml, |header| header.aliases() == wanted)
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
            self.append_item(FORMER_NAMES, (&quote(old), None), |header| {
                header.former_names() == wanted
            })?
        };
        RootHeader::read(&front)?.with_text("title", name)
    }

    /// Who confirmed the root and when, read from `verified: { by, at }`.
    #[must_use]
    pub fn verified(&self) -> Option<(&str, &str)> {
        let node = &self.node(VERIFIED)?.data;
        Some((
            node.as_mapping_get("by")?.data.as_str()?,
            node.as_mapping_get("at")?.data.as_str()?,
        ))
    }

    /// Records that the author confirmed the root on `date`, touching only that field.
    #[must_use]
    pub fn with_verified(&self, date: &str) -> Option<String> {
        let value = format!("{{ by: \"{AUTHOR}\", at: {} }}", quote(date));
        if self.verified() == Some((AUTHOR, date)) {
            return Some(self.unchanged());
        }
        let yaml = match self.node(VERIFIED) {
            None => self.insertion(&format!("{VERIFIED}: {value}"))?,
            Some(node) if node.data.as_mapping().is_some() => {
                let span = self.range(node)?;
                if !self.yaml[span.start..].starts_with('{')
                    || !self.yaml[span.end..].starts_with('}')
                {
                    return None;
                }
                self.splice(span.start..span.end + 1, &value)
            }
            Some(_) => return None,
        };
        self.check(VERIFIED, &yaml, |header| {
            header.verified() == Some((AUTHOR, date))
        })
    }

    /// How the root goes to the editorial team: `always`, `never`, or `detected` (the default, when
    /// the field is not there or says anything else): only when the open part names it.
    #[must_use]
    pub fn context(&self) -> &str {
        match self.text(CONTEXT) {
            Some(state @ ("always" | "never")) => state,
            _ => "detected",
        }
    }

    /// Changes only how the root goes to the team. The default is written as no field at all.
    #[must_use]
    pub fn with_context(&self, state: &str) -> Option<String> {
        match state {
            "always" | "never" => self.with_text(CONTEXT, state),
            "detected" if self.node(CONTEXT).is_some() => self.without(CONTEXT),
            "detected" => Some(self.unchanged()),
            _ => None,
        }
    }

    /// Takes a type into a header that names none, keeping every other byte.
    #[must_use]
    pub fn with_type(front: &str, kind: &str) -> Option<String> {
        let header = RootHeader::parse(front)?;
        if header.type_is_set() {
            return None;
        }
        let emptied = if header.node("type").is_some() {
            header.without("type")?
        } else {
            front.to_owned()
        };
        let header = RootHeader::parse(&emptied)?;
        let yaml = header.insertion(&format!("type: {}", quote(kind)))?;
        let source = format!("{}{yaml}{}", header.opening, header.closing);
        RootHeader::read(&source)
            .is_some_and(|read| read.text("type") == Some(kind))
            .then_some(source)
    }

    /// Takes a one-line top-level entry out of the header, keeping every other byte.
    #[must_use]
    pub fn without(&self, key: &str) -> Option<String> {
        let (name, value) = self
            .mapping
            .data
            .as_mapping()?
            .iter()
            .find(|(name, _)| name.data.as_str() == Some(key))?;
        let name = self.range(name)?;
        let start = self.line_start(name.start);
        let after = self
            .range(value)
            .map_or(name.end, |span| span.end.max(name.end));
        let end = self.yaml[after..]
            .find('\n')
            .map_or(self.yaml.len(), |at| after + at + 1);
        let single = !self.yaml[start..end - usize::from(end > start)].contains('\n')
            && !self.yaml[end..].starts_with([' ', '\t', '-']);
        if !single || start != name.start {
            return None;
        }
        let yaml = self.splice(start..end, "");
        let source = format!("{}{yaml}{}", self.opening, self.closing);
        let removed = {
            let next = RootHeader::parse(&source)?;
            let count =
                |header: &RootHeader<'_>| header.mapping.data.as_mapping().map(|map| map.len());
            next.node(key).is_none() && count(&next).map(|n| n + 1) == count(self)
        };
        removed.then_some(source)
    }

    /// Sets a one-word value, keeping the quotes and the comment the entry already has.
    fn with_word(&self, key: &str, word: &str) -> Option<String> {
        if self.text(key) == Some(word) {
            return Some(self.unchanged());
        }
        let yaml = match self.node(key) {
            Some(node) if node.data.is_string() => self.splice(self.scalar_span(node)?, word),
            Some(_) => return None,
            None => self.insertion(&format!("{key}: {word}"))?,
        };
        self.check(key, &yaml, |header| header.text(key) == Some(word))
    }

    /// Turns a draft root firm, keeping the quotes and the comment of its status. `None` when it is
    /// not a draft.
    #[must_use]
    pub fn firmed(&self) -> Option<String> {
        (self.status() == "draft")
            .then(|| self.with_word("status", "stable"))
            .flatten()
    }

    /// Turns the root obsolete, remembering the status it had and, when given, what replaces it.
    #[must_use]
    pub fn deprecated(&self, replacement: Option<&str>) -> Option<String> {
        if self.status() == DEPRECATED {
            return None;
        }
        let previous = if self.node("status").is_some() {
            self.status()
        } else {
            NO_STATUS
        };
        let noted = self.with_word(PREVIOUS_STATUS, previous)?;
        let mut front = RootHeader::read(&noted)?.with_word("status", DEPRECATED)?;
        if let Some(target) = replacement {
            let next = RootHeader::read(&front)?.with_text("superseded_by", target)?;
            front = next;
        }
        Some(front)
    }

    /// Brings an obsolete root back to the status it had, forgetting the note it left.
    #[must_use]
    pub fn reactivated(&self) -> Option<String> {
        if self.status() != DEPRECATED || self.node("superseded_by").is_some() {
            return None;
        }
        let previous = self
            .text(PREVIOUS_STATUS)
            .filter(|status| !status.is_empty() && *status != DEPRECATED)
            .unwrap_or("draft");
        let restored = if previous == NO_STATUS {
            self.without("status")?
        } else {
            self.with_word("status", previous)?
        };
        Some(
            RootHeader::read(&restored)
                .and_then(|header| header.without(PREVIOUS_STATUS))
                .unwrap_or(restored),
        )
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
        (item, block): (&str, Option<&[String]>),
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
        // A block list of mappings grows as a block mapping, the way the author or the bring-in wrote it.
        let item = block.map_or_else(
            || item.to_owned(),
            |rows| rows.join(&format!("{}{}", self.eol(), " ".repeat(indent + 2))),
        );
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

/// Whether an unreadable front matter still names a type, on a line the author indented by mistake.
fn indented_type(front: &str) -> bool {
    front
        .lines()
        .skip(1)
        .take_while(|line| !matches!(line.trim_end(), "---" | "..."))
        .any(|line| {
            line.starts_with([' ', '\t'])
                && line
                    .trim_start()
                    .strip_prefix("type:")
                    .is_some_and(|rest| !rest.trim().is_empty())
        })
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
    fn a_root_goes_to_the_team_when_the_part_names_it_unless_its_header_says_otherwise() {
        let bare = "---\ntype: Character\ntitle: 'Inés' # keep\n---\n";
        let header = RootHeader::read(bare);
        assert_eq!(header.as_ref().map(RootHeader::context), Some("detected"));
        let always = header.and_then(|header| header.with_context("always"));
        assert_eq!(
            always.as_deref(),
            Some(
                "---\ntype: Character\ntitle: 'Inés' # keep\nx-vivarium-context: \"always\"\n---\n"
            )
        );
        let read = always.as_deref().and_then(RootHeader::read);
        assert_eq!(read.as_ref().map(RootHeader::context), Some("always"));
        let never = read.and_then(|header| header.with_context("never"));
        assert!(never.as_deref().is_some_and(|text| text.contains("never")));
        let back = never
            .as_deref()
            .and_then(RootHeader::read)
            .and_then(|header| header.with_context("detected"));
        assert_eq!(
            back.as_deref(),
            Some(bare),
            "the default leaves no field and no other byte changes"
        );
        assert_eq!(
            RootHeader::read(bare).and_then(|header| header.with_context("often")),
            None
        );
    }

    #[test]
    fn a_whole_number_is_inserted_or_replaced_and_every_other_byte_stays() {
        let bare = "---\ntype: Event\ntitle: 'Llegada' # keep\n---\n";
        let set = RootHeader::read(bare)
            .and_then(|header| header.with_integer("x-vivarium-story-order", -2048));
        assert_eq!(
            set.as_deref(),
            Some("---\ntype: Event\ntitle: 'Llegada' # keep\nx-vivarium-story-order: -2048\n---\n")
        );
        let again = set
            .as_deref()
            .and_then(RootHeader::read)
            .and_then(|header| header.with_integer("x-vivarium-story-order", 7));
        assert_eq!(
            again.as_deref(),
            Some("---\ntype: Event\ntitle: 'Llegada' # keep\nx-vivarium-story-order: 7\n---\n")
        );
        let quoted = "---\ntype: Event\nx-vivarium-story-order: \"5\"\n---\n";
        assert_eq!(
            RootHeader::read(quoted).and_then(|header| header.integer("x-vivarium-story-order")),
            Some(5)
        );
    }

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
        // Unreadable YAML with the type indented by mistake is still a malformed root, not nothing.
        assert!(RootHeader::is_candidate(
            "---\n  type: Character\ntitle: [Nora\n---\n"
        ));
        assert!(!RootHeader::is_candidate(
            "---\n  note: x\ntitle: [Nora\n---\n"
        ));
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
    #[test]
    fn a_header_without_a_type_takes_one_and_keeps_every_other_byte() {
        let front = "---\r\ntitle: 'La madre de Theo' # note\r\nx-vivarium-alias: []\r\n---\r\n";
        assert_eq!(RootHeader::fault(front), Some(HeaderFault::MissingType));
        let fixed = RootHeader::with_type(front, "Character");
        assert_eq!(
            fixed.as_deref(),
            Some(
                "---\r\ntitle: 'La madre de Theo' # note\r\nx-vivarium-alias: []\r\ntype: \"Character\"\r\n---\r\n"
            )
        );
        assert!(RootHeader::read(&fixed.unwrap_or_default()).is_some());
        let empty = "---\ntype:\ntitle: Theo\n---\n";
        assert_eq!(
            RootHeader::with_type(empty, "Place").as_deref(),
            Some("---\ntitle: Theo\ntype: \"Place\"\n---\n")
        );
        assert_eq!(
            RootHeader::with_type("---\ntype: Place\n---\n", "Object"),
            None
        );
        assert_eq!(
            RootHeader::fault("---\ntitle: [missing\n---\n"),
            Some(HeaderFault::Unreadable)
        );
        assert_eq!(RootHeader::fault("---\ntype: Place\n---\n"), None);
    }

    #[test]
    fn deprecating_remembers_the_status_and_reactivating_restores_it() {
        let front = "---\ntype: Character\ntitle: Theo\nstatus: stable # firm\n---\n";
        let header = RootHeader::read(front);
        let deprecated = header.and_then(|header| header.deprecated(None));
        assert_eq!(
            deprecated.as_deref(),
            Some(
                "---\ntype: Character\ntitle: Theo\nstatus: deprecated # firm\nx-vivarium-previous-status: stable\n---\n"
            )
        );
        let restored = deprecated
            .as_deref()
            .and_then(RootHeader::read)
            .and_then(|header| header.reactivated());
        assert_eq!(restored.as_deref(), Some(front));
    }

    #[test]
    fn a_root_without_a_status_comes_back_without_one() {
        let front = "---\ntype: Character\ntitle: Theo\n---\n";
        let deprecated = RootHeader::read(front).and_then(|header| header.deprecated(None));
        assert_eq!(
            deprecated.as_deref(),
            Some(
                "---\ntype: Character\ntitle: Theo\nx-vivarium-previous-status: absent\nstatus: deprecated\n---\n"
            )
        );
        let back = deprecated
            .as_deref()
            .and_then(RootHeader::read)
            .and_then(|header| header.reactivated());
        assert_eq!(back.as_deref(), Some(front));
    }

    #[test]
    fn a_replacement_is_written_as_superseded_by() {
        let front = "---\ntype: Character\ntitle: Theo\n---\n";
        let next = RootHeader::read(front)
            .and_then(|header| header.deprecated(Some("/roots/characters/nora-vance.md")));
        let next = next.unwrap_or_default();
        let header = RootHeader::read(&next);
        assert_eq!(header.as_ref().map(RootHeader::status), Some("deprecated"));
        assert_eq!(
            header.and_then(|header| header.text("superseded_by").map(str::to_owned)),
            Some("/roots/characters/nora-vance.md".to_owned())
        );
    }

    #[test]
    fn verification_is_read_and_written_by_the_author_only_when_asked() {
        let front = "---\ntype: Secret\ntitle: Las cartas\n---\n";
        let header = RootHeader::read(front);
        assert_eq!(header.as_ref().and_then(RootHeader::verified), None);
        let stamped = header
            .and_then(|header| header.with_verified("2026-11-21"))
            .unwrap_or_default();
        assert_eq!(
            stamped,
            "---\ntype: Secret\ntitle: Las cartas\nverified: { by: \"human:author\", at: \"2026-11-21\" }\n---\n"
        );
        let again =
            RootHeader::read(&stamped).and_then(|header| header.with_verified("2026-12-01"));
        assert_eq!(
            again.as_deref(),
            Some(
                "---\ntype: Secret\ntitle: Las cartas\nverified: { by: \"human:author\", at: \"2026-12-01\" }\n---\n"
            )
        );
        assert_eq!(
            RootHeader::read(&stamped).and_then(|header| header
                .verified()
                .map(|(by, at)| (by.to_owned(), at.to_owned()))),
            Some(("human:author".to_owned(), "2026-11-21".to_owned()))
        );
    }

    #[test]
    fn dropping_an_alias_keeps_every_other_entry_and_the_layout() {
        let cases = [
            (
                "---\ntype: Place\nx-vivarium-alias: [el muelle, La lonja, \"el puerto\"] # c\n---\n",
                "el muelle",
                "---\ntype: Place\nx-vivarium-alias: [La lonja, \"el puerto\"] # c\n---\n",
            ),
            (
                "---\ntype: Place\nx-vivarium-alias: [La lonja, el muelle]\n---\n",
                "el muelle",
                "---\ntype: Place\nx-vivarium-alias: [La lonja]\n---\n",
            ),
            (
                "---\r\ntype: Place\r\nx-vivarium-alias:\r\n  - 'el muelle' # c\r\n  - La lonja\r\nnext: [2]\r\n---\r\n",
                "el muelle",
                "---\r\ntype: Place\r\nx-vivarium-alias:\r\n  - La lonja\r\nnext: [2]\r\n---\r\n",
            ),
            (
                "---\ntype: Place\nx-vivarium-alias: [La lonja]\n---\n",
                "el muelle",
                "---\ntype: Place\nx-vivarium-alias: [La lonja]\n---\n",
            ),
        ];
        for (front, alias, expected) in cases {
            assert_eq!(
                RootHeader::read(front).and_then(|header| header.without_alias(alias)),
                Some(expected.to_owned()),
                "{front}"
            );
        }
    }
}
