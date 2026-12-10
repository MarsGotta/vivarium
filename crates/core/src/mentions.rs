//! Read-only Markdown context for matching root names and resolving declared links.

use pulldown_cmark::{Event, Parser, Tag, TagEnd};
use unicode_normalization::{UnicodeNormalization, char::is_combining_mark};

/// The prose to search for whole root names and aliases.
pub struct BranchMentions(String);

impl BranchMentions {
    /// Projects saved Markdown to prose without counting destinations or code blocks as mentions.
    #[must_use]
    pub fn from_markdown(markdown: &str) -> Self {
        let mut prose = String::new();
        let mut code = false;
        for event in Parser::new(markdown) {
            match event {
                Event::Start(Tag::CodeBlock(_)) => code = true,
                Event::End(TagEnd::CodeBlock) => code = false,
                Event::Text(text) | Event::Code(text) if !code => prose.push_str(&text),
                Event::SoftBreak | Event::HardBreak => prose.push(' '),
                Event::End(TagEnd::Paragraph | TagEnd::Heading(_) | TagEnd::Item) => {
                    prose.push('\n')
                }
                _ => {}
            }
        }
        Self::from_plain(&prose)
    }

    /// Uses an editor selection, which is already plain text.
    #[must_use]
    pub fn from_plain(prose: &str) -> Self {
        Self(prose.nfc().collect())
    }

    /// Matches a whole name or alias, preserving case and diacritics.
    #[must_use]
    pub fn contains(&self, name: &str) -> bool {
        let name: String = name.trim().nfc().collect();
        let Some(initial) = name.chars().next() else {
            return false;
        };
        self.0.match_indices(initial).any(|(start, _)| {
            self.0[start..].strip_prefix(&name).is_some_and(|after| {
                !self.0[..start]
                    .chars()
                    .next_back()
                    .is_some_and(word_character)
                    && !after.chars().next().is_some_and(word_character)
            })
        })
    }
}

fn word_character(ch: char) -> bool {
    ch.is_alphanumeric() || ch == '_' || is_combining_mark(ch)
}

/// Destinations of CommonMark links in the saved body, including reference-style links.
pub fn markdown_links(body: &str) -> impl Iterator<Item = String> {
    Parser::new(body).filter_map(|event| match event {
        Event::Start(Tag::Link { dest_url, .. }) => Some(dest_url.into_string()),
        _ => None,
    })
}
