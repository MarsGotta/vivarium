//! The labels an author puts in her own files to say what they are, so that bringing a folder in does
//! not have to guess: a `vivarium:` block in a file's front matter, and a comment in the text of a section.
//! Nothing here reads a file, and a label never changes the text it sits in: every result is a value read
//! from the text or a range of it.

use saphyr::{LoadableYamlNode, Yaml};

use crate::bring_in::{Section, Span, heading_depth, is_fence};
use crate::frontmatter::{split, yaml_between_fences};
use crate::kit::LinkLabel;

/// What a file says about itself in its `vivarium:` block.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Labels {
    /// The `tipo` the file gives itself, in lower case: `personaje`, `relación`, `ignorar`...
    pub kind: Option<String>,
    /// For a relationship, the two names it is between (`entre`).
    pub between: Vec<String>,
    /// For a secret, who knows it (`lo_saben`).
    pub know: Vec<String>,
    /// For a secret, who does not know it (`no_lo_saben`).
    pub not_know: Vec<String>,
    /// The other names it answers to (`alias`).
    pub aliases: Vec<String>,
    /// The name of the work this file is, or belongs to (`obra`).
    pub work: Option<String>,
    /// The kind of work (`tipo_de_obra`), in lower case.
    pub work_kind: Option<String>,
    /// The name of the whole space (`espacio`), in the marker of the space or its index.
    pub space: Option<String>,
    /// The links the file declares to other roots (`vinculos`), each one «Name: label».
    pub bonds: Vec<String>,
    /// Every other label of the block with the names it lists, by the label's words in lower case: what a
    /// kit may read as links (a place's visitors, an object's owner).
    pub named: Vec<(String, Vec<String>)>,
}

impl Labels {
    /// Whether the file says nothing in its block.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        *self == Labels::default()
    }

    /// The links the file declares, each one «Name: label»: those of `vinculos` and, for each label the kit
    /// knows as a link, each name it lists with the words of that link.
    #[must_use]
    pub fn bonds_with(&self, known: &[LinkLabel]) -> Vec<String> {
        let mut bonds = self.bonds.clone();
        for (key, names) in &self.named {
            let Some(link) = known
                .iter()
                .find(|link| link.keys.iter().any(|word| word.to_lowercase() == *key))
            else {
                continue;
            };
            bonds.extend(names.iter().map(|name| format!("{name}: {}", link.label)));
        }
        bonds
    }

    /// Whether the author asked for the file to be left out.
    #[must_use]
    pub fn ignored(&self) -> bool {
        self.kind
            .as_deref()
            .is_some_and(|kind| matches!(kind, "ignorar" | "ignore"))
    }
}

fn one(node: &Yaml<'_>) -> Option<String> {
    let text = node
        .as_str()
        .map(str::to_owned)
        .or_else(|| node.as_integer().map(|number| number.to_string()))?;
    let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
    (!text.is_empty()).then_some(text)
}

/// A value that is a list or a single word, as a list. `Aida, Edith` in one string is two names.
fn many(node: &Yaml<'_>) -> Vec<String> {
    match node {
        Yaml::Sequence(items) => items.iter().filter_map(one).collect(),
        other => one(other).map(|text| names(&text)).unwrap_or_default(),
    }
}

/// The strings of a list as they are: a link is «Name: label», and the label may hold commas.
fn links_list(node: &Yaml<'_>) -> Vec<String> {
    match node {
        Yaml::Sequence(items) => items.iter().filter_map(one).collect(),
        other => one(other).into_iter().collect(),
    }
}

/// Names written in one string: separated by commas or semicolons.
fn names(text: &str) -> Vec<String> {
    text.split([',', ';'])
        .map(|name| name.split_whitespace().collect::<Vec<_>>().join(" "))
        .filter(|name| !name.is_empty())
        .collect()
}

