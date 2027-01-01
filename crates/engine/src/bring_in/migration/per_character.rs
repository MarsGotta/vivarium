//! A reference made of one part for each character: the rows of a table whose first cell names one, and the
//! subsections whose title begins with one. They go to that character; the reference keeps the rest.

use vivarium_core::cells;

/// What is taken out of a reference, and what stays.
pub(super) struct Split {
    /// The text of the reference without what went to the characters.
    pub(super) rest: String,
    /// For each part taken out, the character it is about and what it says.
    pub(super) parts: Vec<(usize, String)>,
}

/// The depth of a heading line, or none when the line is not one.
fn depth_of(line: &str) -> Option<usize> {
    let marks = line.len() - line.trim_start_matches('#').len();
    (marks > 0 && marks <= 6 && line[marks..].starts_with(' ')).then_some(marks)
}

/// The character a title begins with, by the longest run of its first words that is a name.
fn character_of(title: &str, resolve: &dyn Fn(&str) -> Option<usize>) -> Option<usize> {
    let words: Vec<&str> = title.split_whitespace().collect();
    (1..=words.len())
        .rev()
        .find_map(|count| resolve(&words[..count].join(" ")))
}

/// Takes out of `text` each subsection (below its own level) that is about one character, and each row of a
/// table that is.
pub(super) fn split(text: &str, resolve: &dyn Fn(&str) -> Option<usize>) -> Split {
    let lines: Vec<&str> = text.lines().collect();
    let mut keep = vec![true; lines.len()];
    let mut parts = Vec::new();
    let mut at = 0;
    while at < lines.len() {
        let owner = depth_of(lines[at])
            .filter(|depth| *depth >= 3)
            .and_then(|depth| {
                Some((
                    depth,
                    character_of(lines[at].trim_start_matches('#').trim(), resolve)?,
                ))
            });
        let Some((depth, who)) = owner else {
            at += 1;
            continue;
        };
        let end = (at + 1..lines.len())
            .find(|&n| depth_of(lines[n]).is_some_and(|next| next <= depth))
            .unwrap_or(lines.len());
        parts.push((who, lines[at + 1..end].join("\n").trim().to_owned()));
        keep[at..end].iter_mut().for_each(|k| *k = false);
        at = end;
    }
    rows_out(&lines, &mut keep, &mut parts, resolve);
    let rest = lines
        .iter()
        .zip(&keep)
        .filter(|(_, keep)| **keep)
        .map(|(line, _)| *line)
        .collect::<Vec<_>>()
        .join("\n");
    Split { rest, parts }
}

/// The rows of tables that are about one character each go out; a table left with no row goes too.
fn rows_out(
    lines: &[&str],
    keep: &mut [bool],
    parts: &mut Vec<(usize, String)>,
    resolve: &dyn Fn(&str) -> Option<usize>,
) {
    let mut at = 0;
    while at + 1 < lines.len() {
        let is_table = keep[at]
            && lines[at].trim_start().starts_with('|')
            && lines[at + 1].contains("---")
            && lines[at + 1].trim_start().starts_with('|');
        if !is_table {
            at += 1;
            continue;
        }
        let header = cells(lines[at]);
        let mut end = at + 2;
        let mut left = 0;
        while end < lines.len() && lines[end].trim_start().starts_with('|') {
            let row = cells(lines[end]);
            let name = row
                .first()
                .map(|cell| cell.trim_matches('*').trim().to_owned());
            match name.and_then(|name| resolve(&name)) {
                Some(who) => {
                    parts.push((who, row_text(&header, &row)));
                    keep[end] = false;
                }
                None => left += 1,
            }
            end += 1;
        }
        if left == 0 {
            keep[at..end].iter_mut().for_each(|k| *k = false);
        }
        at = end;
    }
}

/// What a row says, each column after the first with its name.
fn row_text(header: &[String], row: &[String]) -> String {
    row.iter()
        .zip(header)
        .skip(1)
        .filter(|(value, _)| !value.is_empty())
        .map(|(value, column)| format!("**{column}.** {value}"))
        .collect::<Vec<_>>()
        .join("\n\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn resolve(name: &str) -> Option<usize> {
        match name.to_lowercase().as_str() {
            "lucinda atkinson" | "lucinda" => Some(0),
            "greta" => Some(1),
            _ => None,
        }
    }

    #[test]
    fn rows_and_subsections_about_a_character_go_to_it_and_the_rest_stays() {
        let text = "Intro.\n\n| Personaje | En lo publicado |\n| --- | --- |\n| Lucinda | Llama a casa |\n| Greta | Despierta |\n| Las Larks | Ensayan |\n\n### Del pasado\n\n#### Lucinda Atkinson en escena\n\nHabla poco.\n\n#### Las Larks\n\nTodas.\n";
        let out = split(text, &resolve);
        assert_eq!(
            out.parts,
            [
                (0, "Habla poco.".to_owned()),
                (0, "**En lo publicado.** Llama a casa".to_owned()),
                (1, "**En lo publicado.** Despierta".to_owned()),
            ]
        );
        assert!(out.rest.contains("Las Larks | Ensayan") && out.rest.contains("#### Las Larks"));
        assert!(!out.rest.contains("Habla poco") && !out.rest.contains("Lucinda"));
    }

    #[test]
    fn a_table_with_every_row_taken_goes_whole() {
        let text = "| Personaje | Dice |\n| --- | --- |\n| Greta | Hola |\n";
        let out = split(text, &resolve);
        assert_eq!(out.parts.len(), 1);
        assert!(out.rest.trim().is_empty());
    }

    #[test]
    fn a_bar_written_as_a_word_stays_in_its_cell_when_a_row_goes_out() {
        let text = "| Personaje | Dice |\n| --- | --- |\n| Greta | Hola \\| adiós |\n";
        let out = split(text, &resolve);
        assert_eq!(out.parts, [(1, "**Dice.** Hola | adiós".to_owned())]);
    }
}
