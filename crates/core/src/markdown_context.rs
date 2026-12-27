//! Read-only CommonMark text and links for review context.

use pulldown_cmark::{Event, LinkType, Parser, Tag, TagEnd};

use crate::{BlockKind, Document};

/// Projects saved Markdown to prose without including link destinations or code blocks.
#[must_use]
pub fn markdown_prose(markdown: &str) -> String {
    let mut prose = String::new();
    let mut code = false;
    // A picture, sound or film stands in as a word in brackets: the file is never read as prose.
    let standing = crate::with_media_stand_ins(markdown);
    for event in Parser::new(&standing) {
        match event {
            Event::Start(Tag::CodeBlock(_)) => code = true,
            Event::End(TagEnd::CodeBlock) => code = false,
            Event::Text(text) | Event::Code(text) if !code => prose.push_str(&text),
            Event::SoftBreak | Event::HardBreak => prose.push(' '),
            Event::End(TagEnd::Paragraph | TagEnd::Heading(_) | TagEnd::Item) => prose.push('\n'),
            _ => {}
        }
    }
    prose
}

/// Destinations of CommonMark links in the saved body, including reference-style links.
pub fn markdown_links(body: &str) -> impl Iterator<Item = String> {
    Parser::new(body).filter_map(|event| match event {
        Event::Start(Tag::Link { dest_url, .. }) => Some(dest_url.into_string()),
        _ => None,
    })
}

/// Whether `markdown` has any word apart from the ones its links show.
#[must_use]
pub fn says_more_than_its_links(markdown: &str) -> bool {
    let mut in_a_link = false;
    Parser::new(markdown).any(|event| {
        match event {
            Event::Start(Tag::Link { .. }) => in_a_link = true,
            Event::End(TagEnd::Link) => in_a_link = false,
            Event::Text(words) | Event::Code(words) => {
                return !in_a_link && words.chars().any(char::is_alphanumeric);
            }
            _ => {}
        }
        false
    })
}

/// `markdown` with every link whose destination `stays` refuses left as the words it shows.
#[must_use]
pub fn unlink(markdown: &str, stays: impl Fn(&str) -> bool) -> String {
    let mut gone: Vec<(std::ops::Range<usize>, std::ops::Range<usize>)> = Vec::new();
    let mut open: Option<(std::ops::Range<usize>, Option<std::ops::Range<usize>>)> = None;
    for (event, span) in Parser::new(markdown).into_offset_iter() {
        match event {
            Event::Start(Tag::Link { dest_url, .. }) if !stays(&dest_url) => {
                open = Some((span, None));
            }
            Event::End(TagEnd::Link) => {
                if let Some((link, words)) = open.take() {
                    let words = words.unwrap_or(link.start..link.start);
                    gone.push((link, words));
                }
            }
            _ => {
                if let Some((_, words)) = &mut open {
                    let start = words.as_ref().map_or(span.start, |found| found.start);
                    let end = words
                        .as_ref()
                        .map_or(span.end, |found| found.end.max(span.end));
                    *words = Some(start.min(span.start)..end);
                }
            }
        }
    }
    let mut out = markdown.to_owned();
    for (link, words) in gone.into_iter().rev() {
        out.replace_range(link, &markdown[words]);
    }
    out
}

impl Document {
    /// Body links and whether their destination is in an editable prose block.
    pub fn body_links(&self) -> impl Iterator<Item = (String, bool)> + '_ {
        Parser::new(self.body())
            .into_offset_iter()
            .filter_map(|(event, span)| {
                let Event::Start(Tag::Link {
                    link_type,
                    dest_url,
                    ..
                }) = event
                else {
                    return None;
                };
                let start = span.start + self.body_start;
                let end = span.end + self.body_start;
                let blocks = self.blocks();
                let at = blocks.partition_point(|block| block.span.end <= start);
                let editable = link_type == LinkType::Inline
                    && blocks.get(at).is_some_and(|block| {
                        block.kind == BlockKind::Paragraph
                            && block.span.start <= start
                            && end <= block.span.end
                    });
                Some((dest_url.into_string(), editable))
            })
    }
}

/// What repairing the links of a text that go to a file that is not there would change: the text with them going to `to`, and each
/// destination before and after, exactly as written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LinkRepairs {
    /// The whole text after the change.
    pub source: String,
    /// The destinations as written before and after, one pair for each link changed.
    pub changes: Vec<(String, String)>,
}