/// What the `vivarium:` block of a file's front matter says. An empty result when it has none, or when
/// its front matter is not a mapping.
#[must_use]
pub fn read_labels(text: &str) -> Labels {
    let front = split(text).front;
    let Some(yaml) = yaml_between_fences(front) else {
        return Labels::default();
    };
    let Ok(documents) = Yaml::load_from_str(yaml) else {
        return Labels::default();
    };
    let [root] = documents.as_slice() else {
        return Labels::default();
    };
    let Some(block) = root.as_mapping_get("vivarium") else {
        return Labels::default();
    };
    let get = |key: &str| block.as_mapping_get(key);
    Labels {
        kind: get("tipo").and_then(one).map(|kind| kind.to_lowercase()),
        between: get("entre").map(many).unwrap_or_default(),
        know: get("lo_saben").map(many).unwrap_or_default(),
        not_know: get("no_lo_saben").map(many).unwrap_or_default(),
        aliases: get("alias").map(many).unwrap_or_default(),
        work: get("obra").and_then(one),
        work_kind: get("tipo_de_obra")
            .and_then(one)
            .map(|kind| kind.to_lowercase()),
        space: get("espacio").and_then(one),
        bonds: get("vinculos").map(links_list).unwrap_or_default(),
        named: others(block),
    }
}

/// The labels of the block that no field of `Labels` reads, each with the names it lists.
fn others(block: &Yaml<'_>) -> Vec<(String, Vec<String>)> {
    const OWN: [&str; 9] = [
        "tipo",
        "entre",
        "lo_saben",
        "no_lo_saben",
        "alias",
        "obra",
        "tipo_de_obra",
        "espacio",
        "vinculos",
    ];
    let Yaml::Mapping(map) = block else {
        return Vec::new();
    };
    map.iter()
        .filter_map(|(key, value)| {
            let key = key.as_str()?.trim().to_lowercase();
            (!OWN.contains(&key.as_str())).then(|| (key, many(value)))
        })
        .filter(|(_, names)| !names.is_empty())
        .collect()
}

/// What the author says a section is, in a comment under its heading.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Marker {
    /// `<!-- vivarium: personajes -->`: every row of its table, or every bullet, is a character.
    Characters,
    /// `<!-- vivarium: relación entre=A, B -->`: the section is a relationship between the two.
    Relation(Vec<String>),
    /// `<!-- vivarium: referencia -->`: the section stays a reference.
    Reference,
    /// `<!-- vivarium: ignorar -->`: the section is not brought in.
    Ignore,
    /// `<!-- vivarium: punto de vista = X -->`: whoever tells the chapter.
    PointOfView(String),
}

/// The comment that opens at `start`: the text inside it and its range.
fn comment_at(text: &str, start: usize, to: usize) -> Option<(String, Span)> {
    let after = text[start..to].strip_prefix("<!--")?;
    let end = after.find("-->")?;
    Some((after[..end].trim().to_owned(), (start, start + 4 + end + 3)))
}

/// The first comment of the text that follows a heading, when nothing but blank lines comes before it:
/// `vivarium: personajes` and the range of the comment.
fn comment_after(text: &str, from: usize, to: usize) -> Option<(String, Span)> {
    let rest = &text[from..to];
    comment_at(text, from + rest.len() - rest.trim_start().len(), to)
}

/// Where the line that holds `at` ends, its line break included.
fn line_end(text: &str, at: usize, to: usize) -> usize {
    text[at..to].find('\n').map_or(to, |n| at + n + 1)
}

fn fold(word: &str) -> String {
    word.to_lowercase()
        .replace(['á', 'à'], "a")
        .replace('é', "e")
        .replace('í', "i")
        .replace('ó', "o")
        .replace(['ú', 'ü'], "u")
}

