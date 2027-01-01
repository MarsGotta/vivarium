//! An exact Markdown body replacement, leaving every byte outside the quote where it was.

use crate::front::frontmatter::split;
use crate::text::proposals::{quoted_body_range, with_breaks_of};

/// Returns the changed source only when the quote identifies one place in the body.
/// Line breaks in the replacement use the work document's convention.
pub fn replace_body_quote(source: &str, quote: &str, replacement: &str) -> Option<String> {
    if quote.trim().is_empty() || replacement.contains('\0') {
        return None;
    }
    let range = quoted_body_range(source, quote, false)?;
    let mut changed = source.to_owned();
    changed.replace_range(range, &with_breaks_of(source, replacement));
    let (parts, next) = (split(source), split(&changed));
    (next.front == parts.front && next.bom == parts.bom).then_some(changed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chat_preserves_the_header_and_bytes_outside_the_quote() {
        let source = "\u{feff}---\r\ntitle: 'Marea' # Keep this\r\n---\r\n\r\nNora.\r\n\r\n* * *";
        assert_eq!(
            replace_body_quote(source, "Nora.", "Iris.\nTheo.").as_deref(),
            Some(
                "\u{feff}---\r\ntitle: 'Marea' # Keep this\r\n---\r\n\r\nIris.\r\nTheo.\r\n\r\n* * *"
            )
        );
        assert_eq!(replace_body_quote(source, "Marea", "Iris"), None);
        assert_eq!(replace_body_quote("asasá", "as", "a"), None);
        assert_eq!(replace_body_quote("aaa", "aa", "a"), None);
    }
}
