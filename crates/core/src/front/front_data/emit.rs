//! How a value is written in YAML: plain when that reads back as the same string, quoted otherwise.

use super::{Data, parse};
use crate::front::frontmatter::quote;

/// A scalar or a flow collection, on one line.
pub(super) fn flow(value: &Data) -> String {
    match value {
        Data::Text(text) => word(text, true),
        Data::List(items) if items.is_empty() => "[]".to_owned(),
        Data::List(items) => format!("[{}]", join(items.iter().map(flow))),
        Data::Map(entries) if entries.is_empty() => "{}".to_owned(),
        Data::Map(entries) => format!("{{ {} }}", join(entries.iter().map(pair))),
        other => bare(other),
    }
}

/// Nothing, a flag or a number.
fn bare(value: &Data) -> String {
    match value {
        Data::Bool(flag) => flag.to_string(),
        Data::Int(number) => number.to_string(),
        Data::Float(number) => number.clone(),
        _ => "null".to_owned(),
    }
}

fn pair((key, value): &(String, Data)) -> String {
    format!("{}: {}", word(key, true), flow(value))
}

fn join(items: impl Iterator<Item = String>) -> String {
    items.collect::<Vec<_>>().join(", ")
}

/// A string as a scalar, in a block or inside a flow collection.
fn word(text: &str, in_flow: bool) -> String {
    let probe = if in_flow {
        format!("k: [{text}]")
    } else {
        format!("k: {text}")
    };
    let value = if in_flow {
        Data::List(vec![Data::text(text)])
    } else {
        Data::text(text)
    };
    let plain = !text.is_empty()
        && !text.chars().any(char::is_control)
        && parse(&probe) == Some(Data::Map(vec![("k".to_owned(), value)]));
    if plain { text.to_owned() } else { quote(text) }
}

/// Whether a string is written as a `|-` block, which keeps its lines as lines.
fn is_literal(text: &str) -> bool {
    text.contains('\n')
        && !text.ends_with('\n')
        && !text.starts_with([' ', '\n'])
        && !text
            .chars()
            .any(|c| c.is_control() && !matches!(c, '\n' | '\t'))
        && text.lines().all(|line| line == line.trim_end())
}

/// The lines that follow `head` (`key:` or `-`) to write `value`, for an entry at column `column`.
/// The first line carries the head; the rest are indented under it.
pub(super) fn entry(head: &str, column: usize, value: &Data) -> Vec<String> {
    let pad = " ".repeat(column);
    let first = format!("{pad}{head}");
    match value {
        Data::Text(text) if is_literal(text) => {
            let inner = " ".repeat(column + 2);
            let lines = text.lines().map(|line| {
                if line.is_empty() {
                    String::new()
                } else {
                    format!("{inner}{line}")
                }
            });
            std::iter::once(format!("{first} |-"))
                .chain(lines)
                .collect()
        }
        Data::Text(text) => vec![format!("{first} {}", word(text, false))],
        Data::Map(entries) if !entries.is_empty() => mapping(&first, column, head, entries),
        Data::List(items) if !items.is_empty() => sequence(&first, column, head, items),
        other => vec![format!("{first} {}", flow(other))],
    }
}

fn mapping(first: &str, column: usize, head: &str, entries: &[(String, Data)]) -> Vec<String> {
    let mut lines: Vec<String> = entries
        .iter()
        .flat_map(|(key, value)| entry(&format!("{}:", word(key, false)), column + 2, value))
        .collect();
    // In a sequence the first key sits on the line of the dash.
    if head == "-" {
        if let Some(line) = lines.first_mut() {
            *line = format!("{first} {}", line.trim_start());
        }
    } else {
        lines.insert(0, first.to_owned());
    }
    lines
}

fn sequence(first: &str, column: usize, head: &str, items: &[Data]) -> Vec<String> {
    // A list of scalars stays on its line, as the author writes `[a, b]`.
    let scalars = items
        .iter()
        .all(|item| !matches!(item, Data::List(_) | Data::Map(_)));
    let long = items.iter().any(|item| match item {
        Data::Text(text) => text.contains('\n') || text.len() > 40 || text.contains('/'),
        _ => false,
    });
    if scalars && !long || head == "-" {
        return vec![format!("{first} {}", flow(&Data::List(items.to_vec())))];
    }
    std::iter::once(first.to_owned())
        .chain(items.iter().flat_map(|item| entry("-", column + 2, item)))
        .collect()
}