/// The marker a comment holds, when it is one of Vivarium's.
fn marker_of(comment: &str) -> Option<Marker> {
    let rest = comment.trim().strip_prefix("vivarium:")?.trim();
    let lower = fold(rest);
    if lower == "personajes" || lower == "personaje" {
        return Some(Marker::Characters);
    }
    if lower == "referencia" {
        return Some(Marker::Reference);
    }
    if lower == "ignorar" {
        return Some(Marker::Ignore);
    }
    let (key, value) = rest.split_once('=')?;
    let key = fold(key).split_whitespace().collect::<Vec<_>>().join(" ");
    let value = value.trim();
    match key.as_str() {
        "relacion entre" => Some(Marker::Relation(
            value
                .split([',', ';'])
                .flat_map(|part| part.split(" y "))
                .map(|name| name.trim().to_owned())
                .filter(|name| !name.is_empty())
                .collect(),
        )),
        "punto de vista" if !value.is_empty() => Some(Marker::PointOfView(value.to_owned())),
        _ => None,
    }
}

/// The marker of a section: right under its heading, or on a line of its own before the next heading.
#[must_use]
pub fn section_marker(text: &str, section: &Section) -> Option<Marker> {
    marker_after(text, section.body.0, section.body.1).map(|(marker, _)| marker)
}

/// The marker in the text that follows a heading, from `from` to `to`, and the range of its comment.
#[must_use]
pub fn marker_after(text: &str, from: usize, to: usize) -> Option<(Marker, Span)> {
    comment_after(text, from, to)
        .and_then(|(comment, span)| marker_of(&comment).map(|marker| (marker, span)))
        .or_else(|| marker_on_its_line(text, from, to))
}

/// Where a comment opens in a line that opens with one. A line four spaces in is code.
fn comment_opens(line: &str) -> Option<usize> {
    let indent = line.len() - line.trim_start().len();
    (indent < 4 && line[indent..].starts_with("<!--")).then_some(indent)
}

/// The first marker written on a line of its own, whatever the author wrote before it. The text under the
/// next heading is another section's, and what is in a block of code or inside another comment, or in the
/// middle of a sentence, is not a marker.
fn marker_on_its_line(text: &str, from: usize, to: usize) -> Option<(Marker, Span)> {
    let (mut at, mut in_code) = (from, false);
    while at < to {
        let end = line_end(text, at, to);
        let line = &text[at..end];
        let fence = is_fence(line);
        in_code ^= fence;
        if in_code || fence {
            at = end;
        } else if heading_depth(line).is_some() {
            return None;
        } else if let Some(indent) = comment_opens(line) {
            // A comment that is never closed takes the rest of the text.
            let (comment, span) = comment_at(text, at + indent, to)?;
            at = line_end(text, span.1, to);
            let marker = marker_of(&comment).filter(|_| text[span.1..at].trim().is_empty());
            if let Some(marker) = marker {
                return Some((marker, span));
            }
        } else {
            at = end;
        }
    }
    None
}

/// A person or a thing listed in a table or in bullets: its name, and what the other columns say.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    /// What the first column says, or what the bullet opens with.
    pub name: String,
    /// The other columns, each one with the name of its column; a bullet has the rest of its text as
    /// `Descripción`.
    pub fields: Vec<(String, String)>,
}

fn cells(line: &str) -> Vec<String> {
    line.trim()
        .trim_matches('|')
        .split('|')
        .map(|cell| cell.trim().to_owned())
        .collect()
}

fn plain(text: &str) -> String {
    text.trim()
        .trim_matches('*')
        .trim_matches('_')
        .trim()
        .to_owned()
}

fn is_rule(line: &str) -> bool {
    let line = line.trim();
    line.starts_with('|')
        && line.contains("---")
        && line
            .chars()
            .all(|c| matches!(c, '|' | '-' | ':' | ' ' | '\t'))
}

