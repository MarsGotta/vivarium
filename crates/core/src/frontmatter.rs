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
            return Some(scalar(value));
        }
    }
    None
}

fn key_value(line: &str) -> Option<(String, &str)> {
    if line.starts_with([' ', '\t', '#', '-']) {
        return None;
    }
    if let Some(quote) = line.chars().next().filter(|c| matches!(c, '"' | '\'')) {
        let (name, rest) = quoted(&line[1..], quote);
        return Some((name, rest.trim_start().strip_prefix(':')?.trim()));
    }
    let (name, value) = line.split_once(':')?;
    let name = name.trim_end();
    let valid = !name.is_empty()
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'));
    valid.then_some((name.to_owned(), value.trim()))
}

fn scalar(value: &str) -> String {
    for quote in ['"', '\''] {
        if let Some(inner) = value.strip_prefix(quote) {
            return quoted(inner, quote).0;
        }
    }
    match value.find(" #") {
        Some(at) => value[..at].trim_end().to_owned(),
        None => value.to_owned(),
    }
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
            out.extend(chars.next().map(|(_, escaped)| escaped));
        } else {
            out.push(c);
        }
    }
    (out, "")
}
