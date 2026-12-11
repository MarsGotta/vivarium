//! The practice documents of the author space. The guide is the author's own text, with a line about
//! what they practise now; the log is where the cycle close writes what the author practised, one
//! dated entry for each close, newest first.

use crate::frontmatter::split;

/// A practice log with no entries yet.
#[must_use]
pub fn new_practice_log(title: &str) -> String {
    format!("---\ntype: Practice\nx-vivarium-practice: log\n---\n\n# {title}\n")
}

/// The log with one more dated entry, before the older ones. The entry is plain prose of one or more
/// paragraphs; the date is `YYYY-MM-DD`. The same date and text twice leaves the log as it was.
#[must_use]
pub fn add_practice_entry(source: &str, date: &str, entry: &str) -> String {
    let entry = entry.trim();
    let section = format!("## {date}\n\n{entry}\n");
    if source.contains(&section) {
        return source.to_owned();
    }
    let at = first_entry(source).unwrap_or(source.len());
    let (head, tail) = source.split_at(at);
    let mut out = head.to_owned();
    if !out.is_empty() && !out.ends_with('\n') {
        out.push('\n');
    }
    if !out.ends_with("\n\n") {
        out.push('\n');
    }
    out.push_str(&section);
    if !tail.is_empty() {
        out.push('\n');
        out.push_str(tail);
    }
    out
}

/// Where the newest entry starts: the first level-two heading that is not inside a code fence.
fn first_entry(source: &str) -> Option<usize> {
    let mut at = 0;
    let mut fenced = false;
    for line in source.split_inclusive('\n') {
        if line.starts_with("```") {
            fenced = !fenced;
        } else if !fenced && line.starts_with("## ") {
            return Some(at);
        }
        at += line.len();
    }
    None
}

/// The first paragraph under the heading `heading` of the guide, with its lines joined by a space.
/// Comments and blank lines before it are skipped; None when the guide has no such heading or the
/// section holds no paragraph.
#[must_use]
pub fn practice_now(source: &str, heading: &str) -> Option<String> {
    let mut lines = split(source).body.lines();
    lines.find(|line| is_heading(line, heading))?;
    let mut paragraph: Vec<&str> = Vec::new();
    let mut comment = false;
    for line in lines {
        let text = line.trim();
        if comment {
            comment = !text.contains("-->");
            continue;
        }
        if text.starts_with("<!--") {
            comment = !text.contains("-->");
            continue;
        }
        if text.starts_with('#') {
            break;
        }
        if text.is_empty() {
            if paragraph.is_empty() {
                continue;
            }
            break;
        }
        paragraph.push(text);
    }
    (!paragraph.is_empty()).then(|| paragraph.join(" "))
}

fn is_heading(line: &str, heading: &str) -> bool {
    let line = line.trim();
    line.starts_with('#')
        && line
            .trim_start_matches('#')
            .trim()
            .eq_ignore_ascii_case(heading.trim())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_newest_entry_comes_first_and_the_log_keeps_the_rest_as_it_was() {
        let log = new_practice_log("Bitácora de práctica");
        let first = add_practice_entry(&log, "2026-12-01", "Subtexto: dos escenas.");
        let second = add_practice_entry(&first, "2026-12-11", "Ritmo: frases más cortas.");
        assert_eq!(
            second,
            "---\ntype: Practice\nx-vivarium-practice: log\n---\n\n# Bitácora de práctica\n\n\
             ## 2026-12-11\n\nRitmo: frases más cortas.\n\n## 2026-12-01\n\nSubtexto: dos escenas.\n"
        );
        assert_eq!(
            add_practice_entry(&second, "2026-12-11", "Ritmo: frases más cortas."),
            second
        );
    }

    #[test]
    fn an_author_written_log_keeps_its_own_text_above_the_entries() {
        let own = "# Mi bitácora\n\nNotas mías.\n\n## 2026-11-02\n\nAntes.\n";
        let next = add_practice_entry(own, "2026-12-11", "Después.");
        assert!(next.starts_with(
            "# Mi bitácora\n\nNotas mías.\n\n## 2026-12-11\n\nDespués.\n\n## 2026-11-02\n"
        ));
        assert!(next.ends_with("Antes.\n"));
    }

    const GUIDE: &str = "---\ntype: Practice\n---\n\n# Guía\n\n## Otra\n\nNo.\n\n## Ahora\n\n<!-- una frase\n-->\n\nSubtexto en el diálogo:\nque nadie nombre lo que pasa.\n\n## Después\n\nTampoco.\n";

    #[test]
    fn the_first_paragraph_under_the_heading_is_the_line() {
        assert_eq!(
            practice_now(GUIDE, "Ahora").as_deref(),
            Some("Subtexto en el diálogo: que nadie nombre lo que pasa.")
        );
    }

    #[test]
    fn a_section_with_no_paragraph_or_no_heading_has_no_line() {
        assert_eq!(
            practice_now("## Ahora\n\n<!-- nada -->\n\n## Más\n\ntexto\n", "Ahora"),
            None
        );
        assert_eq!(practice_now("# Guía\n\ntexto\n", "Ahora"), None);
    }
}
