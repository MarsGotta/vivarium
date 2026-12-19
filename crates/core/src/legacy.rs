//! The author's current folder format, read as plain functions over text, and the files Vivarium's
//! format makes of it. Nothing here reads a file: the engine hands it what it read.

use crate::frontmatter::{adopt_front, extra_front, leading_len, split, yaml_text};
use crate::root_header::quote;

/// A part of the manuscript as the author keeps it today: an optional front matter with `titulo`,
/// `estado` (`publicada` or `borrador`) and `fecha`, then the prose.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LegacyPart<'a> {
    /// The title the file gives, when it gives one.
    pub title: Option<String>,
    /// The day it was published, when the file says it was published and when.
    pub published: Option<String>,
    /// The prose, byte for byte as it follows the front matter.
    pub body: &'a str,
}

/// Reads a part of the manuscript.
#[must_use]
pub fn read_part(source: &str) -> LegacyPart<'_> {
    let parts = split(source);
    let published = yaml_text(parts.front, "estado")
        .filter(|state| state.trim() == "publicada")
        .and_then(|_| yaml_text(parts.front, "fecha"))
        .map(|date| date.trim().to_owned())
        .filter(|date| crate::is_iso_date(date));
    LegacyPart {
        title: yaml_text(parts.front, "titulo")
            .map(|title| title.trim().to_owned())
            .filter(|title| !title.is_empty()),
        published,
        body: parts.body,
    }
}

/// The text of the first level-one heading of a document, which names a profile in the bible.
#[must_use]
pub fn heading(source: &str) -> Option<String> {
    source
        .lines()
        .find_map(|line| line.strip_prefix("# "))
        .map(|title| title.trim().to_owned())
        .filter(|title| !title.is_empty())
}

/// What follows the first level-one heading: the profile's text without the name it is filed under.
#[must_use]
pub fn after_heading(source: &str) -> &str {
    let source = &source[leading_len(source)..];
    let mut at = 0;
    for line in source.split_inclusive('\n') {
        at += line.len();
        if line.starts_with("# ") {
            return &source[at..];
        }
    }
    source
}

/// A file name made of a title: lowercase, no accents, words joined by hyphens.
#[must_use]
pub fn slug(title: &str) -> String {
    use unicode_normalization::{UnicodeNormalization, char::is_combining_mark};
    let mut out = String::new();
    for c in title.nfd().filter(|c| !is_combining_mark(*c)) {
        if c.is_alphanumeric() {
            out.extend(c.to_lowercase());
        } else if !out.ends_with('-') && !out.is_empty() {
            out.push('-');
        }
    }
    out.trim_end_matches('-').to_owned()
}

/// The number and the title a folder of the manuscript carries in its name: `ep3-fiesta-de-la-cosecha`
/// is episode 3 called "Fiesta de la cosecha", and `cap-05-iris` is chapter 5 called "Iris".
#[must_use]
pub fn numbered(name: &str) -> (Option<u32>, String) {
    let name = name.strip_suffix(".md").unwrap_or(name);
    let Some(start) = name.find(|c: char| c.is_ascii_digit()) else {
        return (None, sentence(name));
    };
    let digits: String = name[start..]
        .chars()
        .take_while(char::is_ascii_digit)
        .collect();
    let rest = name[start + digits.len()..].trim_start_matches(['-', '_', ' ']);
    (digits.parse().ok(), sentence(rest))
}

/// A slug read back as a sentence: hyphens are spaces and the first letter is a capital.
fn sentence(slug: &str) -> String {
    let spaced = slug.replace(['-', '_'], " ");
    let mut chars = spaced.trim().chars();
    chars.next().map_or_else(String::new, |first| {
        first.to_uppercase().chain(chars).collect()
    })
}

/// The title of the work, read from the name of its folder.
#[must_use]
pub fn work_title(folder: &str) -> String {
    sentence(folder)
}

