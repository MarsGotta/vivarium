//! A few words of a Markdown text, as a list shows them: its plain words and its first sentence.

use pulldown_cmark::{Event, Options, Parser, Tag, TagEnd};

/// How many characters a first sentence takes as a title.
const TITLE: usize = 80;

/// The words of a Markdown text on one line, with no Markdown signs. A picture's words are left out.
#[must_use]
pub fn plain_words(markdown: &str) -> String {
    let mut words = String::new();
    let mut pictures = 0_usize;
    for event in Parser::new_ext(markdown, Options::ENABLE_TABLES | Options::ENABLE_TASKLISTS) {
        match event {
            Event::Start(Tag::Image { .. }) => pictures += 1,
            Event::End(TagEnd::Image) => pictures = pictures.saturating_sub(1),
            Event::Text(text) | Event::Code(text) if pictures == 0 => words.push_str(&text),
            Event::SoftBreak | Event::HardBreak | Event::End(_) => words.push('\n'),
            _ => {}
        }
    }
    words.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The first sentence of a Markdown text, cut at a word when it is long; none when the text has no words.
#[must_use]
pub fn first_sentence(markdown: &str) -> Option<String> {
    let first = markdown
        .split("\n\n")
        .map(plain_words)
        .find(|words| !words.is_empty())?;
    let end = first
        .match_indices(['.', '?', '!', '…'])
        .map(|(at, mark)| at + mark.len())
        .find(|&end| first[end..].chars().next().is_none_or(char::is_whitespace));
    let sentence = first[..end.unwrap_or(first.len())].trim_end_matches('.');
    if sentence.chars().count() <= TITLE {
        return Some(sentence.to_owned());
    }
    let cut: String = sentence.chars().take(TITLE).collect();
    let cut = cut.rsplit_once(' ').map_or(cut.as_str(), |(head, _)| head);
    Some(format!("{cut}…"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_list_shows_words_and_never_markdown_signs() {
        let text = "## La **barca**\n\n- [ ] de *Iris*\n- `nada`\n\n![un muelle](m.png)\n";
        assert_eq!(plain_words(text), "La barca de Iris nada");
        assert_eq!(plain_words(""), "");
    }

    #[test]
    fn the_first_sentence_is_the_title_of_a_note_without_one() {
        let text = "Que Nora lea la carta. Y luego, nada.";
        assert_eq!(
            first_sentence(text).as_deref(),
            Some("Que Nora lea la carta")
        );
        assert_eq!(
            first_sentence("¿Y si Theo no vuelve? Ya.").as_deref(),
            Some("¿Y si Theo no vuelve?")
        );
        assert_eq!(
            first_sentence("3.5 barcas\n\nMás").as_deref(),
            Some("3.5 barcas")
        );
        assert_eq!(first_sentence("\n\n![solo](a.png)"), None);
        let long = "barca ".repeat(40);
        assert!(first_sentence(&long).is_some_and(|title| title.ends_with("barca…")));
    }
}
