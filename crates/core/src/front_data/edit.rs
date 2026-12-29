//! The edit itself: the narrowest run of lines, or of bytes, that holds the change is written again.

use std::ops::Range;

use saphyr::{LoadableYamlNode, MarkedYaml, YamlData};

use super::{Data, Step, emit, parse};
use crate::frontmatter::yaml_between_fences;

/// Makes the change and proves it: the YAML that comes out reads as the data that was asked for,
/// and nothing else.
pub(super) fn change(front: &str, path: &[Step], value: Option<&Data>) -> Option<String> {
    let yaml = yaml_between_fences(front)?;
    let start = front.find('\n')? + 1;
    let before = parse(yaml)?;
    let wanted = changed(&before, path, value)?;
    if wanted == before {
        return Some(front.to_owned());
    }
    let next = Source::new(yaml, front).apply(&before, path, value)?;
    (parse(&next)? == wanted)
        .then(|| format!("{}{next}{}", &front[..start], &front[start + yaml.len()..]))
}

/// The data with the change made: what the file must say afterwards.
fn changed(node: &Data, path: &[Step], value: Option<&Data>) -> Option<Data> {
    let Some((step, rest)) = path.split_first() else {
        return value.cloned();
    };
    match step {
        Step::Key(name) => changed_map(node, name, rest, value),
        Step::Index(index) => changed_list(node, *index, rest, value),
    }
}

fn changed_map(node: &Data, name: &str, rest: &[Step], value: Option<&Data>) -> Option<Data> {
    let mut entries = match node {
        Data::Map(entries) => entries.clone(),
        Data::Null => Vec::new(),
        _ => return None,
    };
    let found = entries.iter().position(|(key, _)| key == name);
    let below = found.map_or(Data::Null, |at| entries[at].1.clone());
    match (found, rest.is_empty() && value.is_none()) {
        (Some(at), true) => {
            entries.remove(at);
        }
        (Some(at), false) => entries[at].1 = changed(&below, rest, value)?,
        (None, _) => entries.push((name.to_owned(), changed(&below, rest, value)?)),
    }
    Some(Data::Map(entries))
}

fn changed_list(node: &Data, index: usize, rest: &[Step], value: Option<&Data>) -> Option<Data> {
    let mut items = match node {
        Data::List(items) => items.clone(),
        Data::Null => Vec::new(),
        _ => return None,
    };
    if index > items.len() {
        return None;
    }
    let below = items.get(index).cloned().unwrap_or(Data::Null);
    if rest.is_empty() && value.is_none() {
        items.remove(index);
    } else if index == items.len() {
        items.push(changed(&below, rest, value)?);
    } else {
        items[index] = changed(&below, rest, value)?;
    }
    Some(Data::List(items))
}

/// One entry of a block mapping or sequence: its first line, its column and the line after its last.
/// What is at `path` as the author wrote it: its own lines, moved to the margin. None inside a
/// `[...]` or a `{...}`, where it has no lines of its own.
pub(super) fn lines(front: &str, path: &[Step]) -> Option<String> {
    let yaml = yaml_between_fences(front)?;
    let documents = MarkedYaml::load_from_str(yaml).ok()?;
    Source::new(yaml, front).written(documents.first()?, path)
}

#[derive(Clone, Copy)]
struct Entry {
    first: usize,
    column: usize,
    end: usize,
}

struct Source<'a> {
    yaml: &'a str,
    offsets: Vec<usize>,
    lines: Vec<Range<usize>>,
    eol: &'static str,
}

/// Where a value of the file sits: the entry that holds it and its node.
struct Found<'n, 'y> {
    node: &'n MarkedYaml<'y>,
    entry: Entry,
}

impl<'a> Source<'a> {
    fn new(yaml: &'a str, front: &str) -> Self {
        let mut lines = Vec::new();
        let mut from = 0;
        for line in yaml.split_inclusive('\n') {
            lines.push(from..from + line.len());
            from += line.len();
        }
        Self {
            yaml,
            offsets: yaml
                .char_indices()
                .map(|(at, _)| at)
                .chain([yaml.len()])
                .collect(),
            lines,
            eol: crate::frontmatter::eol_of(front),
        }
    }

    fn apply(&self, before: &Data, path: &[Step], value: Option<&Data>) -> Option<String> {
        let documents = MarkedYaml::load_from_str(self.yaml).ok()?;
        let Some(root) = documents.first() else {
            return self.append_document(before, path, value);
        };
        self.descend(root, before, None, path, value)
    }