/// The name a bullet opens with: its bold words, or what comes before the first colon, dash or comma.
fn bullet(line: &str) -> Option<Row> {
    let text = line
        .trim_start()
        .strip_prefix("- ")
        .or_else(|| line.trim_start().strip_prefix("* "))?
        .trim();
    if text.is_empty() {
        return None;
    }
    if let Some(bold) = text.strip_prefix("**")
        && let Some(end) = bold.find("**")
    {
        let name = plain(&bold[..end]).trim_end_matches([':', '.']).to_owned();
        let rest = bold[end + 2..].trim_start_matches([':', '.', ' ', '—', '–', '-']);
        return Some(row(&name, rest));
    }
    let at = text.find([':', '—', '–', ',']).or_else(|| text.find(" - "));
    match at {
        Some(at) => Some(row(
            text[..at].trim(),
            text[at..].trim_start_matches([':', '—', '–', ',', ' ', '-']),
        )),
        None => Some(row(text, "")),
    }
}

fn row(name: &str, rest: &str) -> Row {
    Row {
        name: name.to_owned(),
        fields: if rest.trim().is_empty() {
            Vec::new()
        } else {
            vec![("Descripción".to_owned(), rest.trim().to_owned())]
        },
    }
}

/// The rows of the table, or the bullets, in the stretch `from..to` of a text: the first table found, or
/// else every bullet.
#[must_use]
pub fn rows_of(text: &str, from: usize, to: usize) -> Vec<Row> {
    let lines: Vec<&str> = text[from..to].lines().collect();
    let mut i = 0;
    while i + 1 < lines.len() {
        if lines[i].trim_start().starts_with('|') && is_rule(lines[i + 1]) {
            let header: Vec<String> = cells(lines[i]).iter().map(|cell| plain(cell)).collect();
            let mut rows = Vec::new();
            for line in lines[i + 2..]
                .iter()
                .take_while(|line| line.trim_start().starts_with('|'))
            {
                let values = cells(line);
                let name = plain(values.first().map_or("", String::as_str));
                if name.is_empty() {
                    continue;
                }
                let fields = values
                    .iter()
                    .zip(&header)
                    .skip(1)
                    .filter(|(value, _)| !value.is_empty())
                    .map(|(value, column)| (column.clone(), value.clone()))
                    .collect();
                rows.push(Row { name, fields });
            }
            return rows;
        }
        i += 1;
    }
    lines.iter().filter_map(|line| bullet(line)).collect()
}

