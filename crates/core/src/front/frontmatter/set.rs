//! A top-level key of a header set or removed: the YAML parser locates the whole value, continuation
//! lines included, and the source gives every other byte.

use saphyr::{LoadableYamlNode, MarkedYaml, Marker, SafelyIndex, Yaml};

use super::{eol_of, key_value, scalar, split, yaml_between_fences, yaml_text};
use crate::base::lines::{Line, lines};

/// Splices a numeric order into a branch header while keeping the surrounding source.
pub(crate) fn with_order(source: &str, order: u32) -> Option<String> {
    with_value(source, "x-vivarium-order", Some(&order.to_string()))
}

/// Sets or removes a top-level key whose value is a plain word or a day, keeping everything else.
pub(crate) fn with_token(source: &str, key: &str, value: Option<&str>) -> Option<String> {
    if !value.is_none_or(|value| {
        value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-')
    }) {
        return None;
    }
    with_value(source, key, value)
}

/// Sets or removes a top-level key that holds free text, written as a double-quoted YAML string.
/// A key that was there is removed first and the new one goes last, so no old quoting is reused.
#[must_use]
pub fn with_text(source: &str, key: &str, value: Option<&str>) -> Option<String> {
    let removed = with_value(source, key, None)?;
    let Some(value) = value else {
        return Some(removed);
    };
    if value.chars().any(char::is_control) {
        return None;
    }
    let parts = split(&removed);
    let yaml = yaml_between_fences(parts.front)?;
    let ending = eol_of(parts.front);
    let escaped = value.replace('\\', "\\\\").replace('"', "\\\"");
    let start = parts.front.find('\n')? + 1;
    let end = start + yaml.len();
    let separator = if yaml.is_empty() || yaml.ends_with('\n') {
        ""
    } else {
        ending
    };
    let updated = format!(
        "{}{}{yaml}{separator}{key}: \"{escaped}\"{ending}{}{}",
        parts.bom,
        &parts.front[..start],
        &parts.front[end..],
        parts.body
    );
    (yaml_text(split(&updated).front, key).as_deref() == Some(value)).then_some(updated)
}

/// Sets or removes a top-level key whose value is one word or one day, splicing only its own entry. A key that
/// was not there is written last, double-quoted. `None` when there is no YAML mapping to edit or the splice
/// would not read back.
pub(crate) fn with_value(source: &str, key: &str, value: Option<&str>) -> Option<String> {
    let parts = split(source);
    let yaml = yaml_between_fences(parts.front)?;
    let updated = rewrite(yaml, key, value, eol_of(parts.front))?;
    if updated != yaml && !has_value(&updated, key, value) {
        return None;
    }
    let start = parts.front.find('\n')? + 1;
    let end = start + yaml.len();
    Some(format!(
        "{}{}{updated}{}{}",
        parts.bom,
        &parts.front[..start],
        &parts.front[end..],
        parts.body
    ))
}

fn rewrite(yaml: &str, key: &str, value: Option<&str>, ending: &str) -> Option<String> {
    let documents = MarkedYaml::load_from_str(yaml).ok()?;
    let [mapping] = documents.as_slice() else {
        return None;
    };
    let entry = mapping
        .data
        .as_mapping()?
        .iter()
        .find(|(node, _)| node.data.as_str() == Some(key));
    match (entry, value) {
        (Some((_, node)), Some(value)) if node.data.as_str() == Some(value) => {
            Some(yaml.to_owned())
        }
        (Some((key, node)), value) => splice_entry(yaml, key, node, value),
        (None, Some(value)) => Some(format!("{yaml}{key}: \"{value}\"{ending}")),
        (None, None) => Some(yaml.to_owned()),
    }
}

fn has_value(yaml: &str, key: &str, value: Option<&str>) -> bool {
    let Ok(documents) = Yaml::load_from_str(yaml) else {
        return false;
    };
    let field = documents.first().and_then(|doc| doc.get(key));
    match value {
        Some(value) => field.is_some_and(|field| {
            field.as_str() == Some(value)
                || field.as_integer().is_some_and(|n| n.to_string() == value)
        }),
        None => field.is_none(),
    }
}

fn offset(yaml: &str, lines: &[Line], mark: Marker) -> Option<usize> {
    let index = mark.line().checked_sub(1)?;
    if index == lines.len() && mark.col() == 0 {
        return Some(yaml.len());
    }
    let line = lines.get(index)?;
    yaml[line.start..line.content_end]
        .char_indices()
        .map(|(byte, _)| line.start + byte)
        .chain([line.content_end])
        .nth(mark.col())
}