impl Document {
    /// The text with every inline link in a paragraph whose destination's path is `broken` going to `to` instead, keeping what follows the
    /// path (`#part`, `?x`) and every other byte. A link written in any other way is left as it is. None when there is nothing to change.
    #[must_use]
    pub fn with_link_path_replaced(&self, broken: &str, to: &str) -> Option<LinkRepairs> {
        let source = self.source();
        let mut found: Vec<(usize, usize, String)> = Vec::new();
        let mut changes = Vec::new();
        for (url, editable, (start, end)) in self.body_link_spans() {
            let path = url.split(['#', '?']).next().unwrap_or_default();
            if !editable || path != broken || broken.is_empty() {
                continue;
            }
            let Some(opening) = source[start..end].rfind("](") else {
                continue;
            };
            let mut at = start + opening + 2;
            if source[at..end].starts_with('<') {
                at += 1;
            }
            if !source[at..end].starts_with(&url) {
                continue;
            }
            let suffix = &url[path.len()..];
            changes.push((url.clone(), format!("{to}{suffix}")));
            found.push((at, at + path.len(), to.to_owned()));
        }
        if found.is_empty() {
            return None;
        }
        let mut next = source.to_owned();
        for (from, until, text) in found.into_iter().rev() {
            next.replace_range(from..until, &text);
        }
        Some(LinkRepairs {
            source: next,
            changes,
        })
    }

    fn body_link_spans(&self) -> Vec<(String, bool, (usize, usize))> {
        Parser::new(self.body())
            .into_offset_iter()
            .filter_map(|(event, span)| {
                let Event::Start(Tag::Link {
                    link_type,
                    dest_url,
                    ..
                }) = event
                else {
                    return None;
                };
                let (start, end) = (span.start + self.body_start, span.end + self.body_start);
                let blocks = self.blocks();
                let at = blocks.partition_point(|block| block.span.end <= start);
                let editable = link_type == LinkType::Inline
                    && blocks.get(at).is_some_and(|block| {
                        block.kind == BlockKind::Paragraph
                            && block.span.start <= start
                            && end <= block.span.end
                    });
                Some((dest_url.into_string(), editable, (start, end)))
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::{markdown_prose, unlink};

    #[test]
    fn a_refused_link_is_left_as_its_words_and_every_other_byte_stays() {
        let source =
            "Ve a [**la** torre](torre.md) y a [Nora](nora.md), [](nada.md) `[x](torre.md)`.";
        assert_eq!(
            unlink(source, |target| target == "nora.md"),
            "Ve a **la** torre y a [Nora](nora.md),  `[x](torre.md)`."
        );
    }

    #[test]
    fn prose_reads_a_picture_as_its_alt_text_in_brackets_and_never_its_file() {
        let prose = markdown_prose(
            "Nora.\n\n![Nora en la ventana](a.assets/p.jpg)\n\n[Su voz](a.assets/v.m4a)\n",
        );
        assert_eq!(
            prose,
            "Nora.\n[imagen: Nora en la ventana]\n[audio: Su voz]\n"
        );
    }
    #[test]
    fn a_link_on_its_own_says_nothing_more_than_what_it_shows() {
        use super::says_more_than_its_links;
        assert!(!says_more_than_its_links("- ([la torre](torre.md))."));
        assert!(says_more_than_its_links(
            "- [la torre](torre.md), de noche."
        ));
    }
    #[test]
    fn a_broken_link_is_pointed_at_the_new_file_and_every_other_byte_stays() {
        use crate::Document;
        let source = "---\ntype: Place\n---\n\nVe a [la torre](../places/torre.md#alto) y a [otra](otra.md). También [la torre](../places/torre.md).\n\n```\n[x](../places/torre.md)\n```\n";
        let document = Document::parse(source.to_owned());
        let done = document.with_link_path_replaced("../places/torre.md", "../places/El%20faro.md");
        let expected = source
            .replace("../places/torre.md#alto", "../places/El%20faro.md#alto")
            .replace(
                "[la torre](../places/torre.md).",
                "[la torre](../places/El%20faro.md).",
            );
        assert_eq!(
            done.as_ref().map(|d| d.source.as_str()),
            Some(expected.as_str())
        );
        assert_eq!(
            done.map(|d| d.changes),
            Some(vec![
                (
                    "../places/torre.md#alto".to_owned(),
                    "../places/El%20faro.md#alto".to_owned()
                ),
                (
                    "../places/torre.md".to_owned(),
                    "../places/El%20faro.md".to_owned()
                ),
            ])
        );
        assert!(
            document
                .with_link_path_replaced("nada.md", "x.md")
                .is_none()
        );
    }
}