/// What a branch of the migrated work says about itself.
#[derive(Debug, Clone, Copy)]
pub struct BranchSpec<'a> {
    /// The level in the kit.
    pub level: &'a str,
    /// Its title.
    pub title: &'a str,
    /// Its place among its siblings.
    pub order: u32,
    /// The day it was published, when it was.
    pub published: Option<&'a str>,
    /// Whether the author approved its text and it is not yet scheduled or published.
    pub approved: bool,
    /// The day it is scheduled for, when it is: approved and given a day.
    pub planned: Option<&'a str>,
    /// The day a draft is due, when it has one: it stays a draft, and the day is its planned day.
    pub due: Option<&'a str>,
    /// The label of its own, such as «Víspera · Marta», when the kit says a word of its own opened it.
    pub label: Option<&'a str>,
    /// Whether the title is the author's own words (a heading she wrote) and not a label the kit
    /// generates: it is then also written as her name for the branch.
    pub named: bool,
    /// The number the author's own heading gave it («Capítulo 7»), written so that it stays as she numbered it.
    pub number: Option<u32>,
    /// Its text, as it goes after the front matter.
    pub body: &'a str,
}

/// Where a branch stands, in the word its front matter says it with: published, scheduled for a day,
/// approved, or a draft.
fn status_of(spec: &BranchSpec<'_>) -> &'static str {
    match (spec.published, spec.planned, spec.approved) {
        (Some(_), _, _) => "stable",
        (None, Some(_), _) => "scheduled",
        (None, None, true) => "approved",
        (None, None, false) => "draft",
    }
}

/// The file of a branch: its front matter in the format of the work, then its text untouched.
#[must_use]
pub fn branch_file(spec: &BranchSpec<'_>) -> String {
    let mut out = format!(
        "---\ntype: Branch\nx-vivarium-level: {}\ntitle: {}\nstatus: {}\nx-vivarium-order: {}\n",
        spec.level,
        quote(spec.title),
        status_of(spec),
        spec.order,
    );
    let lines = [
        spec.planned
            .filter(|_| spec.published.is_none())
            .or(spec.due)
            .map(|day| format!("x-vivarium-planned: {day}")),
        spec.named
            .then(|| format!("x-vivarium-name: {}", quote(spec.title))),
        spec.number
            .map(|number| format!("x-vivarium-number: {number}")),
        spec.published
            .map(|date| format!("x-vivarium-published: {date}")),
        spec.label
            .map(|label| format!("x-vivarium-label: {}", quote(label))),
    ];
    for line in lines.into_iter().flatten() {
        out.push_str(&line);
        out.push('\n');
    }
    out.push_str("---\n");
    match extra_front(spec.body) {
        Some((source, rest)) => adopt_front(&(out + rest), source),
        None => {
            out.push_str(spec.body);
            out
        }
    }
}

/// What a root of the migrated work says about itself.
#[derive(Debug, Clone)]
pub struct RootSpec<'a> {
    /// The OKF type.
    pub kind: &'a str,
    /// Its name.
    pub title: &'a str,
    /// Whether it is firm or a draft.
    pub draft: bool,
    /// Its other front matter lines, each one complete, such as `x-vivarium-label: "tregua"`.
    pub lines: Vec<String>,
    /// The files it was made from or comes from, as paths relative to the root file.
    pub sources: Vec<String>,
    /// Its text.
    pub body: &'a str,
}

/// The file of a root.
#[must_use]
pub fn root_file(spec: &RootSpec<'_>) -> String {
    let mut out = format!(
        "---\ntype: {}\ntitle: {}\nstatus: {}\n",
        spec.kind,
        quote(spec.title),
        if spec.draft { "draft" } else { "stable" },
    );
    for line in &spec.lines {
        out.push_str(line);
        out.push('\n');
    }
    if !spec.sources.is_empty() {
        out.push_str("sources:\n");
        for source in &spec.sources {
            out.push_str("  - resource: ");
            out.push_str(&quote(&crate::okf_path(source)));
            out.push('\n');
        }
    }
    out.push_str("---\n");
    let (source, body) = extra_front(spec.body).unwrap_or(("", spec.body));
    let body = body.trim_matches('\n');
    if !body.is_empty() {
        out.push('\n');
        out.push_str(body);
        out.push('\n');
    }
    adopt_front(&out, source)
}