fn splice_entry(
    yaml: &str,
    key: &MarkedYaml<'_>,
    value: &MarkedYaml<'_>,
    date: Option<&str>,
) -> Option<String> {
    let all = lines(yaml);
    let line = all.get(key.span.start.line().checked_sub(1)?)?;
    // The branch format uses top-level block keys. In a flow map a key can share its line
    // with another entry, so the line splice is only used for a block key.
    let (_, rest) = key_value(&yaml[line.start..line.content_end])?;
    if value.span.is_empty() {
        let start = line.content_end - rest.len();
        return Some(splice_empty(yaml, line.start, start, date));
    }
    let end = offset(yaml, &all, value.span.end)?;
    if let Some(marker) = block_indicator(rest) {
        let start = line.content_end - rest.len() + marker;
        return splice_block(yaml, line.start, start, end.max(line.end), date);
    }
    let start = after_properties(yaml, offset(yaml, &all, value.span.start)?, end);
    Some(splice_inline(yaml, line.start, start, end, date))
}

/// Where the scalar itself starts: past an anchor (`&day`) or a tag (`!!str`) the scanner counts as
/// part of the node. Anchors stay in the file, since an alias elsewhere may point to them.
fn after_properties(yaml: &str, mut start: usize, end: usize) -> usize {
    while yaml[start..end].starts_with(['&', '!']) {
        let Some(gap) = yaml[start..end].find([' ', '\t']) else {
            break;
        };
        let next = start + gap;
        start =
            next + (yaml[next..end].len() - yaml[next..end].trim_start_matches([' ', '\t']).len());
    }
    start
}

fn block_indicator(rest: &str) -> Option<usize> {
    let mut node = rest.trim_start();
    while node.starts_with(['!', '&']) {
        node = node[node.find(char::is_whitespace)?..].trim_start();
    }
    node.starts_with(['>', '|'])
        .then_some(rest.len() - node.len())
}

fn splice_empty(yaml: &str, entry: usize, start: usize, date: Option<&str>) -> String {
    match date {
        Some(date) => format!("{} {date}{}", &yaml[..start], &yaml[start..]),
        None => splice_inline(yaml, entry, start, start, None),
    }
}

fn splice_inline(yaml: &str, entry: usize, start: usize, end: usize, date: Option<&str>) -> String {
    let end = if yaml[start..].starts_with(['"', '\'']) {
        // The scanner's end marker for a quoted node can include separation and a comment.
        start + scalar(&yaml[start..]).1.len()
    } else {
        end
    };
    let line_end = yaml[end..].find('\n').map_or(yaml.len(), |at| end + at + 1);
    let tail = &yaml[end..line_end];
    if let Some(date) = date {
        let quote = yaml[start..end]
            .chars()
            .next()
            .filter(|c| matches!(c, '\'' | '"'));
        let quote = quote.map_or("", |c| if c == '\'' { "'" } else { "\"" });
        return format!("{}{quote}{date}{quote}{}", &yaml[..start], &yaml[end..]);
    }
    let comment = if tail.trim_start().starts_with('#') {
        tail
    } else {
        ""
    };
    format!("{}{comment}{}", &yaml[..entry], &yaml[line_end..])
}

fn splice_block(
    yaml: &str,
    entry: usize,
    start: usize,
    end: usize,
    date: Option<&str>,
) -> Option<String> {
    let header = lines(&yaml[start..end]).first()?.clone();
    let line_end = start + header.end;
    let marker_end = yaml[start..line_end]
        .find(char::is_whitespace)
        .map_or(line_end, |at| start + at);
    // The parser consumes the trailing blank lines while looking for the next key. Keep them.
    let content_end = lines(&yaml[line_end..end])
        .into_iter()
        .rfind(|line| {
            !yaml[line_end + line.start..line_end + line.content_end]
                .trim()
                .is_empty()
        })
        .map_or(line_end, |line| line_end + line.end);
    let tail = &yaml[marker_end..line_end];
    let (prefix, replacement, tail) = match date {
        Some(date) => (&yaml[..start], date, tail),
        None if tail.trim_start().starts_with('#') => (&yaml[..entry], "", tail),
        None => (&yaml[..entry], "", ""),
    };
    Some(format!(
        "{prefix}{replacement}{tail}{}",
        &yaml[content_end..]
    ))
}
