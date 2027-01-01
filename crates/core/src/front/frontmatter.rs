//! The front matter of a file: where it starts and ends, and how a value of it is read and written.
//!
//! An edit keeps every byte it was not asked to change. Which one to write with:
//!
//! - a top-level key that holds one word or one day: `with_token`; one line of free text: `with_text`;
//! - the header of a root (a file of the tree with a `type`), its names, lists and records:
//!   `RootHeader`. It takes only fences that are exactly `---`, as OKF asks, where [`split`] and the
//!   setters here also accept trailing blanks and a closing `...`;
//! - nested data of any shape: `front_data`;
//! - publishing marks its two lines itself, in `publish`, so that a file whose YAML does not read can
//!   still be marked.

mod set;

use std::fmt::Write;
use std::iter::Peekable;
use std::str::CharIndices;

use saphyr::{LoadableYamlNode, Yaml};

use crate::base::lines::{Line, lines};

pub use set::with_text;
pub(crate) use set::{with_order, with_token, with_value};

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
        .find(|line| is_closing(&text[line.start..line.content_end]))
        .map_or(0, |line| line.end)
}

/// A second front matter at the top of a body, after at most blank lines: the front matter of a file
/// that was itself brought in from a file with front matter of its own. Only a block whose lines are a
/// YAML mapping counts, so a thematic break and the prose under it are not mistaken for one. Gives the
/// front matter with both `---` lines, and what follows it.
#[must_use]
pub fn extra_front(text: &str) -> Option<(&str, &str)> {
    let all = lines(text);
    let skipped = all
        .iter()
        .take_while(|line| text[line.start..line.content_end].trim().is_empty())
        .last()
        .map_or(0, |line| line.end);
    let rest = &text[skipped..];
    let end = front_matter_len(rest);
    if end == 0 {
        return None;
    }
    let front = &rest[..end];
    let yaml = yaml_between_fences(front)?;
    let documents = Yaml::load_from_str(yaml).ok()?;
    let is_mapping = match documents.as_slice() {
        [] => true,
        [one] => one.is_mapping(),
        _ => false,
    };
    is_mapping.then(|| (front, &rest[end..]))
}

/// How many bytes at the top of a text are front matter: the byte order mark, the first front matter
/// and any more that follow it (see [`extra_front`]).
#[must_use]
pub fn leading_len(text: &str) -> usize {
    let parts = split(text);
    let mut end = parts.bom.len() + parts.front.len();
    while let Some((_, rest)) = extra_front(&text[end..]) {
        end = text.len() - rest.len();
    }
    end
}

/// Whether a line of a front matter is not part of the value above it: a key, whether or not the app can read
/// its name, is neither blank, nor indented, nor an item of a list, nor the end of one.
fn starts_a_key(line: &str) -> bool {
    !line.trim().is_empty() && !line.starts_with([' ', '\t', '-', ']', '}'])
}

/// Writes after `out` the lines of the source's front matter whose key Vivarium does not set, each with its
/// line ending, or with `eol` when it had none.
fn push_kept(out: &mut String, source: &str, inner: &[Line], (taken, eol): (&[String], &str)) {
    let mut keep = true;
    for line in inner {
        let content = &source[line.start..line.content_end];
        // A comment neither ends nor continues a key, and it is the author's: it stays.
        let comment = content.starts_with('#');
        if !comment && starts_a_key(content) {
            keep = key_value(content).is_none_or(|(name, _)| !taken.contains(&name));
        }
        if keep || comment {
            out.push_str(content);
            let ending = &source[line.content_end..line.end];
            out.push_str(if ending.ends_with('\n') { ending } else { eol });
        }
    }
}

/// Folds the front matter a source file had of its own into the front matter Vivarium makes, both with
/// their `---` lines, and gives the one front matter. Vivarium's keys win: the source's `type` and any
/// other key Vivarium sets are dropped. The source's other keys follow Vivarium's, in the order and with
/// the bytes the source gave them, so a `title` the source has stands when Vivarium sets none.
#[must_use]
pub(crate) fn fold_front(front: &str, source: &str) -> String {
    let ours = lines(front);
    let theirs = lines(source);
    let Some(closing) = ours
        .iter()
        .skip(1)
        .find(|line| is_closing(&front[line.start..line.content_end]))
    else {
        return front.to_owned();
    };
    let taken: Vec<String> = ours
        .iter()
        .filter_map(|line| key_value(&front[line.start..line.content_end]).map(|(name, _)| name))
        .collect();
    let eol = eol_of(front);
    let inner = match theirs.as_slice() {
        [_, middle @ .., last] if is_closing(&source[last.start..last.content_end]) => middle,
        [_, middle @ ..] => middle,
        [] => &[],
    };
    let mut out = front[..closing.start].to_owned();
    push_kept(&mut out, source, inner, (&taken, eol));
    out.push_str(&front[closing.start..]);
    out
}

