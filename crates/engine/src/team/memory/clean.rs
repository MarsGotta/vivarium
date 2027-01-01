//! What a model's words are cleaned of before the author is shown them as a proposal: the characters
//! nobody sees, which can hide an instruction or turn the text around, and the control characters.

/// Whether the character draws nothing and means nothing to a reader: a zero-width or soft-hyphen
/// character, a bidirectional control, an invisible operator, a tag character or a byte order mark.
fn invisible(ch: char) -> bool {
    matches!(
        ch,
        '\u{00ad}'
            | '\u{061c}'
            | '\u{180e}'
            | '\u{200b}'..='\u{200f}'
            | '\u{202a}'..='\u{202e}'
            | '\u{2060}'..='\u{206f}'
            | '\u{feff}'
            | '\u{e0000}'..='\u{e007f}'
    )
}

/// `text` without invisible characters and without control characters other than the line break and
/// the tab, with every line ending turned into a line break.
pub(crate) fn plain(text: &str) -> String {
    text.replace("\r\n", "\n")
        .chars()
        .filter(|ch| !invisible(*ch) && (!ch.is_control() || matches!(ch, '\n' | '\t')))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn invisible_characters_and_controls_are_taken_out_and_the_words_stay() {
        let dirty =
            "Cierra\u{200b} con\u{202e} un gesto\u{feff}.\u{0}\r\nSegunda\u{2066}\tlínea\u{e0041}.";
        assert_eq!(plain(dirty), "Cierra con un gesto.\nSegunda\tlínea.");
    }

    #[test]
    fn accents_emoji_and_ordinary_punctuation_are_left_alone() {
        let text = "¿Qué pretendía con el pasaje? «Año nuevo», 😀 — ñandú.";
        assert_eq!(plain(text), text);
    }
}
