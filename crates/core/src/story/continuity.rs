//! The links of a Markdown text and the headings they can point at, for the check that says which
//! link leads nowhere. Nothing here reads a file: the engine asks whether a target exists.

use pulldown_cmark::{Event, Options, Parser, Tag, TagEnd};

use crate::base::letters::slug;

/// One Markdown link as the text writes it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextLink {
    /// What the link says.
    pub text: String,
    /// Where it points, exactly as written.
    pub target: String,
}

/// Where a link points, split into the file and the heading it names.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Destination<'a> {
    /// A web address, a mail address or anything else that is not a file of the author.
    Outside,
    /// A heading of the same file.
    Heading(&'a str),
    /// A file, as written (still encoded), and the heading it names when it names one.
    File {
        /// The path, without the heading or a query.
        path: &'a str,
        /// What follows the `#`, when something does.
        heading: Option<&'a str>,
    },
}

/// Where a link target points.
#[must_use]
pub fn destination(target: &str) -> Destination<'_> {
    let target = target.trim();
    if is_outside(target) {
        return Destination::Outside;
    }
    let (before, heading) = match target.split_once('#') {
        Some((before, heading)) => (before, Some(heading).filter(|heading| !heading.is_empty())),
        None => (target, None),
    };
    let path = before.split_once('?').map_or(before, |(path, _)| path);
    match (path.is_empty(), heading) {
        (true, Some(heading)) => Destination::Heading(heading),
        (true, None) => Destination::Outside,
        _ => Destination::File { path, heading },
    }
}

/// Whether a target is a web address or any other scheme, such as `mailto:` or `tel:`.
fn is_outside(target: &str) -> bool {
    if target.starts_with("//") {
        return true;
    }
    let Some((scheme, _)) = target.split_once(':') else {
        return false;
    };
    let mut chars = scheme.chars();
    chars
        .next()
        .is_some_and(|first| first.is_ascii_alphabetic())
        && scheme.len() > 1
        && chars.all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | '.'))
}

/// Every link of the body, in order, with the text it shows. Links inside code are not links.
#[must_use]
pub fn text_links(body: &str) -> Vec<TextLink> {
    let mut found = Vec::new();
    let mut open: Vec<(String, String)> = Vec::new();
    for event in Parser::new_ext(body, Options::empty()) {
        match event {
            Event::Start(Tag::Link { dest_url, .. }) => {
                open.push((dest_url.into_string(), String::new()));
            }
            Event::Text(text) | Event::Code(text) => {
                if let Some((_, shown)) = open.last_mut() {
                    shown.push_str(&text);
                }
            }
            Event::End(TagEnd::Link) => {
                if let Some((target, text)) = open.pop() {
                    found.push(TextLink { text, target });
                }
            }
            _ => {}
        }
    }
    found
}

/// The names a heading answers to: its slug, and for a heading whose slug an earlier one took, the
/// slug with `-1`, `-2` after it, as a Markdown viewer numbers them. The marks a paragraph or a heading ends in
/// (`^l0001`, as every line of the canon has) come after them, as they are written.
#[must_use]
pub fn heading_anchors(body: &str) -> Vec<String> {
    let mut anchors: Vec<String> = Vec::new();
    let mut unquoted: Vec<String> = Vec::new();
    let mut open: Option<String> = None;
    for event in Parser::new_ext(body, Options::empty()) {
        match event {
            Event::Start(Tag::Heading { .. }) => open = Some(String::new()),
            Event::Text(text) | Event::Code(text) => {
                if let Some(title) = &mut open {
                    title.push_str(&text);
                }
            }
            Event::End(TagEnd::Heading(_)) => {
                if let Some(title) = open.take() {
                    anchors.push(slug(&title));
                    unquoted.extend(without_apostrophes(&title));
                }
            }
            _ => {}
        }
    }
    let mut seen: Vec<String> = Vec::new();
    let mut named = anchors.clone();
    for anchor in &anchors {
        let times = seen.iter().filter(|before| *before == anchor).count();
        if times > 0 {
            named.push(format!("{anchor}-{times}"));
        }
        seen.push(anchor.clone());
    }
    named.extend(unquoted);
    named.extend(marks(body));
    named
}

/// The slug a Markdown viewer gives a title with apostrophes, which it drops: «The keeper's lamp» is `the-keepers-lamp`.
fn without_apostrophes(title: &str) -> Option<String> {
    let quotes = ['\'', '’'];
    title
        .contains(quotes)
        .then(|| slug(&title.replace(quotes, "")))
}

