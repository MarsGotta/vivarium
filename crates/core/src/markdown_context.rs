//! Read-only CommonMark text and links for review context.

use pulldown_cmark::{Event, Parser, Tag, TagEnd};

/// Projects saved Markdown to prose without including link destinations or code blocks.
#[must_use]
pub fn markdown_prose(markdown: &str) -> String {
    let mut prose = String::new();
    let mut code = false;
    for event in Parser::new(markdown) {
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