    /// A front matter with nothing in it: the entry is all there is to write.
    fn written(&self, node: &MarkedYaml<'_>, path: &[Step]) -> Option<String> {
        let (step, rest) = path.split_first()?;
        if self.is_flow(node) {
            return None;
        }
        let found = self.child(node, step)?;
        if !rest.is_empty() {
            return self.written(found.node, rest);
        }
        let lines: Vec<&str> = (found.entry.first..found.entry.end)
            .map(|line| self.text(line))
            .map(|text| {
                let margin = text.len() - text.trim_start_matches(' ').len();
                &text[margin.min(found.entry.column)..]
            })
            .collect();
        Some(lines.join("\n"))
    }

    fn append_document(
        &self,
        before: &Data,
        path: &[Step],
        value: Option<&Data>,
    ) -> Option<String> {
        let wanted = changed(before, path, value)?;
        let Data::Map(entries) = wanted else {
            return None;
        };
        let lines: Vec<String> = entries
            .iter()
            .flat_map(|(key, value)| emit::entry(&format!("{key}:"), 0, value))
            .collect();
        Some(format!("{}{}", self.yaml, self.block(&lines)))
    }

    fn block(&self, lines: &[String]) -> String {
        lines
            .iter()
            .map(|line| format!("{line}{}", self.eol))
            .collect()
    }

    fn byte(&self, node: &MarkedYaml<'_>) -> Option<usize> {
        self.offsets.get(node.span.start.index()).copied()
    }

    fn line_of(&self, at: usize) -> usize {
        self.lines.partition_point(|line| line.end <= at)
    }

    fn text(&self, line: usize) -> &str {
        self.lines.get(line).map_or("", |range| {
            self.yaml[range.clone()].trim_end_matches(['\r', '\n'])
        })
    }

    fn is_flow(&self, node: &MarkedYaml<'_>) -> bool {
        matches!(node.data, YamlData::Sequence(_) | YamlData::Mapping(_))
            && self
                .byte(node)
                .is_some_and(|at| self.yaml[at..].starts_with(['[', '{']))
    }

    /// Walks the path through block collections. A flow collection, or a scalar that has to become
    /// a collection, is written again where it is.
    fn descend(
        &self,
        node: &MarkedYaml<'_>,
        data: &Data,
        entry: Option<Entry>,
        path: &[Step],
        value: Option<&Data>,
    ) -> Option<String> {
        let (step, rest) = path.split_first()?;
        let scalar = !matches!(node.data, YamlData::Sequence(_) | YamlData::Mapping(_));
        if scalar || self.is_flow(node) {
            return self.whole(node, entry, &changed(data, path, value)?);
        }
        let Some(found) = self.child(node, step) else {
            return self.insert(node, data, entry, path, value);
        };
        let below = data.at_path(std::slice::from_ref(step))?;
        if !rest.is_empty() {
            return self.descend(found.node, below, Some(found.entry), rest, value);
        }
        match value {
            Some(value) => self.replace(&found, value),
            None => self.cut(node, data, entry, found.entry),
        }
    }

    /// A flow collection, or a scalar, written again whole.
    fn whole(&self, node: &MarkedYaml<'_>, entry: Option<Entry>, wanted: &Data) -> Option<String> {
        if self.is_flow(node) {
            return self.rewrite_flow(node, wanted);
        }
        self.rewrite_entry(entry?, wanted)
    }

    fn child<'n, 'y>(&self, node: &'n MarkedYaml<'y>, step: &Step) -> Option<Found<'n, 'y>> {
        match (&node.data, step) {
            (YamlData::Mapping(entries), Step::Key(name)) => {
                let (key, value) = entries
                    .iter()
                    .find(|(key, _)| super::data_of(key).word().as_deref() == Some(name))?;
                let at = self.byte(key)?;
                let line = self.line_of(at);
                let column = at - self.lines.get(line)?.start;
                Some(Found {
                    node: value,
                    entry: self.entry(line, column, true),
                })
            }
            (YamlData::Sequence(items), Step::Index(index)) => {
                let item = items.get(*index)?;
                let (line, column) = self.dash(self.byte(item)?)?;
                Some(Found {
                    node: item,
                    entry: self.entry(line, column, false),
                })
            }
            _ => None,
        }
    }

    /// The line and column of the dash that opens the item starting at `at`.
    fn dash(&self, at: usize) -> Option<(usize, usize)> {
        let before = self.yaml[..at].trim_end();
        let dash = before.strip_suffix('-')?.len();
        let line = self.line_of(dash);
        Some((line, dash - self.lines.get(line)?.start))
    }

