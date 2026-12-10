use std::iter::Peekable;
use std::str::CharIndices;

use saphyr::{LoadableYamlNode, Yaml};

use crate::lines::lines;

/// A branch file cut into its three parts, which together are every byte of the file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Split<'a> {
    /// The byte order mark, or nothing.
    pub bom: &'a str,
    /// The front matter with both `---` lines and the line ending after the closing one, or nothing.
    pub front: &'a str,
    /// What follows the front matter.
    pub body: &'a str,
}

/// Cuts a file into its byte order mark, its front matter and its body, without changing a byte.
#[must_use]
pub fn split(source: &str) -> Split<'_> {
    let (bom, rest) = match source.strip_prefix('\u{feff}') {
        Some(rest) => (&source[..source.len() - rest.len()], rest),
        None => ("", source),
    };
    let end = front_matter_len(rest);
    Split {
        bom,
        front: &rest[..end],
        body: &rest[end..],
    }
}

fn front_matter_len(text: &str) -> usize {
    let all = lines(text);
    let Some(first) = all.first() else { return 0 };
    if text[first.start..first.content_end].trim_end() != "---" {
        return 0;
    }
    all.iter()
        .skip(1)
        .find(|line| matches!(text[line.start..line.content_end].trim_end(), "---" | "..."))
        .map_or(0, |line| line.end)
}

/// A front matter string read with YAML's full scalar syntax, including folded and literal values.
#[must_use]
pub fn yaml_text(front: &str, key: &str) -> Option<String> {
    let yaml = yaml_between_fences(front)?;
    let documents = Yaml::load_from_str(yaml).ok()?;
    let [mapping] = documents.as_slice() else {
        return None;
    };
    mapping.as_mapping_get(key)?.as_str().map(str::to_owned)
}

pub(crate) fn yaml_between_fences(front: &str) -> Option<&str> {
    let start = front.find('\n')? + 1;
    let end = front.trim_end_matches(['\r', '\n']).rfind('\n')? + 1;
    front.get(start..end)
}

/// The value of the top-level scalar `key` in a front matter, without quotes or trailing comment.
///
/// Only what the app reads is read: keys that hold a plain or quoted value on their own line, where
/// the key may be quoted too, as YAML allows. The front matter itself is never rewritten from what
/// this returns.
#[must_use]
pub fn field(front: &str, key: &str) -> Option<String> {
    let mut lines = front.lines();
    lines.next()?;
    for line in lines {
        if matches!(line.trim_end(), "---" | "...") {
            return None;
        }
        if let Some((name, value)) = key_value(line)
            && name == key
        {
            return Some(scalar(value).0);
        }
    }
    None
}

/// The decoded top-level key and the original text after its colon.
pub(crate) fn key_value(line: &str) -> Option<(String, &str)> {
    if line.starts_with([' ', '\t', '#', '-']) {
        return None;
    }
    if let Some(quote) = line.chars().next().filter(|c| matches!(c, '"' | '\'')) {
        let (name, rest) = quoted(&line[1..], quote);
        return Some((
            name,
            rest.trim_start_matches([' ', '\t']).strip_prefix(':')?,
        ));
    }
    let (name, value) = line.split_once(':')?;
    let name = name.trim_end();
    let valid = !name.is_empty()
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'));
    valid.then_some((name.to_owned(), value))
}

/// The decoded single-line value and the exact slice it occupied, including any quotes.
pub(crate) fn scalar(value: &str) -> (String, &str) {
    let value = value.trim_start_matches([' ', '\t']);
    for quote in ['"', '\''] {
        if let Some(inner) = value.strip_prefix(quote) {
            let (decoded, rest) = quoted(inner, quote);
            return (decoded, &value[..value.len() - rest.len()]);
        }
    }
    let end = value
        .match_indices('#')
        .find(|&(at, _)| at == 0 || value[..at].ends_with([' ', '\t']))
        .map_or(value.len(), |(at, _)| at);
    let source = value[..end].trim_end_matches([' ', '\t']);
    (source.to_owned(), source)
}

