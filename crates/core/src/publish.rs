//! Marking a branch as published in its own front matter.
//!
//! Only the two lines that say a part is published change: `status` and `x-vivarium-published`.
//! Every other byte of the file, the front matter's comments and its key spellings included, keeps
//! its value.

use crate::frontmatter::{field, key_value, scalar, split};
use crate::lines::lines;

/// The key that says a branch is published.
const STATUS: &str = "status";
/// The key that holds the day a branch was published.
const PUBLISHED: &str = "x-vivarium-published";
/// The value of `status` that says a branch is published.
const STABLE: &str = "stable";

/// The source of a branch file with its front matter saying it was published on `date`.
///
/// A key that is already there keeps its place, its spelling and any comment after its value; a key
/// that is not there is added just before the closing `---`.
///
/// `None` when the file has no front matter to mark: a file without one is not a branch file, and
/// nothing is invented for it.
#[must_use]
pub fn mark_published(source: &str, date: &str) -> Option<String> {
    let parts = split(source);
    if parts.front.is_empty() {
        return None;
    }
    let front = parts.front;
    let eol = eol_of(front);
    let mut missing: Vec<&str> = [STATUS, PUBLISHED]
        .into_iter()
        .filter(|key| !holds(front, key))
        .collect();
    let mut out = String::with_capacity(source.len() + 64);
    out.push_str(parts.bom);
    for (at, line) in lines(front).iter().enumerate() {
        let text = &front[line.start..line.content_end];
        if at > 0 && is_closing(text) {
            for key in missing.drain(..) {
                out.push_str(&format!("{key}: {}{eol}", value_of(key, date)));
            }
        }
        push_replaced(&mut out, text, date);
        out.push_str(&front[line.content_end..line.end]);
    }
    out.push_str(parts.body);
    Some(out)
}

/// Whether the front matter of `source` already says the branch is published.
#[must_use]
pub fn is_published(source: &str) -> bool {
    field(split(source).front, STATUS).is_some_and(|value| value == STABLE)
}

fn value_of<'a>(key: &str, date: &'a str) -> &'a str {
    if key == STATUS { STABLE } else { date }
}

/// Copy a line, changing only the value of a publication field.
fn push_replaced(out: &mut String, text: &str, date: &str) {
    let Some((name, rest)) = key_value(text) else {
        out.push_str(text);
        return;
    };
    let value = match name.as_str() {
        STATUS => STABLE,
        PUBLISHED => date,
        _ => {
            out.push_str(text);
            return;
        }
    };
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

/// Whether the front matter holds the top-level key `key`.
fn holds(front: &str, key: &str) -> bool {
    front
        .lines()
        .any(|line| key_value(line).is_some_and(|(name, _)| name == key))
}

fn is_closing(text: &str) -> bool {
    matches!(text.trim_end(), "---" | "...")
}

fn eol_of(text: &str) -> &'static str {
    match text.find('\n') {
        Some(at) if at > 0 && text.as_bytes()[at - 1] == b'\r' => "\r\n",
        _ => "\n",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PART: &str = "---\ntype: Branch\nstatus: draft\nx-vivarium-order: 2\n---\n\nProse.\n";

    /// The marked source, or a text that says the part was not marked when it has no front matter.
    fn marked(source: &str, date: &str) -> String {
        mark_published(source, date).unwrap_or_else(|| format!("<nothing marked in {source:?}>"))
    }

    #[test]
    fn marks_the_two_lines_and_keeps_every_other_byte() {
        let marked = marked(PART, "2026-12-09");
        assert_eq!(
            marked,
            "---\ntype: Branch\nstatus: stable\nx-vivarium-order: 2\nx-vivarium-published: 2026-12-09\n---\n\nProse.\n"
        );
    }

    #[test]
    fn replaces_a_date_that_is_there_and_keeps_a_comment() {
        let source = "---\nstatus: draft  # sin publicar\nx-vivarium-published: null\n---\nProse\n";
        let marked = marked(source, "2026-12-09");
        assert_eq!(
            marked,
            "---\nstatus: stable  # sin publicar\nx-vivarium-published: 2026-12-09\n---\nProse\n"
        );
    }

    #[test]
    fn keeps_a_quoted_key_as_it_is_written() {
        let source = "---\n\"status\": draft\n---\nProse\n";
        let marked = marked(source, "2026-12-09");
        assert_eq!(
            marked,
            "---\n\"status\": stable\nx-vivarium-published: 2026-12-09\n---\nProse\n"
        );
    }

    #[test]
    fn a_tab_before_an_inline_comment_keeps_the_branch_published() {
        let source = "---\nstatus: stable\t# keep\n---\nProse\n";
        assert!(is_published(source));
    }

    #[test]
    fn keeps_the_comment_after_a_quoted_value_with_a_hash() {
        let source =
            "---\nstatus: draft\nx-vivarium-published: \"pending#1\"  # keep\n---\nProse\n";
        assert_eq!(
            marked(source, "2026-12-09"),
            "---\nstatus: stable\nx-vivarium-published: \"2026-12-09\"  # keep\n---\nProse\n"
        );
    }

    #[test]
    fn replaces_the_value_of_an_escaped_key_in_place() {
        let source = "---\n\"st\\x61tus\": draft\n---\nProse\n";
        let marked = marked(source, "2026-12-09");
        assert_eq!(
            marked,
            "---\n\"st\\x61tus\": stable\nx-vivarium-published: 2026-12-09\n---\nProse\n"
        );
        assert!(is_published(&marked));
    }

    #[test]
    fn keeps_spacing_around_quoted_and_empty_values() {
        let source =
            "---\nstatus:  'draft''s # note'\t # keep\nx-vivarium-published:\t# keep\n---\nProse\n";
        assert_eq!(
            marked(source, "2026-12-09"),
            "---\nstatus:  'stable'\t # keep\nx-vivarium-published: 2026-12-09\t# keep\n---\nProse\n"
        );
    }

    #[test]
    fn marks_a_file_with_crlf_endings_and_a_byte_order_mark() {
        let source = "\u{feff}---\r\nstatus: draft\r\n---\r\nProse\r\n";
        let marked = marked(source, "2026-12-09");
        assert_eq!(
            marked,
            "\u{feff}---\r\nstatus: stable\r\nx-vivarium-published: 2026-12-09\r\n---\r\nProse\r\n"
        );
    }

    #[test]
    fn a_file_without_front_matter_is_not_marked() {
        assert_eq!(mark_published("Prose only.\n", "2026-12-09"), None);
    }

    #[test]
    fn marking_twice_adds_no_second_line() {
        let once = marked(PART, "2026-12-09");
        let twice = marked(&once, "2026-12-12");
        assert_eq!(twice.matches("x-vivarium-published").count(), 1);
        assert!(twice.contains("x-vivarium-published: 2026-12-12"));
        assert_eq!(twice.matches("status: stable").count(), 1);
    }

    #[test]
    fn a_nested_key_is_left_alone() {
        let source = "---\nstatus: draft\nx-otra: { status: draft }\n---\nProse\n";
        let marked = marked(source, "2026-12-09");
        assert!(marked.contains("x-otra: { status: draft }"));
        assert_eq!(marked.matches("status: stable").count(), 1);
    }

    #[test]
    fn knows_a_published_part_from_its_own_front_matter() {
        assert!(!is_published(PART));
        let marked = marked(PART, "2026-12-09");
        assert!(is_published(&marked));
    }
}
