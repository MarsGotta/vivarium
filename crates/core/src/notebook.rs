//! Edits to a notebook entry's own file: its list of retired phrases and its text. An entry is plain
//! Markdown with front matter, so what the author did not touch keeps its bytes.

pub(crate) mod comments;
pub(crate) mod saved_talk;

use crate::front::frontmatter::quote;
use crate::front::frontmatter::split;
use crate::roots::root_header::RootHeader;
use crate::text::proposals::with_breaks_of;

fn line_ranges(front: &str) -> Vec<(usize, usize)> {
    let mut found = Vec::new();
    let mut start = 0;
    for (at, byte) in front.bytes().enumerate() {
        if byte == b'\n' {
            found.push((start, at + 1));
            start = at + 1;
        }
    }
    if start < front.len() {
        found.push((start, front.len()));
    }
    found
}

/// Whether a line continues the value of the key above it: an indented line or a list item.
fn continues(line: &str) -> bool {
    line.starts_with([' ', '\t']) || line.starts_with("- ") || line.trim_end() == "-"
}

/// Replaces the list under `key` with `values`, one item to a line, and leaves every other line of the
/// front matter as it was. Gives nothing when the result would not read back as exactly that list.
#[must_use]
pub fn with_list(front: &str, key: &str, values: &[String]) -> Option<String> {
    let header = RootHeader::read(front)?;
    if header.values(key) == values {
        return Some(front.to_owned());
    }
    let eol = if front.contains("\r\n") { "\r\n" } else { "\n" };
    let lines = line_ranges(front);
    let opening = format!("{key}:");
    let at = lines
        .iter()
        .position(|(from, to)| front[*from..*to].starts_with(&opening));
    let block = if values.is_empty() {
        String::new()
    } else {
        let mut block = format!("{key}:{eol}");
        for value in values {
            block.push_str(&format!("  - {}{eol}", quote(value)));
        }
        block
    };
    let (from, to) = match at {
        Some(at) => {
            let end = lines[at + 1..]
                .iter()
                .position(|(from, to)| !continues(&front[*from..*to]))
                .map_or(lines.len(), |count| at + 1 + count);
            (lines[at].0, lines[end - 1].1)
        }
        None => {
            let closing = lines.len().checked_sub(1)?;
            (lines[closing].0, lines[closing].0)
        }
    };
    let next = format!("{}{block}{}", &front[..from], &front[to..]);
    let reads_back = RootHeader::read(&next)?.values(key) == values;
    reads_back.then_some(next)
}

/// The file with its text replaced and its front matter, byte order mark and line ending kept.
#[must_use]
pub fn with_text(source: &str, text: &str) -> String {
    let parts = split(source);
    let text = with_breaks_of(source, text.trim_matches(['\n', '\r']));
    if parts.body.trim_matches(['\n', '\r']) == text {
        return source.to_owned();
    }
    if text.is_empty() {
        return format!("{}{}", parts.bom, parts.front);
    }
    let eol = with_breaks_of(source, "\n");
    let gap = if parts.front.is_empty() { "" } else { &eol };
    format!("{}{}{gap}{text}{eol}", parts.bom, parts.front)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_text_takes_the_line_breaks_of_its_file() {
        let source = "---\r\ntype: Decision\r\n---\r\n\r\nSin faro.\r\n";
        let written = with_text(source, "Con faro.\n\nY barca.");
        let expected = "---\r\ntype: Decision\r\n---\r\n\r\nCon faro.\r\n\r\nY barca.\r\n";
        assert_eq!(written, expected);
        assert_eq!(with_text(expected, "Con faro.\n\nY barca."), expected);
    }

    const FRONT: &str = "---\ntype: Decision\ntitle: \"Sin faro\"\nx-vivarium-retired-phrases:\n  - \"luz verde\"\n  - \"sigue\"\nx-vivarium-state: decidida\nx-other: keep\n---\n";

    fn list(front: &str) -> Vec<String> {
        RootHeader::read(front)
            .map(|header| header.values("x-vivarium-retired-phrases"))
            .unwrap_or_default()
    }

    #[test]
    fn a_list_is_replaced_and_every_other_line_stays() -> Result<(), &'static str> {
        let next = with_list(
            FRONT,
            "x-vivarium-retired-phrases",
            &["una".to_owned(), "otra".to_owned()],
        )
        .ok_or("unreadable")?;
        assert_eq!(list(&next), ["una", "otra"]);
        assert!(next.contains("x-vivarium-state: decidida\nx-other: keep\n---\n"));
        Ok(())
    }

    #[test]
    fn a_list_that_is_absent_is_added_before_the_closing_line() -> Result<(), &'static str> {
        let front = "---\ntype: Revision\ntitle: \"Rehecha\"\n---\n";
        let next = with_list(front, "x-vivarium-retired-phrases", &["luz".to_owned()])
            .ok_or("unreadable")?;
        assert_eq!(list(&next), ["luz"]);
        assert!(
            next.starts_with(
                "---\ntype: Revision\ntitle: \"Rehecha\"\nx-vivarium-retired-phrases:\n"
            )
        );
        Ok(())
    }

    #[test]
    fn an_emptied_list_leaves_the_key() -> Result<(), &'static str> {
        let next = with_list(FRONT, "x-vivarium-retired-phrases", &[]).ok_or("unreadable")?;
        assert!(list(&next).is_empty());
        assert!(!next.contains("retired-phrases"));
        assert!(next.contains("x-other: keep"));
        Ok(())
    }

    #[test]
    fn the_same_list_is_the_same_bytes() -> Result<(), &'static str> {
        let same = ["luz verde".to_owned(), "sigue".to_owned()];
        assert_eq!(
            with_list(FRONT, "x-vivarium-retired-phrases", &same).as_deref(),
            Some(FRONT)
        );
        Ok(())
    }

    #[test]
    fn the_text_is_replaced_and_the_front_stays() -> Result<(), &'static str> {
        let source = format!("{FRONT}\nLo de antes.\n");
        let next = with_text(&source, "Lo de ahora.\n\nY más.");
        assert_eq!(next, format!("{FRONT}\nLo de ahora.\n\nY más.\n"));
        assert_eq!(with_text(&source, "Lo de antes."), source);
        assert_eq!(with_text(&source, ""), FRONT);
        Ok(())
    }
}