    /// The entry that starts at a line: every line under it belongs to it. A key also holds a
    /// sequence written at its own column.
    fn entry(&self, first: usize, column: usize, is_key: bool) -> Entry {
        let mut end = first + 1;
        for line in first + 1..self.lines.len() {
            let text = self.text(line);
            let trimmed = text.trim_start();
            if trimmed.is_empty() || trimmed.starts_with('#') {
                continue;
            }
            let indent = text.len() - trimmed.len();
            let under = indent > column
                || is_key && indent == column && (trimmed == "-" || trimmed.starts_with("- "));
            if !under {
                break;
            }
            end = line + 1;
        }
        Entry { first, column, end }
    }

    /// What stands before the key or the dash on the entry's first line, and the head itself.
    fn head(&self, entry: Entry) -> Option<(&str, &str)> {
        let line = self.text(entry.first);
        let (before, rest) = line.split_at_checked(entry.column)?;
        if rest == "-" || rest.starts_with("- ") {
            return Some((before, "-"));
        }
        let colon = rest
            .match_indices(':')
            .find(|(at, _)| matches!(rest[at + 1..].chars().next(), None | Some(' ' | '\t')))?;
        Some((before, &rest[..=colon.0]))
    }

    /// Comment lines inside a run that is about to be written again, which are kept above it.
    fn comments(&self, entry: Entry) -> Vec<String> {
        let block_scalar = self.text(entry.first).trim_end().ends_with(['|', '-', '+']);
        (entry.first + 1..entry.end)
            .map(|line| self.text(line))
            .filter(|line| !block_scalar && line.trim_start().starts_with('#'))
            .map(str::to_owned)
            .collect()
    }

    fn splice_lines(&self, entry: Entry, lines: &[String]) -> Option<String> {
        let from = self.lines.get(entry.first)?.start;
        let to = self.lines.get(entry.end.checked_sub(1)?)?.end;
        Some(format!(
            "{}{}{}",
            &self.yaml[..from],
            self.block(lines),
            &self.yaml[to..]
        ))
    }

    fn rewrite_entry(&self, entry: Entry, value: &Data) -> Option<String> {
        let (before, head) = self.head(entry)?;
        let mut written = emit::entry(head, entry.column, value);
        if let Some(line) = written.first_mut() {
            *line = format!("{before}{}", &line[entry.column.min(line.len())..]);
        }
        let mut lines = self.comments(entry);
        // A comment may not come between a dash and what was on its line.
        if before.trim().is_empty() {
            lines.append(&mut written);
        } else {
            written.extend(lines);
            lines = written;
        }
        self.splice_lines(entry, &lines)
    }

    fn replace(&self, found: &Found<'_, '_>, value: &Data) -> Option<String> {
        let spliced = self.scalar_span(found.node).and_then(|span| {
            let written = self.scalar_like(&span, value)?;
            Some(format!(
                "{}{written}{}",
                &self.yaml[..span.start],
                &self.yaml[span.end..]
            ))
        });
        if spliced.is_some() {
            return spliced;
        }
        if self.is_flow(found.node) {
            return self.rewrite_flow(found.node, value);
        }
        self.rewrite_entry(found.entry, value)
    }

    /// The bytes of a scalar written on one line, quotes included.
    fn scalar_span(&self, node: &MarkedYaml<'_>) -> Option<Range<usize>> {
        if !matches!(node.data, YamlData::Value(_)) {
            return None;
        }
        let start = self.byte(node)?;
        let end = *self.offsets.get(node.span.end.index())?;
        let raw = self.yaml.get(start..end)?;
        let raw = if raw.starts_with(['"', '\'']) {
            crate::frontmatter::scalar(raw).1
        } else {
            raw.trim_end()
        };
        let complex = raw.is_empty()
            || raw.contains(['\n', '\r'])
            || raw.starts_with(['&', '*', '!', '>', '|']);
        (!complex).then(|| start..start + raw.len())
    }

    /// A scalar written over another, with the quoting the other had.
    fn scalar_like(&self, span: &Range<usize>, value: &Data) -> Option<String> {
        if matches!(value, Data::List(_) | Data::Map(_)) {
            return None;
        }
        let old = &self.yaml[span.clone()];
        let written = emit::flow(value);
        Some(match value {
            Data::Text(text) if old.starts_with('"') => crate::root_header::quote(text),
            Data::Text(text) if old.starts_with('\'') && !text.chars().any(char::is_control) => {
                format!("'{}'", text.replace('\'', "''"))
            }
            _ => written,
        })
    }

    fn rewrite_flow(&self, node: &MarkedYaml<'_>, value: &Data) -> Option<String> {
        let from = self.byte(node)?;
        let to = from + flow_len(&self.yaml[from..])?;
        Some(format!(
            "{}{}{}",
            &self.yaml[..from],
            emit::flow(value),
            &self.yaml[to..]
        ))
    }