/// `file`, which starts with its own front matter, with the front matter `source` had folded into it
/// (see [`fold_front`]). A file with no front matter is returned as it is.
#[must_use]
pub fn adopt_front(file: &str, source: &str) -> String {
    let parts = split(file);
    if parts.front.is_empty() || source.is_empty() {
        return file.to_owned();
    }
    format!(
        "{}{}{}",
        parts.bom,
        fold_front(parts.front, source),
        parts.body
    )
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
        if is_closing(line) {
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

/// The value of the top-level scalar `key`, read with YAML's full syntax when it is not on its own
/// line: a folded or literal block (`status: >-` with the word below), a value on the next line or one
/// behind an anchor or a tag. A plain line is read as [`field`] reads it.
#[must_use]
pub(crate) fn scalar_field(front: &str, key: &str) -> Option<String> {
    let line = field(front, key)?;
    let complex = line.is_empty() || line.starts_with(['|', '>', '&', '!']);
    if !complex {
        return Some(line);
    }
    yaml_text(front, key).map(|text| text.trim().to_owned())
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

/// Where each character of a YAML text starts, and where the text ends: the parser counts characters and
/// the splices count bytes.
pub(crate) fn char_offsets(yaml: &str) -> Vec<usize> {
    yaml.char_indices()
        .map(|(at, _)| at)
        .chain([yaml.len()])
        .collect()
}

/// How many bytes the value `raw` opens with takes, when it is a scalar written on one line, quotes
/// included: not an anchor, an alias, a tag or a block, which a splice cannot write over.
pub(crate) fn one_line_scalar(raw: &str) -> Option<usize> {
    let source = if raw.starts_with(['"', '\'']) {
        scalar(raw).1
    } else {
        raw
    };
    let complex = source.is_empty()
        || source.contains(['\n', '\r'])
        || source.starts_with(['&', '*', '!', '>', '|']);
    (!complex).then_some(source.len())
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_second_front_matter_is_a_block_that_is_a_yaml_mapping_after_blank_lines() {
        let text = "\n\n---\ntype: A\n---\nBody\n";
        assert_eq!(extra_front(text), Some(("---\ntype: A\n---\n", "Body\n")));
        assert_eq!(extra_front("---\n---\nBody"), Some(("---\n---\n", "Body")));
        assert_eq!(extra_front("---\nUna línea\n---\nBody"), None);
        assert_eq!(extra_front("Texto\n---\ntype: A\n---\n"), None);
        assert_eq!(extra_front("---\ntype: A\n"), None);
    }

    #[test]
    fn the_leading_front_matter_counts_every_block_at_the_top() {
        let text = "\u{feff}---\na: 1\n---\n\n---\nb: 2\n---\n# H\n";
        assert_eq!(&text[leading_len(text)..], "# H\n");
        assert_eq!(leading_len("# H\n"), 0);
    }

    #[test]
    fn vivariums_keys_win_and_the_others_follow_in_their_order() {
        let ours = "---\ntype: Outline\n---\n";
        let source = "---\nzeta: 1\ntype: Escaleta\ntitle: \"E\"\nalpha:\n  - x\n  - y\n---\n";
        assert_eq!(
            fold_front(ours, source),
            "---\ntype: Outline\nzeta: 1\ntitle: \"E\"\nalpha:\n  - x\n  - y\n---\n"
        );
        let titled = "---\ntype: Outline\ntitle: Ours\n---\n";
        assert_eq!(
            fold_front(titled, source),
            "---\ntype: Outline\ntitle: Ours\nzeta: 1\nalpha:\n  - x\n  - y\n---\n"
        );
    }

    #[test]
    fn a_front_matter_with_windows_line_endings_keeps_its_bytes() {
        let ours = "---\r\ntype: Outline\r\n---\r\n";
        let source = "---\r\ntype: X\r\nowner: \"ana\"  # yo\r\n---\r\n";
        assert_eq!(
            fold_front(ours, source),
            "---\r\ntype: Outline\r\nowner: \"ana\"  # yo\r\n---\r\n"
        );
    }

    #[test]
    fn a_key_the_app_cannot_name_is_not_a_line_of_the_dropped_key_above_it() {
        let ours = "---\ntype: V\n---\n";
        let source = "---\ntype: nota\ntítulo: La marea\nfecha de inicio: hoy\ntype: [a,\n  b\n]\n# de Lena\ntype:\n# cuál\n  - otra\n- y otra\n\naño: 2\n---\n";
        assert_eq!(
            fold_front(ours, source),
            "---\ntype: V\ntítulo: La marea\nfecha de inicio: hoy\n# de Lena\n# cuál\naño: 2\n---\n"
        );
    }

    #[test]
    fn a_file_with_no_front_matter_adopts_nothing() {
        assert_eq!(adopt_front("# H\n", "---\na: b\n---\n"), "# H\n");
        assert_eq!(
            adopt_front("---\ntype: V\n---\n\n# H\n", "---\na: b\n---\n"),
            "---\ntype: V\na: b\n---\n\n# H\n"
        );
    }
}