/// Whether the front matter holds the top-level key `key`.
pub(crate) fn holds(front: &str, key: &str) -> bool {
    front
        .lines()
        .any(|line| key_value(line).is_some_and(|(name, _)| name == key))
}

/// Whether a line of a front matter closes it.
pub(crate) fn is_closing(text: &str) -> bool {
    matches!(text.trim_end(), "---" | "...")
}

/// The line ending `text` uses, by the first one it holds.
pub(crate) fn eol_of(text: &str) -> &'static str {
    match text.find('\n') {
        Some(at) if at > 0 && text.as_bytes()[at - 1] == b'\r' => "\r\n",
        _ => "\n",
    }
}

/// Copies a front-matter line to `out`, changing only the value of the top-level key `key` to `value`:
/// the line keeps its place, the key's spelling, the quoting of its value and any comment after it.
/// A line that is not that key's is copied as it is.
pub(crate) fn push_value(out: &mut String, text: &str, key: &str, value: &str) {
    let Some((name, rest)) = key_value(text) else {
        out.push_str(text);
        return;
    };
    if name != key {
        out.push_str(text);
        return;
    }
    let (_, source) = scalar(rest);
    let colon_end = text.len() - rest.len();
    if source.is_empty() {
        out.push_str(&text[..colon_end]);
        out.push(' ');
        out.push_str(value);
        out.push_str(rest);
        return;
    }
    let start = colon_end + rest.len() - rest.trim_start_matches([' ', '\t']).len();
    out.push_str(&text[..start]);
    let quote = if source.starts_with(['"', '\'']) {
        &source[..1]
    } else {
        ""
    };
    out.push_str(quote);
    out.push_str(value);
    out.push_str(quote);
    out.push_str(&text[start + source.len()..]);
}

/// The text of a quoted scalar whose opening quote has been taken off, and what follows its closing quote.
fn quoted(inner: &str, quote: char) -> (String, &str) {
    let mut out = String::new();
    let mut chars = inner.char_indices().peekable();
    while let Some((at, c)) = chars.next() {
        if c == quote && quote == '\'' && chars.peek().is_some_and(|&(_, next)| next == '\'') {
            chars.next();
            out.push('\'');
        } else if c == quote {
            return (out, &inner[at + c.len_utf8()..]);
        } else if c == '\\' && quote == '"' {
            out.extend(escaped(&mut chars));
        } else {
            out.push(c);
        }
    }
    (out, "")
}

/// The character a YAML double-quoted escape names, with the backslash already read: `\n`, `\t`, `\"`,
/// `\x74`, `\u006c`, `\U0001F33F` and the rest of YAML's list. An escape that names nothing is kept as
/// the character after the backslash.
fn escaped(chars: &mut Peekable<CharIndices<'_>>) -> Option<char> {
    let (_, c) = chars.next()?;
    let digits = match c {
        'x' => 2,
        'u' => 4,
        'U' => 8,
        _ => return Some(simple_escape(c)),
    };
    let hex: String = (0..digits)
        .map_while(|_| {
            chars
                .next_if(|(_, d)| d.is_ascii_hexdigit())
                .map(|(_, d)| d)
        })
        .collect();
    let named = u32::from_str_radix(&hex, 16)
        .ok()
        .filter(|_| hex.len() == digits);
    named.and_then(char::from_u32).or(Some(c))
}

/// The one-letter escapes of YAML's double-quoted scalars and the characters they name.
const SIMPLE_ESCAPES: [(char, char); 14] = [
    ('0', '\0'),
    ('a', '\u{7}'),
    ('b', '\u{8}'),
    ('t', '\t'),
    ('\t', '\t'),
    ('n', '\n'),
    ('v', '\u{b}'),
    ('f', '\u{c}'),
    ('r', '\r'),
    ('e', '\u{1b}'),
    ('N', '\u{85}'),
    ('_', '\u{a0}'),
    ('L', '\u{2028}'),
    ('P', '\u{2029}'),
];

fn simple_escape(c: char) -> char {
    SIMPLE_ESCAPES
        .iter()
        .find(|(letter, _)| *letter == c)
        .map_or(c, |&(_, named)| named)
}