    fn insert(
        &self,
        node: &MarkedYaml<'_>,
        data: &Data,
        entry: Option<Entry>,
        path: &[Step],
        value: Option<&Data>,
    ) -> Option<String> {
        let (step, rest) = path.split_first()?;
        let added = changed(&Data::Null, rest, value)?;
        let column = self
            .column_of_children(node)
            .or(entry.map(|e| e.column + 2))?;
        let (head, after) = match step {
            Step::Key(name) => (format!("{name}:"), entry.map(|e| e.end)),
            Step::Index(index) if *index == data.items().len() => {
                ("-".to_owned(), entry.map(|e| e.end))
            }
            Step::Index(_) => return None,
        };
        let after = after.unwrap_or_else(|| self.last_content_line());
        let at = self.lines.get(after.checked_sub(1)?)?.end;
        let mut before = self.yaml[..at].to_owned();
        if !before.ends_with('\n') {
            before.push_str(self.eol);
        }
        let written = self.block(&emit::entry(&head, column, &added));
        Some(format!("{before}{written}{}", &self.yaml[at..]))
    }

    fn last_content_line(&self) -> usize {
        (0..self.lines.len())
            .rev()
            .find(|line| {
                let text = self.text(*line).trim_start();
                !text.is_empty() && !text.starts_with('#')
            })
            .map_or(self.lines.len(), |line| line + 1)
    }

    fn column_of_children(&self, node: &MarkedYaml<'_>) -> Option<usize> {
        let at = match &node.data {
            YamlData::Mapping(entries) => self.byte(entries.keys().next()?)?,
            YamlData::Sequence(items) => {
                return Some(self.dash(self.byte(items.first()?)?)?.1);
            }
            _ => return None,
        };
        Some(at - self.lines.get(self.line_of(at))?.start)
    }

    /// Takes an entry out. The last one leaves an empty collection; the first key of an item hands
    /// the dash to the next one.
    fn cut(
        &self,
        node: &MarkedYaml<'_>,
        data: &Data,
        holder: Option<Entry>,
        entry: Entry,
    ) -> Option<String> {
        let count = match &node.data {
            YamlData::Sequence(items) => items.len(),
            YamlData::Mapping(entries) => entries.len(),
            _ => return None,
        };
        if count == 1
            && let Some(holder) = holder
        {
            let empty = match data {
                Data::List(_) => Data::List(Vec::new()),
                _ => Data::Map(Vec::new()),
            };
            return self.rewrite_entry(holder, &empty);
        }
        let (before, _) = self.head(entry)?;
        if before.trim() == "-" {
            return self.cut_first_key(before, entry);
        }
        let comments = self.comments(entry);
        self.splice_lines(entry, &comments)
    }

    fn cut_first_key(&self, before: &str, entry: Entry) -> Option<String> {
        let mut kept = self.comments(entry);
        let next = (entry.end..self.lines.len()).find(|line| {
            let text = self.text(*line).trim_start();
            !text.is_empty() && !text.starts_with('#')
        })?;
        kept.extend((entry.end..next).map(|line| self.text(line).to_owned()));
        kept.push(format!("{before}{}", self.text(next).trim_start()));
        self.splice_lines(
            Entry {
                end: next + 1,
                ..entry
            },
            &kept,
        )
    }
}

/// The length of the flow collection `text` opens with, brackets inside quotes left alone.
fn flow_len(text: &str) -> Option<usize> {
    let mut depth = 0_u32;
    let mut skip_to = 0;
    for (at, c) in text.char_indices() {
        if at < skip_to {
            continue;
        }
        match c {
            '"' | '\'' if opens_a_scalar(&text[..at]) => skip_to = at + quoted_len(&text[at..])?,
            '[' | '{' => depth += 1,
            ']' | '}' => {
                depth = depth.checked_sub(1)?;
                if depth == 0 {
                    return Some(at + 1);
                }
            }
            _ => {}
        }
    }
    None
}

/// The length of the quoted scalar `text` opens with.
fn quoted_len(text: &str) -> Option<usize> {
    let open = text.chars().next()?;
    let mut escaped = false;
    for (at, c) in text.char_indices().skip(1) {
        if !escaped && c == open {
            return Some(at + 1);
        }
        escaped = open == '"' && c == '\\' && !escaped;
    }
    None
}

fn opens_a_scalar(before: &str) -> bool {
    before.trim_end().ends_with(['[', '{', ',', ':'])
}
