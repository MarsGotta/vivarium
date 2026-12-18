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

#[cfg(test)]
mod tests {
    use super::markdown_prose;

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
}
