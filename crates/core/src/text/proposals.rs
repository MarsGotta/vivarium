//! Exact Markdown splices for reference documents.

use std::borrow::Cow;
use std::ops::Range;

use pulldown_cmark::{Event, Parser, Tag};

use crate::front::frontmatter::split;

/// Returns the heading, ordinal and byte bounds of the section containing a proposal's start.
#[must_use]
pub fn proposal_section(body: &str, at: usize) -> (Option<String>, usize, Range<usize>) {
    let mut section = (None, 0, 0..body.len());
    for (event, range) in Parser::new(body).into_offset_iter() {
        if !matches!(event, Event::Start(Tag::Heading { .. })) {
            continue;
        }
        if range.start > at {
            section.2.end = range.start;
            break;
        }
        let label = crate::text::markdown_context::markdown_prose(&body[range.clone()]);
        section = (
            Some(label.trim().to_owned()),
            section.1 + 1,
            range.start..body.len(),
        );
    }
    section
}

/// The fewest words that say by themselves which passage a quote is.
const TELLING: usize = 4;

/// Whether a quote found once in a text that has changed around it is surely the same passage. A shorter one
/// could be the same words said somewhere else.
#[must_use]
pub fn tells_its_passage(quote: &str) -> bool {
    quote.split_whitespace().count() >= TELLING
}

/// `quote` as the body holds it: as it came, or else with the file's line breaks, since an assistant only writes `\n`.
fn as_written<'a>(source: &str, body: &str, quote: &'a str) -> Cow<'a, str> {
    if body.contains(quote) {
        Cow::Borrowed(quote)
    } else {
        Cow::Owned(with_breaks_of(source, quote))
    }
}

/// Finds one unambiguous quote in the Markdown body. A whole-body proposal quotes everything
/// except the leading and trailing whitespace, which is kept with the original document.
#[must_use]
pub fn quoted_body_range(source: &str, quote: &str, whole_body: bool) -> Option<Range<usize>> {
    let body = split(source).body;
    let offset = source.len() - body.len();
    let quote = as_written(source, body, quote);
    let quote = quote.as_ref();
    let at = if whole_body {
        if body.trim() != quote {
            return None;
        }
        body.len() - body.trim_start().len()
    } else {
        if quote.is_empty() {
            return None;
        }
        let at = body.find(quote)?;
        let next = at + body[at..].chars().next()?.len_utf8();
        if body[next..].contains(quote) {
            return None;
        }
        at
    };
    Some(offset + at..offset + at + quote.len())
}

/// `text` with the line breaks the file `source` writes: an assistant and a text field only write `\n`.
#[must_use]
pub fn with_breaks_of(source: &str, text: &str) -> String {
    let text = text.replace("\r\n", "\n");
    if source.contains("\r\n") {
        text.replace('\n', "\r\n")
    } else {
        text
    }
}

/// Replaces the quoted bytes, the replacement written with the file's line breaks, and leaves every other byte of the Markdown as
/// it was.
#[must_use]
pub fn splice_quoted_body(
    mut source: String,
    quote: &str,
    replacement: &str,
    whole_body: bool,
) -> Option<String> {
    let range = quoted_body_range(&source, quote, whole_body)?;
    let replacement = with_breaks_of(&source, replacement);
    source.replace_range(range, &replacement);
    Some(source)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_whole_body_proposal_keeps_bom_front_matter_and_surrounding_whitespace() {
        let before = "\u{feff}---\r\ntype: State # retained\r\n---\r\n\r\nIris salió.\r\n";
        let after = "\u{feff}---\r\ntype: State # retained\r\n---\r\n\r\nIris volvió.\r\n";
        assert_eq!(
            splice_quoted_body(before.to_owned(), "Iris salió.", "Iris volvió.", true).as_deref(),
            Some(after)
        );
    }

    #[test]
    fn a_quote_of_several_lines_is_found_in_a_file_that_ends_its_lines_in_crlf() {
        let before = "---\r\ntype: Part\r\n---\r\n\r\nIris salió.\r\nNora esperó.\r\n";
        let after = "---\r\ntype: Part\r\n---\r\n\r\nIris volvió.\r\nNora calló.\r\n";
        let (quote, proposal) = ("Iris salió.\nNora esperó.", "Iris volvió.\nNora calló.");
        assert!(quoted_body_range(before, quote, false).is_some());
        for whole_body in [false, true] {
            assert_eq!(
                splice_quoted_body(before.to_owned(), quote, proposal, whole_body).as_deref(),
                Some(after)
            );
        }
    }

    #[test]
    fn overlapping_quotes_are_ambiguous_and_front_matter_is_out_of_range() {
        let source = "---\ntype: Character\n---\n\nñññ";
        assert_eq!(quoted_body_range(source, "ññ", false), None);
        assert_eq!(quoted_body_range(source, "Character", false), None);
    }
}
