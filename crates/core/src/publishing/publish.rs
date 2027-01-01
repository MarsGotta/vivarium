//! Marking a branch as published in its own front matter.
//!
//! Only the two lines that say a part is published change: `status` and `x-vivarium-published`.
//! Every other byte of the file, the front matter's comments and its key spellings included, keeps
//! its value.

use crate::base::lines::lines;
use crate::front::frontmatter::{
    eol_of, holds, is_closing, key_value, push_value, scalar, scalar_field, split,
};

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
/// A key whose value is not a plain scalar on its own line (a block scalar, a value on the lines
/// below it, an anchor or a tag) is replaced as YAML, whole, so that no line of its old value is left
/// behind and an anchor that something else points to stays.
///
/// `None` when the file has no front matter to mark: a file without one is not a branch file, and
/// nothing is invented for it.
#[must_use]
pub fn mark_published(source: &str, date: &str) -> Option<String> {
    let parts = split(source);
    if parts.front.is_empty() {
        return None;
    }
    if [STATUS, PUBLISHED]
        .iter()
        .any(|key| !is_plain_line(parts.front, key))
    {
        return mark_as_yaml(source, date);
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
                if let Some(value) = value_of(key, date) {
                    out.push_str(&format!("{key}: {value}{eol}"));
                }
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
    scalar_field(split(source).front, STATUS)
        .is_some_and(|value| value == STABLE || value == "published")
}

/// Whether `key` is absent or holds a plain or quoted scalar that ends on its own line.
fn is_plain_line(front: &str, key: &str) -> bool {
    let mut lines = front.lines().skip(1).peekable();
    while let Some(line) = lines.next() {
        let Some((name, rest)) = key_value(line) else {
            continue;
        };
        if name != key {
            continue;
        }
        let (_, source) = scalar(rest);
        let continues = lines
            .peek()
            .is_some_and(|next| next.starts_with([' ', '\t']) || next.starts_with("- "));
        return !source.starts_with(['|', '>', '&', '!', '*']) && !continues;
    }
    true
}

/// Marks the two keys through the YAML itself, for a front matter the line edit cannot read.
fn mark_as_yaml(source: &str, date: &str) -> Option<String> {
    let status = crate::front::frontmatter::with_token(source, STATUS, Some(STABLE))?;
    crate::front::frontmatter::with_token(&status, PUBLISHED, Some(date))
}

fn value_of<'a>(key: &str, date: &'a str) -> Option<&'a str> {
    match key {
        STATUS => Some(STABLE),
        PUBLISHED => Some(date),
        _ => None,
    }
}

/// Copy a line, changing only the value of a publication field.
fn push_replaced(out: &mut String, text: &str, date: &str) {
    let Some((name, _)) = key_value(text) else {
        out.push_str(text);
        return;
    };
    match value_of(&name, date) {
        Some(value) => push_value(out, text, &name, value),
        None => out.push_str(text),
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
    fn marks_a_header_whose_yaml_does_not_read() {
        let source = "---\ntitle: Nora: la barca\nstatus: draft\n---\nProse\n";
        assert_eq!(
            marked(source, "2026-12-09"),
            "---\ntitle: Nora: la barca\nstatus: stable\nx-vivarium-published: 2026-12-09\n---\nProse\n"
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

    #[test]
    fn a_block_scalar_under_status_is_read_and_replaced_whole() {
        let source = "---\nstatus: >-\n  stable\nx-vivarium-order: 2\n---\nProse\n";
        assert!(is_published(source));
        let draft = "---\nstatus: >-\n  draft\nx-vivarium-order: 2\n---\nProse\n";
        assert!(!is_published(draft));
        let marked = marked(draft, "2026-12-09");
        assert!(!marked.contains("  draft"), "{marked:?}");
        assert!(is_published(&marked), "{marked:?}");
        assert!(marked.contains("x-vivarium-order: 2"));
        assert!(marked.ends_with("---\nProse\n"));
    }

    #[test]
    fn a_status_on_the_line_below_its_key_is_replaced_whole() {
        let source = "---\nstatus:\n  draft\n---\nProse\n";
        let marked = marked(source, "2026-12-09");
        assert!(!marked.contains("draft"), "{marked:?}");
        assert!(is_published(&marked));
    }

    #[test]
    fn an_anchor_on_the_publication_day_stays_so_its_aliases_still_resolve() {
        let source = "---\nstatus: draft\nx-vivarium-published: &day 2026-01-01\nrevised: *day\n---\nProse\n";
        let marked = marked(source, "2026-12-09");
        assert!(marked.contains("&day"), "{marked:?}");
        assert!(marked.contains("*day"), "{marked:?}");
        assert!(is_published(&marked));
        let front = split(&marked).front;
        assert!(crate::yaml_text(front, "revised").is_some(), "{marked:?}");
    }
}
