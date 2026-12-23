//! Exact Markdown splices for reference documents.

use std::ops::Range;

use pulldown_cmark::{Event, Parser, Tag};

use crate::split;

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
        let label = crate::markdown_prose(&body[range.clone()]);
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

/// Finds one unambiguous quote in the Markdown body. A whole-body proposal quotes everything
/// except the leading and trailing whitespace, which is kept with the original document.
#[must_use]
pub fn quoted_body_range(source: &str, quote: &str, whole_body: bool) -> Option<Range<usize>> {
    let body = split(source).body;
    let offset = source.len() - body.len();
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

/// Replaces the quoted bytes and leaves every other byte of the Markdown as it was.
#[must_use]
pub fn splice_quoted_body(
    mut source: String,
    quote: &str,
    replacement: &str,
    whole_body: bool,
) -> Option<String> {
    let range = quoted_body_range(&source, quote, whole_body)?;
    source.replace_range(range, replacement);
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
    fn overlapping_quotes_are_ambiguous_and_front_matter_is_out_of_range() {
        let source = "---\ntype: Character\n---\n\nñññ";
        assert_eq!(quoted_body_range(source, "ññ", false), None);
        assert_eq!(quoted_body_range(source, "Character", false), None);
    }
}
