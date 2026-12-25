//! The planned delivery date of a branch, in its own front matter.
//!
//! Only the date's YAML entry changes. The parser locates its full value, including any
//! continuation lines, and the original source supplies all surrounding bytes.

use saphyr::{LoadableYamlNode, MarkedYaml, Marker, SafelyIndex, Yaml};

use crate::frontmatter::{eol_of, key_value, scalar, split, yaml_between_fences, yaml_text};
use crate::lines::{Line, lines};

/// The key that holds the day a branch is planned to be delivered.
pub const PLANNED: &str = "x-vivarium-planned";

/// Sets or removes the planned date without serializing the surrounding front matter.
/// Returns `None` if there is no YAML mapping to edit or the splice would leave invalid YAML.
#[must_use]
pub fn with_planned(source: &str, date: Option<&str>) -> Option<String> {
    with_value(source, PLANNED, date)
}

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

/// Whether `text` is a calendar day written as `YYYY-MM-DD`, and a day that exists.
#[must_use]
pub fn is_iso_date(text: &str) -> bool {
    let mut parts = text.split('-');
    let (Some(year), Some(month), Some(day), None) =
        (parts.next(), parts.next(), parts.next(), parts.next())
    else {
        return false;
    };
    let digits = |part: &str, width: usize| {
        part.len() == width && part.bytes().all(|byte| byte.is_ascii_digit())
    };
    if !digits(year, 4) || !digits(month, 2) || !digits(day, 2) {
        return false;
    }
    let (Ok(year), Ok(month), Ok(day)) = (
        year.parse::<u32>(),
        month.parse::<u32>(),
        day.parse::<u32>(),
    ) else {
        return false;
    };
    year > 0 && (1..=12).contains(&month) && (1..=days_in_month(year, month)).contains(&day)
}

