//! Turning a root obsolete and back, and the mark of what the author confirmed.

use vivarium_core::{RootHeader, split};

/// The text of a root's file after the author confirmed it on `date`, or the text as it was when the
/// file is no root, or its header cannot take the mark without touching anything else.
///
/// Accepting what the AI proposed for a root confirms it. Writing the root by hand does not.
pub(crate) fn stamp_verified(source: &str, date: &str) -> String {
    let parts = split(source);
    let day = date.get(..10).unwrap_or(date);
    RootHeader::read(parts.front)
        .and_then(|header| header.with_verified(day))
        .map_or_else(
            || source.to_owned(),
            |front| format!("{}{front}{}", parts.bom, parts.body),
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepting_a_proposal_marks_the_root_as_confirmed_that_day() {
        let source = "---\ntype: Secret\ntitle: Las cartas\n---\n\nEl cordel se deshizo.\n";
        assert_eq!(
            stamp_verified(source, "2026-11-21T10:00:00Z"),
            "---\ntype: Secret\ntitle: Las cartas\nverified: { by: \"human:author\", at: \"2026-11-21\" }\n---\n\nEl cordel se deshizo.\n"
        );
    }

    #[test]
    fn a_file_that_is_no_root_is_left_as_it_is() {
        let state = "---\ntitle: Dónde estamos\n---\n\nTexto.\n";
        assert_eq!(stamp_verified(state, "2026-11-21"), state);
    }
}
