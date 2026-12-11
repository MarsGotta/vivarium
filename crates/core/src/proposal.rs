//! An exact Markdown body replacement, leaving every byte outside the quote where it was.

use crate::split;

/// Returns the changed source only when the quote identifies one place in the body.
/// Line breaks in the replacement use the work document's convention.
pub fn replace_body_quote(source: &str, quote: &str, replacement: &str) -> Option<String> {
    if quote.trim().is_empty() || replacement.contains('\0') {
        return None;
    }
    let parts = split(source);
    let bytes_before_body = parts.bom.len() + parts.front.len();
    let mut matches = parts.body.match_indices(quote);
    let (offset, _) = matches.next()?;
    // Check overlapping copies too, since match_indices skips them.
    let first_character = quote.chars().next()?.len_utf8();
    if parts.body[offset + first_character..].contains(quote) {
        return None;
    }
    let start = bytes_before_body + offset;
    let replacement = replacement.replace("\r\n", "\n");
    let replacement = if source.contains("\r\n") {
        replacement.replace('\n', "\r\n")
    } else {
        replacement
    };
    let mut changed = source.to_owned();
    changed.replace_range(start..start + quote.len(), &replacement);
    let next = split(&changed);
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