fn days_in_month(year: u32, month: u32) -> u32 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if (year.is_multiple_of(4) && !year.is_multiple_of(100)) || year.is_multiple_of(400) => {
            29
        }
        2 => 28,
        _ => 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PART: &str = "---\ntype: Branch\nstatus: draft\nx-vivarium-order: 2\n---\n\nProse.\n";

    /// The source with the date set, or a text that says the part was left alone when it has no front matter.
    fn planned(source: &str, date: Option<&str>) -> String {
        with_planned(source, date).unwrap_or_else(|| format!("<nothing written in {source:?}>"))
    }

    #[test]
    fn sets_the_line_before_the_closing_fence_and_keeps_every_other_byte() {
        assert_eq!(
            planned(PART, Some("2026-12-12")),
            "---\ntype: Branch\nstatus: draft\nx-vivarium-order: 2\nx-vivarium-planned: \"2026-12-12\"\n---\n\nProse.\n"
        );
    }

    #[test]
    fn replaces_a_date_that_is_there_and_keeps_its_place_and_comment() {
        let source =
            "---\nx-vivarium-planned: 2026-12-05  # la primera idea\nstatus: draft\n---\nProse\n";
        assert_eq!(
            planned(source, Some("2026-12-12")),
            "---\nx-vivarium-planned: 2026-12-12  # la primera idea\nstatus: draft\n---\nProse\n"
        );
    }

    #[test]
    fn replaces_or_clears_the_whole_block_value_and_preserves_surrounding_bytes() {
        for (indicator, properties) in [(">-", ""), ("|2-", ""), ("!!str >-", "!!str ")] {
            let source = format!(
                "\u{feff}---\r\ntitle: Marea 🌊\r\nx-vivarium-planned: {indicator} # from outline\r\n  2026-12-05\r\n\r\n# Keep this\r\nstatus: draft\r\n---\r\nProse"
            );
            assert_eq!(
                crate::frontmatter::yaml_text(split(&source).front, PLANNED).as_deref(),
                Some("2026-12-05")
            );
            assert_eq!(
                planned(&source, Some("2026-12-12")),
                format!(
                    "\u{feff}---\r\ntitle: Marea 🌊\r\nx-vivarium-planned: {properties}2026-12-12 # from outline\r\n\r\n# Keep this\r\nstatus: draft\r\n---\r\nProse"
                )
            );
            assert_eq!(
                planned(&source, None),
                "\u{feff}---\r\ntitle: Marea 🌊\r\n # from outline\r\n\r\n# Keep this\r\nstatus: draft\r\n---\r\nProse"
            );
        }
    }

    #[test]
    fn replaces_a_quoted_scalar_continued_on_another_line() {
        let source =
            "---\nx-vivarium-planned: \"2026-\\\n  12-05\" # outline\nstatus: draft\n---\n";
        assert_eq!(
            planned(source, Some("2026-12-12")),
            "---\nx-vivarium-planned: \"2026-12-12\" # outline\nstatus: draft\n---\n"
        );
    }

    #[test]
    fn fills_an_empty_entry_without_eating_its_comment() {
        let source = "---\nx-vivarium-planned: # outline\nstatus: draft\n---\n";
        assert_eq!(
            planned(source, Some("2026-12-12")),
            "---\nx-vivarium-planned: 2026-12-12 # outline\nstatus: draft\n---\n"
        );
    }

    #[test]
    fn keeps_a_quoted_key_and_a_quoted_value_as_they_are_written() {
        let source = "---\n\"x-vivarium-planned\": '2026-12-05'\n---\nProse\n";
        assert_eq!(
            planned(source, Some("2026-12-12")),
            "---\n\"x-vivarium-planned\": '2026-12-12'\n---\nProse\n"
        );
    }

    #[test]
    fn clearing_the_date_removes_its_line_alone() {
        let source =
            "---\ntype: Branch\nx-vivarium-planned: 2026-12-12\nstatus: draft\n---\nProse\n";
        assert_eq!(
            planned(source, None),
            "---\ntype: Branch\nstatus: draft\n---\nProse\n"
        );
    }

    #[test]
    fn a_part_without_the_key_is_left_as_it_is() {
        assert_eq!(planned(PART, None), PART);
        assert_eq!(
            planned(&planned(PART, Some("2026-12-12")), Some("2026-12-12")),
            planned(PART, Some("2026-12-12")),
            "setting the same date twice adds no second line"
        );
    }

    #[test]
    fn a_nested_key_is_left_alone() {
        let source = "---\nx-otra: { x-vivarium-planned: 2026-12-05 }\n---\nProse\n";
        assert_eq!(
            planned(source, Some("2026-12-12")),
            "---\nx-otra: { x-vivarium-planned: 2026-12-05 }\nx-vivarium-planned: \"2026-12-12\"\n---\nProse\n"
        );
    }

    #[test]
    fn sets_the_date_in_a_file_with_crlf_endings_and_a_byte_order_mark() {
        let source = "\u{feff}---\r\ntype: Branch\r\n---\r\nProse\r\n";
        assert_eq!(
            planned(source, Some("2026-12-12")),
            "\u{feff}---\r\ntype: Branch\r\nx-vivarium-planned: \"2026-12-12\"\r\n---\r\nProse\r\n"
        );
    }

    #[test]
    fn a_file_without_front_matter_holds_no_planned_date() {
        assert_eq!(with_planned("Prose only.\n", Some("2026-12-12")), None);
    }

    #[test]
    fn knows_the_days_that_exist() {
        for date in [
            "2026-12-12",
            "2024-02-29",
            "2000-02-29",
            "2026-01-01",
            "2026-12-31",
        ] {
            assert!(is_iso_date(date), "{date} is a day");
        }
        for date in [
            "0000-01-01",
            "2026-13-01",
            "2026-00-10",
            "2026-02-29",
            "1900-02-29",
            "2026-04-31",
            "2026-12-1",
            "2026-12-121",
            "12-12-2026",
            "2026/12/12",
            "2026-12-12 ",
            "ayer",
            "",
        ] {
            assert!(!is_iso_date(date), "{date} is not a day");
        }
    }
}