/// The two names of a title such as «Aida y Edith» or «Mollie Donovan y Lev Atkinson»: exactly one
/// « y » between two non-empty names, and no comma.
#[must_use]
pub fn split_pair(title: &str) -> Option<(String, String)> {
    let title = title.trim();
    if title.contains(',') {
        return None;
    }
    let mut parts = title.split(" y ");
    let (first, second) = (parts.next()?.trim(), parts.next()?.trim());
    if parts.next().is_some() || first.is_empty() || second.is_empty() {
        return None;
    }
    Some((first.to_owned(), second.to_owned()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bring_in::sections;

    #[test]
    fn a_vivarium_block_gives_its_labels() {
        let text = "---\ntitle: X\nvivarium:\n  tipo: Relación\n  entre: [Aida Barnes, Edith Zapater]\n  alias: [Aida, Barnes]\n---\n\nTexto.\n";
        let labels = read_labels(text);
        assert_eq!(labels.kind.as_deref(), Some("relación"));
        assert_eq!(labels.between, ["Aida Barnes", "Edith Zapater"]);
        assert_eq!(labels.aliases, ["Aida", "Barnes"]);
    }

    #[test]
    fn the_links_a_file_declares_are_read_as_they_are_written() {
        let text = "---\nvivarium:\n  vinculos: [\"Edith Zapater: vive aquí, y vuelve\", \"Aida Barnes: la visita\"]\n---\n";
        assert_eq!(
            read_labels(text).bonds,
            [
                "Edith Zapater: vive aquí, y vuelve",
                "Aida Barnes: la visita"
            ]
        );
    }

    #[test]
    fn the_labels_a_kit_knows_as_links_make_one_link_for_each_name() {
        let text = "---\nvivarium:\n  Visitantes: [Aida, Edith]\n  dueño: Lev\n  otra: nada\n  vinculos: [\"Greta: vive aquí\"]\n---\n";
        let known = [
            LinkLabel {
                keys: vec!["visitantes".to_owned()],
                label: "visita".to_owned(),
            },
            LinkLabel {
                keys: vec!["dueño".to_owned()],
                label: "dueño o dueña".to_owned(),
            },
        ];
        assert_eq!(
            read_labels(text).bonds_with(&known),
            [
                "Greta: vive aquí",
                "Aida: visita",
                "Edith: visita",
                "Lev: dueño o dueña"
            ]
        );
    }

    #[test]
    fn a_secret_says_who_knows_it_and_who_does_not() {
        let text = "---\nvivarium:\n  tipo: secreto\n  lo_saben:\n    - Aida\n    - Edith\n  no_lo_saben: Lucinda, Greta\n---\n";
        let labels = read_labels(text);
        assert_eq!(labels.know, ["Aida", "Edith"]);
        assert_eq!(labels.not_know, ["Lucinda", "Greta"]);
    }

    #[test]
    fn a_flow_block_and_a_work_label_are_read() {
        let labels = read_labels("---\nvivarium: { obra: \"La orilla\" }\n---\nTexto\n");
        assert_eq!(labels.work.as_deref(), Some("La orilla"));
        let index = read_labels(
            "---\nvivarium:\n  obra: \"Cuentos\"\n  tipo_de_obra: Texto breve     # poemario\n---\n",
        );
        assert_eq!(index.work_kind.as_deref(), Some("texto breve"));
    }

    #[test]
    fn the_space_can_say_its_own_name() {
        let labels = read_labels("---\nvivarium: { espacio: \"Ria Lenta\" }\n---\n");
        assert_eq!(labels.space.as_deref(), Some("Ria Lenta"));
    }

    #[test]
    fn a_file_without_a_block_or_with_keys_outside_it_says_nothing() {
        assert!(read_labels("Texto sin cabecera\n").is_empty());
        assert!(read_labels("---\ntipo: personaje\n---\n").is_empty());
        assert!(read_labels("---\nvivarium: 3\n---\n").is_empty());
    }

    #[test]
    fn ignoring_is_a_label() {
        assert!(read_labels("---\nvivarium:\n  tipo: ignorar\n---\n").ignored());
    }

    #[test]
    fn a_comment_under_a_heading_marks_its_section() {
        let text = "# Reparto\n\n## Los adultos\n<!-- vivarium: personajes -->\n\n| Nombre | Rol |\n| --- | --- |\n| Padre Fletcher | Cura |\n\n## Pareja\n\n<!-- vivarium: relación entre=Stuart Maxwell, Trent Flores -->\nTexto\n\n## Otra\n\nTexto sin marca. <!-- vivarium: ignorar -->\n";
        let found = sections(text, 2);
        assert_eq!(section_marker(text, &found[0]), Some(Marker::Characters));
        assert_eq!(
            section_marker(text, &found[1]),
            Some(Marker::Relation(vec![
                "Stuart Maxwell".to_owned(),
                "Trent Flores".to_owned()
            ]))
        );
        assert_eq!(section_marker(text, &found[2]), None);
    }

    /// What the first section of a text is marked as.
    fn first_marker(text: &str) -> Option<Marker> {
        section_marker(text, sections(text, 0).first()?)
    }

    #[test]
    fn a_label_on_a_line_of_its_own_marks_its_section_wherever_it_is_written() {
        for before in [
            "Un aviso delante.\n",
            "\nUn aviso delante.\n\nY otro.\n\n",
            "<!-- una nota mía -->\n",
            "<!-- una nota mía\nde dos líneas -->\n\n",
            "```\n<!-- vivarium: ignorar -->\n```\n",
            "Un aviso.\n<!--\n<!-- vivarium: ignorar\n-->\n",
        ] {
            let text = format!("## T\n{before}<!-- vivarium: referencia -->\n\nTexto.\n");
            assert_eq!(first_marker(&text), Some(Marker::Reference), "{text}");
        }
        // The first one written counts, and the lines may end as Windows ends them.
        let text =
            "## T\r\nAviso.\r\n<!-- vivarium: ignorar -->\r\n<!-- vivarium: referencia -->\r\n";
        assert_eq!(first_marker(text), Some(Marker::Ignore));
    }

    #[test]
    fn a_label_that_is_not_the_sections_own_does_not_mark_it() {
        for body in [
            "Se escribe así: <!-- vivarium: ignorar -->\n",
            "Texto.\n<!-- vivarium: ignorar --> y sigue la frase.\n",
            "```\n<!-- vivarium: ignorar -->\n```\n",
            "    <!-- vivarium: ignorar -->\n",
            "> <!-- vivarium: ignorar -->\n",
            "Texto.\n\n### Otra\n<!-- vivarium: ignorar -->\n",
            "Texto.\n\n<!-- vivarium: ignorar\n",
        ] {
            let text = format!("## T\nTexto.\n{body}");
            assert_eq!(first_marker(&text), None, "{text}");
        }
    }

    #[test]
    fn the_other_markers_are_read_and_a_comment_of_the_author_is_not() {
        for (comment, marker) in [
            ("referencia", Marker::Reference),
            ("ignorar", Marker::Ignore),
            ("Referencia ", Marker::Reference),
        ] {
            let text = format!("## T\n<!-- vivarium: {comment} -->\nx\n");
            let found = sections(&text, 2);
            assert_eq!(section_marker(&text, &found[0]), Some(marker));
        }
        let text = "## T\n<!-- una nota mía -->\nx\n";
        assert_eq!(section_marker(text, &sections(text, 2)[0]), None);
    }

    #[test]
    fn the_point_of_view_is_a_marker_with_its_name() -> Result<(), Box<dyn std::error::Error>> {
        let text = "### Capítulo 4\n<!-- vivarium: punto de vista = Greta -->\nTexto\n";
        let found = sections(text, 3);
        assert_eq!(
            section_marker(text, &found[0]),
            Some(Marker::PointOfView("Greta".to_owned()))
        );
        let (_, span) = marker_after(text, found[0].body.0, found[0].body.1).ok_or("a marker")?;
        assert_eq!(
            &text[span.0..span.1],
            "<!-- vivarium: punto de vista = Greta -->"
        );
        Ok(())
    }

    #[test]
    fn a_table_gives_a_row_for_each_name_with_its_columns() {
        let text = "\n| Nombre | Rol | Edad |\n| --- | --- | --- |\n| **Padre Fletcher** | Cura | 50 |\n| Charlotte |  | 41 |\n\nfin\n";
        let rows = rows_of(text, 0, text.len());
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].name, "Padre Fletcher");
        assert_eq!(
            rows[0].fields,
            [
                ("Rol".to_owned(), "Cura".to_owned()),
                ("Edad".to_owned(), "50".to_owned())
            ]
        );
        assert_eq!(rows[1].fields, [("Edad".to_owned(), "41".to_owned())]);
    }

    #[test]
    fn bullets_give_a_row_each() {
        let text = "\n- **Brooke**: patrona de las Larks\n- Bess — la nueva\n- Solo un nombre\n";
        let rows = rows_of(text, 0, text.len());
        let named: Vec<&str> = rows.iter().map(|row| row.name.as_str()).collect();
        assert_eq!(named, ["Brooke", "Bess", "Solo un nombre"]);
        assert_eq!(rows[0].fields[0].1, "patrona de las Larks");
    }

    #[test]
    fn a_pair_is_two_names_joined_by_y() {
        assert_eq!(
            split_pair("Mollie Donovan y Lev Atkinson"),
            Some(("Mollie Donovan".to_owned(), "Lev Atkinson".to_owned()))
        );
        assert_eq!(
            split_pair("Stuart y Trent"),
            Some(("Stuart".to_owned(), "Trent".to_owned()))
        );
        assert_eq!(split_pair("Stuart, Trent y Greta"), None);
        assert_eq!(split_pair("A y B y C"), None);
        assert_eq!(split_pair("Aida"), None);
    }
}
