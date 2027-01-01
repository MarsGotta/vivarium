//! What names a scene in a list: its heading when it opens with one, else its first line. Nothing is
//! written back and nothing is judged: it is the author's own first words, cut short.

use crate::language::retired_list::short_title;

/// The marks that open a line without being part of what it says: a quote, a list bullet.
const OPENERS: [&str; 5] = ["> ", "- ", "* ", "+ ", ">"];

/// The first line of a scene's prose that says something: not blank, not a comment, not a break.
fn first_line(text: &str) -> Option<&str> {
    text.lines().map(str::trim).find(|line| {
        !line.is_empty()
            && !line.starts_with("<!--")
            && !line.chars().all(|c| matches!(c, '*' | '-' | '_' | ' '))
    })
}

fn bare(line: &str) -> String {
    let mut line = line.trim_start_matches('#').trim();
    while let Some(rest) = OPENERS.iter().find_map(|mark| line.strip_prefix(mark)) {
        line = rest.trim_start();
    }
    line.chars()
        .filter(|c| !matches!(c, '*' | '_' | '`'))
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// The title of a scene from its prose: the heading it opens with, or its first line up to the end of
/// its first sentence, cut at a word when it is long. None when the scene holds no words.
#[must_use]
pub fn scene_title(text: &str) -> Option<String> {
    let line = first_line(text)?;
    let words = bare(line);
    if words.is_empty() {
        return None;
    }
    let title = short_title(&words);
    (!title.is_empty()).then_some(title)
}

#[cfg(test)]
mod tests {
    use super::scene_title;

    #[test]
    fn a_heading_names_its_scene() {
        assert_eq!(
            scene_title("\n## El coche delante de casa\n\nAida esperaba.").as_deref(),
            Some("El coche delante de casa")
        );
    }

    #[test]
    fn without_a_heading_the_first_sentence_does() {
        assert_eq!(
            scene_title("Iris caminaba sola por el muelle. Hacía frío.\n").as_deref(),
            Some("Iris caminaba sola por el muelle")
        );
    }

    #[test]
    fn a_long_line_is_cut_at_a_word() {
        let long = "Más tarde, cuando por fin la casa quedó en silencio y todos dormían, Nora bajó a la cocina sin hacer ruido";
        let title = scene_title(long).unwrap_or_default();
        assert!(title.ends_with('…'), "{title}");
        assert!(title.chars().count() <= 66, "{title}");
    }

    #[test]
    fn marks_and_comments_are_not_words() {
        assert_eq!(
            scene_title("<!-- scene: abc -->\n\n* * *\n\n> **Nora** bajó.").as_deref(),
            Some("Nora bajó")
        );
        assert_eq!(scene_title("   \n\n"), None);
    }
}