/// The mark each paragraph and heading ends in, with its `^`.
fn marks(body: &str) -> Vec<String> {
    let mut found = Vec::new();
    let mut open: Option<String> = None;
    for event in Parser::new_ext(body, Options::empty()) {
        match event {
            Event::Start(Tag::Paragraph | Tag::Heading { .. }) => open = Some(String::new()),
            Event::Text(text) => {
                if let Some(said) = &mut open {
                    said.push_str(&text);
                }
            }
            Event::End(TagEnd::Paragraph | TagEnd::Heading(_)) => {
                found.extend(open.take().as_deref().and_then(mark_of));
            }
            _ => {}
        }
    }
    found
}

fn mark_of(said: &str) -> Option<String> {
    let (_, id) = said.trim_end().rsplit_once(" ^")?;
    let whole = !id.is_empty() && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-');
    whole.then(|| format!("^{id}"))
}

/// Whether a heading of the text answers to what a link names. The comparison ignores capitals,
/// accents and how words are joined, as the bring-in does when it keeps a link's heading. A mark (`^l0001`) is
/// compared as it is written.
#[must_use]
pub fn names_a_heading(anchors: &[String], wanted: &str) -> bool {
    if wanted.starts_with('^') {
        return anchors.iter().any(|anchor| anchor == wanted);
    }
    let wanted = slug(wanted);
    !wanted.is_empty() && anchors.contains(&wanted)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_target_is_a_file_a_heading_or_something_outside() {
        assert_eq!(destination("https://example.org/a#b"), Destination::Outside);
        assert_eq!(destination("mailto:a@b.c"), Destination::Outside);
        assert_eq!(destination("#El-corte"), Destination::Heading("El-corte"));
        assert_eq!(
            destination("../voice/log.md#registro"),
            Destination::File {
                path: "../voice/log.md",
                heading: Some("registro")
            }
        );
        assert_eq!(
            destination("notes.md"),
            Destination::File {
                path: "notes.md",
                heading: None
            }
        );
        assert_eq!(
            destination("C:x"),
            Destination::File {
                path: "C:x",
                heading: None
            }
        );
    }

    #[test]
    fn links_are_read_with_their_text_and_not_from_code() {
        let body = "Mira [el corte](a.md#uno) y [otro][r].\n\n`[no](b.md)`\n\n```\n[no](c.md)\n```\n\n[r]: d.md\n";
        let links = text_links(body);
        assert_eq!(
            links,
            vec![
                TextLink {
                    text: "el corte".into(),
                    target: "a.md#uno".into()
                },
                TextLink {
                    text: "otro".into(),
                    target: "d.md".into()
                },
            ]
        );
    }

    #[test]
    fn a_heading_is_found_whatever_its_accents_and_capitals() {
        let anchors = heading_anchors("# Título\n\n## Más allá del río\n\n## Título\n");
        assert!(names_a_heading(&anchors, "más-allá-del-río"));
        assert!(names_a_heading(&anchors, "Mas-alla-del-rio"));
        assert!(names_a_heading(&anchors, "titulo-1"));
        assert!(!names_a_heading(&anchors, "otro"));
        assert!(!names_a_heading(&anchors, ""));
    }

    #[test]
    fn a_heading_with_an_apostrophe_answers_to_the_name_a_viewer_gives_it() {
        let anchors = heading_anchors("## The keeper's lamp\n\n## Iris’s boat\n");
        for wanted in ["the-keepers-lamp", "the-keeper-s-lamp", "iriss-boat"] {
            assert!(names_a_heading(&anchors, wanted), "{wanted}");
        }
    }

    #[test]
    fn a_paragraph_answers_to_its_own_mark_and_only_as_it_is_written() {
        let body = "## La llave ^s001\n\n**NORA**: Te dejé la llave. ^l0001\n\nTres ^ dos. Y ^nada en medio.\n\n```\nx ^l0009\n```\n";
        let anchors = heading_anchors(body);
        assert!(names_a_heading(&anchors, "^l0001"));
        assert!(names_a_heading(&anchors, "^s001"));
        for missing in ["^l0002", "^l0009", "^nada", "^", "l0001"] {
            assert!(!names_a_heading(&anchors, missing), "{missing}");
        }
    }
}
