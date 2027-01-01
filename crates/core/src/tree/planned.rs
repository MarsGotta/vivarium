//! The planned delivery date of a branch, in its own front matter, and what a day written there looks like.

use crate::base::calendar::Day;
use crate::front::frontmatter::with_value;

/// The key that holds the day a branch is planned to be delivered.
pub(crate) const PLANNED: &str = "x-vivarium-planned";

/// Sets or removes the planned date without serializing the surrounding front matter.
/// Returns `None` if there is no YAML mapping to edit or the splice would leave invalid YAML.
#[must_use]
pub(crate) fn with_planned(source: &str, date: Option<&str>) -> Option<String> {
    with_value(source, PLANNED, date)
}

/// Whether `text` is a calendar day written as `YYYY-MM-DD`, and a day that exists.
#[must_use]
pub fn is_iso_date(text: &str) -> bool {
    let mut parts = text.split('-');
    let (Some(year), Some(month), Some(day), None) =
        (parts.next(), parts.next(), parts.next(), parts.next())
    else {
        return false;
    };
    let digits = |part: &str, width: usize| {
        part.len() == width && part.bytes().all(|byte| byte.is_ascii_digit())
    };
    if !digits(year, 4) || !digits(month, 2) || !digits(day, 2) {
        return false;
    }
    let (Ok(year), Ok(month), Ok(day)) = (
        year.parse::<u32>(),
        month.parse::<u32>(),
        day.parse::<u32>(),
    ) else {
        return false;
    };
    year > 0 && Day::from_civil(year.into(), month.into(), day.into()).is_some()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::front::frontmatter::split;

    const PART: &str = "---\ntype: Branch\nstatus: draft\nx-vivarium-order: 2\n---\n\nProse.\n";

    /// The source with the date set, or a text that says the part was left alone when it has no front matter.
    fn planned(source: &str, date: Option<&str>) -> String {
        with_planned(source, date).unwrap_or_else(|| format!("<nothing written in {source:?}>"))
    }

    #[test]
    fn sets_the_line_before_the_closing_fence_and_keeps_every_other_byte() {
        assert_eq!(
            planned(PART, Some("2026-12-12")),
            "---\ntype: Branch\nstatus: draft\nx-vivarium-order: 2\nx-vivarium-planned: \"2026-12-12\"\n---\n\nProse.\n"
        );
    }

    #[test]
    fn replaces_a_date_that_is_there_and_keeps_its_place_and_comment() {
        let source =
            "---\nx-vivarium-planned: 2026-12-05  # la primera idea\nstatus: draft\n---\nProse\n";
        assert_eq!(
            planned(source, Some("2026-12-12")),
            "---\nx-vivarium-planned: 2026-12-12  # la primera idea\nstatus: draft\n---\nProse\n"
        );
    }

    #[test]
    fn replaces_or_clears_the_whole_block_value_and_preserves_surrounding_bytes() {
        for (indicator, properties) in [(">-", ""), ("|2-", ""), ("!!str >-", "!!str ")] {
            let source = format!(
                "\u{feff}---\r\ntitle: Marea 🌊\r\nx-vivarium-planned: {indicator} # from outline\r\n  2026-12-05\r\n\r\n# Keep this\r\nstatus: draft\r\n---\r\nProse"
            );
            assert_eq!(
                crate::front::frontmatter::yaml_text(split(&source).front, PLANNED).as_deref(),
                Some("2026-12-05")
            );
            assert_eq!(
                planned(&source, Some("2026-12-12")),
                format!(
                    "\u{feff}---\r\ntitle: Marea 🌊\r\nx-vivarium-planned: {properties}2026-12-12 # from outline\r\n\r\n# Keep this\r\nstatus: draft\r\n---\r\nProse"
                )
            );
            assert_eq!(
                planned(&source, None),
                "\u{feff}---\r\ntitle: Marea 🌊\r\n # from outline\r\n\r\n# Keep this\r\nstatus: draft\r\n---\r\nProse"
            );
        }
    }

    #[test]
    fn replaces_a_quoted_scalar_continued_on_another_line() {
        let source =
            "---\nx-vivarium-planned: \"2026-\\\n  12-05\" # outline\nstatus: draft\n---\n";
        assert_eq!(
            planned(source, Some("2026-12-12")),
            "---\nx-vivarium-planned: \"2026-12-12\" # outline\nstatus: draft\n---\n"
        );
    }

    #[test]
    fn fills_an_empty_entry_without_eating_its_comment() {
        let source = "---\nx-vivarium-planned: # outline\nstatus: draft\n---\n";
        assert_eq!(
            planned(source, Some("2026-12-12")),
            "---\nx-vivarium-planned: 2026-12-12 # outline\nstatus: draft\n---\n"
        );
    }

    #[test]
    fn keeps_a_quoted_key_and_a_quoted_value_as_they_are_written() {
        let source = "---\n\"x-vivarium-planned\": '2026-12-05'\n---\nProse\n";
        assert_eq!(
            planned(source, Some("2026-12-12")),
            "---\n\"x-vivarium-planned\": '2026-12-12'\n---\nProse\n"
        );
    }

    #[test]
    fn clearing_the_date_removes_its_line_alone() {
        let source =
            "---\ntype: Branch\nx-vivarium-planned: 2026-12-12\nstatus: draft\n---\nProse\n";
        assert_eq!(
            planned(source, None),
            "---\ntype: Branch\nstatus: draft\n---\nProse\n"
        );
    }

    #[test]
    fn a_part_without_the_key_is_left_as_it_is() {
        assert_eq!(planned(PART, None), PART);
        assert_eq!(
            planned(&planned(PART, Some("2026-12-12")), Some("2026-12-12")),
            planned(PART, Some("2026-12-12")),
            "setting the same date twice adds no second line"
        );
    }

    #[test]
    fn a_nested_key_is_left_alone() {
        let source = "---\nx-otra: { x-vivarium-planned: 2026-12-05 }\n---\nProse\n";
        assert_eq!(
            planned(source, Some("2026-12-12")),
            "---\nx-otra: { x-vivarium-planned: 2026-12-05 }\nx-vivarium-planned: \"2026-12-12\"\n---\nProse\n"
        );
    }

    #[test]
    fn sets_the_date_in_a_file_with_crlf_endings_and_a_byte_order_mark() {
        let source = "\u{feff}---\r\ntype: Branch\r\n---\r\nProse\r\n";
        assert_eq!(
            planned(source, Some("2026-12-12")),
            "\u{feff}---\r\ntype: Branch\r\nx-vivarium-planned: \"2026-12-12\"\r\n---\r\nProse\r\n"
        );
    }

    #[test]
    fn a_file_without_front_matter_holds_no_planned_date() {
        assert_eq!(with_planned("Prose only.\n", Some("2026-12-12")), None);
    }

    #[test]
    fn knows_the_days_that_exist() {
        for date in [
            "2026-12-12",
            "2024-02-29",
            "2000-02-29",
            "2026-01-01",
            "2026-12-31",
        ] {
            assert!(is_iso_date(date), "{date} is a day");
        }
        for date in [
            "0000-01-01",
            "2026-13-01",
            "2026-00-10",
            "2026-02-29",
            "1900-02-29",
            "2026-04-31",
            "2026-12-1",
            "2026-12-121",
            "12-12-2026",
            "2026/12/12",
            "2026-12-12 ",
            "ayer",
            "",
        ] {
            assert!(!is_iso_date(date), "{date} is not a day");
        }
    }
}
