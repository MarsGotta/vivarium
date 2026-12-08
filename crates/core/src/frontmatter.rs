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
/// Only what the app reads is read: keys that hold a plain or quoted value on their own line. The
/// front matter itself is never rewritten from what this returns.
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

fn key_value(line: &str) -> Option<(&str, &str)> {
    if line.starts_with([' ', '\t', '#', '-']) {
        return None;
    }
    let (name, value) = line.split_once(':')?;
    let name = name.trim_end();
    let valid = !name.is_empty()
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'));
    valid.then_some((name, value.trim()))
}

fn scalar(value: &str) -> String {
    if let Some(inner) = value.strip_prefix('"') {
        return quoted(inner, '"');
    }
    if let Some(inner) = value.strip_prefix('\'') {
        return quoted(inner, '\'');
    }
    match value.find(" #") {
        Some(at) => value[..at].trim_end().to_owned(),
        None => value.to_owned(),
    }
}

fn quoted(inner: &str, quote: char) -> String {
    let mut out = String::new();
    let mut chars = inner.chars().peekable();
    while let Some(c) = chars.next() {
        if c == quote && quote == '\'' && chars.peek() == Some(&'\'') {
            chars.next();
            out.push('\'');
        } else if c == quote {
            break;
        } else if c == '\\' && quote == '"' {
            out.extend(chars.next());
        } else {
            out.push(c);
        }
    }
    out
}