/// A document of the work that has a type and nothing else, such as the tone: the front matter, then the text
/// untouched. A front matter the text begins with is folded into it, not left in the text.
#[must_use]
pub fn document_file(kind: &str, body: &str) -> String {
    let front = format!("---\ntype: {kind}\n---\n");
    match extra_front(body) {
        Some((source, rest)) => adopt_front(
            &format!("{front}\n{}", rest.trim_start_matches(['\r', '\n'])),
            source,
        ),
        None => format!("{front}\n{body}"),
    }
}

/// The index of the migrated work.
#[must_use]
pub fn index_file(title: &str, kit: &str, form: &str) -> String {
    format!(
        "---\nokf_version: \"0.3\"\ntitle: {}\nx-vivarium-kit: {kit}\nx-vivarium-form: {form}\n---\n",
        quote(title),
    )
}

/// A relative link from `from_dir` (a folder inside the work) to `target` (a path inside the work).
#[must_use]
pub fn relative(from_dir: &str, target: &str) -> String {
    let from: Vec<&str> = from_dir
        .split('/')
        .filter(|part| !part.is_empty())
        .collect();
    let to: Vec<&str> = target.split('/').filter(|part| !part.is_empty()).collect();
    let common = from.iter().zip(&to).take_while(|(a, b)| a == b).count();
    let mut parts: Vec<&str> = vec![".."; from.len() - common];
    parts.extend(&to[common..]);
    parts.join("/")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_published_part_keeps_its_prose_byte_for_byte() {
        let source = "---\ntitulo: La verja\nestado: publicada\nfecha: 2026-11-28\n---\n\nIris dejó el farol.\n";
        let part = read_part(source);
        assert_eq!(part.title.as_deref(), Some("La verja"));
        assert_eq!(part.published.as_deref(), Some("2026-11-28"));
        assert_eq!(part.body, "\nIris dejó el farol.\n");
    }

    #[test]
    fn a_part_without_a_date_is_a_draft_even_when_it_says_published() {
        let source = "---\nestado: publicada\n---\nTexto\n";
        assert_eq!(read_part(source).published, None);
        assert_eq!(read_part("Texto\n").body, "Texto\n");
    }

    #[test]
    fn a_part_is_approved_scheduled_or_published_in_its_front_matter() {
        let made = |published, approved, planned| {
            branch_file(&BranchSpec {
                due: None,
                level: "part",
                title: "Uno",
                order: 1,
                published,
                approved,
                planned,
                label: None,
                named: false,
                number: None,
                body: "\nTexto.\n",
            })
        };
        assert!(made(None, true, None).contains("status: approved\n"));
        let scheduled = made(None, true, Some("2026-12-13"));
        assert!(
            scheduled.contains(
                "status: scheduled\nx-vivarium-order: 1\nx-vivarium-planned: 2026-12-13\n"
            )
        );
        let published = made(Some("2026-12-12"), true, Some("2026-12-13"));
        assert!(published.contains("status: stable\n") && !published.contains("planned"));
    }

    #[test]
    fn a_title_becomes_a_file_name_without_accents() {
        assert_eq!(slug("Theo y Nora, después"), "theo-y-nora-despues");
        assert_eq!(slug("Nora Vance"), "nora-vance");
    }

    #[test]
    fn a_folder_name_carries_its_number_and_title() {
        assert_eq!(
            numbered("ep3-fiesta-de-la-cosecha"),
            (Some(3), "Fiesta de la cosecha".to_owned())
        );
        assert_eq!(numbered("cap-05-iris"), (Some(5), "Iris".to_owned()));
        assert_eq!(numbered("parte-2.md"), (Some(2), String::new()));
    }

    #[test]
    fn the_text_after_the_heading_is_what_a_root_keeps() {
        let source = "# Nora\n\nVigila el puerto.\n";
        assert_eq!(heading(source).as_deref(), Some("Nora"));
        assert_eq!(after_heading(source), "\nVigila el puerto.\n");
    }

    #[test]
    fn a_link_climbs_out_of_its_folder() {
        assert_eq!(
            relative("roots/relationships", "branches/ep3/ch-05-iris/part-2.md"),
            "../../branches/ep3/ch-05-iris/part-2.md"
        );
        assert_eq!(
            relative("roots/characters", "archive/bible/04.md"),
            "../../archive/bible/04.md"
        );
    }

    #[test]
    fn a_draft_root_says_so_and_names_its_source() {
        let file = root_file(&RootSpec {
            kind: "Relationship",
            title: "Theo y Nora, después",
            draft: true,
            lines: vec!["x-vivarium-label: \"tregua\"".to_owned()],
            sources: vec!["../../branches/a/part-2.md".to_owned()],
            body: "Theo y Nora hacen las paces.",
        });
        assert!(file.contains("status: draft\n"));
        assert!(file.contains("  - resource: \"../../branches/a/part-2.md\"\n"));
        assert!(file.ends_with("---\n\nTheo y Nora hacen las paces.\n"));
    }

    const SOURCE: &str = "---\ntype: Escaleta\ntitle: \"Escaleta\"\nstatus: draft\nowner: ana\nnotes: |\n  uno\n  dos\n# aparte\ntags: [a, b]\n---\n\n# Escaleta\n\nTexto.\n";

    #[test]
    fn a_document_made_of_a_file_with_front_matter_has_one_front_matter() {
        let made = document_file("Outline", SOURCE);
        assert_eq!(
            made,
            "---\ntype: Outline\ntitle: \"Escaleta\"\nstatus: draft\nowner: ana\nnotes: |\n  uno\n  dos\n# aparte\ntags: [a, b]\n---\n\n# Escaleta\n\nTexto.\n"
        );
    }

    #[test]
    fn a_document_without_front_matter_in_its_source_is_made_as_before() {
        assert_eq!(
            document_file("Tone", "# Tono\n\nSeco.\n"),
            "---\ntype: Tone\n---\n\n# Tono\n\nSeco.\n"
        );
        let rule = "---\nUna línea\n---\n\nTexto\n";
        assert_eq!(
            document_file("Tone", rule),
            format!("---\ntype: Tone\n---\n\n{rule}")
        );
    }

    #[test]
    fn a_root_and_a_branch_fold_the_front_matter_of_their_text_too() {
        let root = root_file(&RootSpec {
            kind: "Character",
            title: "Nora",
            draft: false,
            lines: vec!["x-vivarium-label: \"a\"".to_owned()],
            sources: vec!["../a.md".to_owned()],
            body: SOURCE,
        });
        assert!(root.starts_with(
            "---\ntype: Character\ntitle: \"Nora\"\nstatus: stable\nx-vivarium-label: \"a\"\nsources:\n  - resource: \"../a.md\"\nowner: ana\nnotes: |\n"
        ));
        assert!(root.ends_with("---\n\n# Escaleta\n\nTexto.\n"), "{root}");
        assert_eq!(root.matches("\n---\n").count(), 1);
        let branch = branch_file(&BranchSpec {
            due: None,
            level: "part",
            title: "Uno",
            order: 1,
            published: None,
            approved: false,
            planned: None,
            label: None,
            named: false,
            number: None,
            body: &format!("\n{SOURCE}"),
        });
        assert!(branch.starts_with("---\ntype: Branch\n"));
        assert!(
            branch.contains("title: \"Uno\"\nstatus: draft\nx-vivarium-order: 1\nowner: ana\n")
        );
        assert_eq!(branch.matches("\n---\n").count(), 1);
        assert!(
            branch.ends_with("---\n\n# Escaleta\n\nTexto.\n"),
            "{branch}"
        );
    }

    #[test]
    fn the_text_after_the_heading_skips_every_front_matter() {
        assert_eq!(
            after_heading("---\n# nota\n---\n\n---\na: b\n---\n# Nora\nVigila\n"),
            "Vigila\n"
        );
    }
}
